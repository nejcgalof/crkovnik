use axum::{Json, extract::State, http::StatusCode};
use crkovnik_core::{
    api::{Credentials, NicknameRequest, Player, RecoverRequest},
    name,
};

use crate::{
    AppState,
    auth::{Auth, hash, hex, normalize_code, random_bytes, random_code},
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

#[worker::send]
pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<NicknameRequest>,
) -> ApiResult<(StatusCode, Json<Credentials>)> {
    let player = Player {
        id: hex(&random_bytes::<16>()?),
        nickname: clean_nickname(&body.nickname)?,
    };
    let token = new_token()?;
    let code = random_code(16)?;
    state
        .db()?
        .prepare(
            "INSERT INTO players (id, nickname, token_hash, recovery_hash, created_at,
                                  name_key)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .bind(&[
            player.id.as_str().into(),
            player.nickname.as_str().into(),
            hash(&token).into(),
            hash(&code).into(),
            utc_now().to_rfc3339().into(),
            name::key(&player.nickname).into(),
        ])?
        .run()
        .await
        .map_err(name_conflict)?;
    let recovery_code = [&code[..4], &code[4..8], &code[8..12], &code[12..]].join("-");
    Ok((
        StatusCode::CREATED,
        Json(Credentials {
            player,
            token,
            recovery_code,
        }),
    ))
}

/// Prenos računa na nov telefon. Stari telefon se s tem odjavi.
#[worker::send]
pub async fn recover(
    State(state): State<AppState>,
    Json(body): Json<RecoverRequest>,
) -> ApiResult<Json<Credentials>> {
    let code = normalize_code(&body.recovery_code);
    let token = new_token()?;
    let player: Option<Player> = state
        .db()?
        .prepare(
            "UPDATE players SET token_hash = ?1 WHERE recovery_hash = ?2 RETURNING id, nickname",
        )
        .bind(&[hash(&token).into(), hash(&code).into()])?
        .first(None)
        .await?;
    let player =
        player.ok_or_else(|| ApiError::invalid("wrong_code", "Koda za obnovitev ni pravilna."))?;
    Ok(Json(Credentials {
        player,
        token,
        recovery_code: body.recovery_code,
    }))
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
