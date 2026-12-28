use axum::{Json, extract::State, http::StatusCode};
use crkovnik_core::{
    api::{Credentials, LoginRequest, NicknameRequest, PasswordKey, Player, RegisterRequest, Salt},
    name,
};
use serde::Deserialize;

use crate::{
    AppState,
    auth::{Auth, hash, hex, random_bytes},
    clock::utc_now,
    error::{ApiError, ApiResult},
};

/// Prečisti ime in preveri njegovo dolžino.
pub fn clean_name(name: &str, max: usize) -> ApiResult<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let length = name.chars().count();
    if length < 2 || length > max || name.chars().any(char::is_control) {
        return Err(ApiError::invalid(
            "invalid_name",
            format!("Ime naj ima od 2 do {max} znakov."),
        ));
    }
    Ok(name)
}

/// Vzdevek igralca: poleg dolžine preveri še znake.
fn clean_nickname(nickname: &str) -> ApiResult<String> {
    let nickname = clean_name(nickname, 20)?;
    if !name::is_allowed(&nickname) {
        return Err(ApiError::invalid(
            "invalid_name",
            "V vzdevku so dovoljene črke, številke, presledek, pika, vezaj in podčrtaj.",
        ));
    }
    Ok(nickname)
}

/// Edini podvojeni ključ pri vpisu imena je lahko ime samo.
fn name_conflict(e: worker::Error) -> ApiError {
    let e = ApiError::from(e);
    if e.is_duplicate() {
        ApiError::conflict(
            "name_taken",
            "Ta vzdevek že ima nekdo drug. Izberi drugega.",
        )
    } else {
        e
    }
}

fn new_token() -> ApiResult<String> {
    Ok(hex(&random_bytes::<32>()?))
}

/// Po toliko zaporednih napačnih geslih se prijava za nekaj časa ustavi.
const MAX_FAILURES: u32 = 5;
const BLOCK_SECONDS: i64 = 15 * 60;

fn check_password(password: &PasswordKey) -> ApiResult<()> {
    let is_hex = |s: &str, length| s.len() == length && s.bytes().all(|b| b.is_ascii_hexdigit());
    if is_hex(&password.salt, 32) && is_hex(&password.key, 64) {
        Ok(())
    } else {
        Err(ApiError::invalid(
            "invalid_password",
            "Gesla ni bilo mogoče shraniti. Poskusi znova.",
        ))
    }
}

#[worker::send]
pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> ApiResult<(StatusCode, Json<Credentials>)> {
    let player = Player {
        id: hex(&random_bytes::<16>()?),
        nickname: clean_nickname(&body.nickname)?,
    };
    check_password(&body.password)?;
    let token = new_token()?;
    state
        .db()?
        .prepare(
            "INSERT INTO players (id, nickname, name_key, token_hash, password_salt,
                                  password_hash, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(&[
            player.id.as_str().into(),
            player.nickname.as_str().into(),
            name::key(&player.nickname).into(),
            hash(&token).into(),
            body.password.salt.into(),
            hash(&body.password.key).into(),
            utc_now().to_rfc3339().into(),
        ])?
        .run()
        .await
        .map_err(name_conflict)?;
    Ok((StatusCode::CREATED, Json(Credentials { player, token })))
}

/// Sol ni skrivnost, obstoj vzdevka pa pokaže že prijava novega igralca.
#[worker::send]
pub async fn salt(
    State(state): State<AppState>,
    Json(body): Json<NicknameRequest>,
) -> ApiResult<Json<Salt>> {
    let salt: Option<Salt> = state
        .db()?
        .prepare("SELECT password_salt AS salt FROM players WHERE name_key = ?1")
        .bind(&[name::key(&body.nickname).into()])?
        .first(None)
        .await?;
    salt.map(Json).ok_or_else(|| {
        ApiError::invalid(
            "unknown_player",
            "Igralca s tem vzdevkom ni. Preveri zapis.",
        )
    })
}

#[derive(Deserialize)]
struct LoginRow {
    id: String,
    nickname: String,
    password_hash: String,
}

/// Prijava na novem telefonu. Stari telefon se s tem odjavi.
#[worker::send]
pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> ApiResult<Json<Credentials>> {
    let db = state.db()?;
    let now = utc_now().timestamp();
    // Poskus se šteje, še preden je znano, ali je geslo pravo. Tako omejitve ni
    // mogoče obiti z množico hkratnih zahtevkov.
    let row: Option<LoginRow> = db
        .prepare(
            "UPDATE players
             SET login_failures = (login_failures + 1) % ?2,
                 login_blocked_until = CASE WHEN login_failures + 1 >= ?2 THEN ?4 ELSE 0 END
             WHERE name_key = ?1 AND login_blocked_until <= ?3
             RETURNING id, nickname, password_hash",
        )
        .bind(&[
            name::key(&body.nickname).into(),
            MAX_FAILURES.into(),
            (now as f64).into(),
            ((now + BLOCK_SECONDS) as f64).into(),
        ])?
        .first(None)
        .await?;
    // Neznan vzdevek ustavi že poizvedba po soli.
    let row = row.ok_or_else(|| {
        ApiError::Rejected(
            StatusCode::TOO_MANY_REQUESTS,
            "too_many_attempts",
            "Preveč napačnih poskusov. Poskusi znova čez 15 minut.".to_owned(),
        )
    })?;
    if row.password_hash != hash(&body.key) {
        return Err(ApiError::invalid("wrong_password", "Geslo ni pravo."));
    }
    let token = new_token()?;
    db.prepare(
        "UPDATE players SET token_hash = ?1, login_failures = 0, login_blocked_until = 0
         WHERE id = ?2",
    )
    .bind(&[hash(&token).into(), row.id.as_str().into()])?
    .run()
    .await?;
    Ok(Json(Credentials {
        player: Player {
            id: row.id,
            nickname: row.nickname,
        },
        token,
    }))
}

/// Starega gesla ne zahteva: kdor ga pozabi, a je še prijavljen, ga tu zamenja.
#[worker::send]
pub async fn change_password(
    State(state): State<AppState>,
    Auth(player): Auth,
    Json(body): Json<PasswordKey>,
) -> ApiResult<StatusCode> {
    check_password(&body)?;
    state
        .db()?
        .prepare(
            "UPDATE players SET password_salt = ?1, password_hash = ?2, login_failures = 0,
                    login_blocked_until = 0
             WHERE id = ?3",
        )
        .bind(&[body.salt.into(), hash(&body.key).into(), player.id.into()])?
        .run()
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn me(Auth(player): Auth) -> Json<Player> {
    Json(player)
}

#[worker::send]
pub async fn rename(
    State(state): State<AppState>,
    Auth(player): Auth,
    Json(body): Json<NicknameRequest>,
) -> ApiResult<Json<Player>> {
    let nickname = clean_nickname(&body.nickname)?;
    state
        .db()?
        .prepare("UPDATE players SET nickname = ?1, name_key = ?2 WHERE id = ?3")
        .bind(&[
            nickname.as_str().into(),
            name::key(&nickname).into(),
            player.id.as_str().into(),
        ])?
        .run()
        .await
        .map_err(name_conflict)?;
    Ok(Json(Player { nickname, ..player }))
}

/// Izbriše račun z vsemi poskusi, rezultati in članstvi.
#[worker::send]
pub async fn remove(State(state): State<AppState>, Auth(player): Auth) -> ApiResult<StatusCode> {
    let db = state.db()?;
    db.batch(vec![
        db.prepare("DELETE FROM players WHERE id = ?1")
            .bind(&[player.id.into()])?,
        crate::groups::delete_empty(&db),
    ])
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
