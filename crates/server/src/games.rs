use axum::{Json, extract::State};
use chrono::NaiveDate;
use crkovnik_core::{
    api::{Game, GameStatus, Guess, GuessRequest, Stats},
    calendar,
    game::{MAX_ATTEMPTS, mark_guess, points},
    stats::{self, Played},
    word::Word,
};
use serde::Deserialize;
use worker::D1Database;

use crate::{
    AppState,
    auth::{Auth, random_bytes},
    clock::Today,
    dictionary,
    error::{ApiError, ApiResult},
};

#[derive(Deserialize)]
struct WordRow {
    word: String,
}

fn parse_stored(row: WordRow) -> ApiResult<Word> {
    Word::parse(&row.word)
        .ok_or_else(|| ApiError::Internal(format!("neveljavna beseda v bazi: {}", row.word)))
}

pub async fn stored_answer(db: &D1Database, date: NaiveDate) -> ApiResult<Option<Word>> {
    db.prepare("SELECT word FROM daily_words WHERE date = ?1")
        .bind(&[date.to_string().into()])?
        .first(None)
        .await?
        .map(parse_stored)
        .transpose()
}

/// Beseda dneva. Prvi zahtevek v dnevu jo izžreba, baza pa poskrbi, da ob
/// sočasnih zahtevkih obvelja ena sama.
async fn daily_answer(db: &D1Database, date: NaiveDate) -> ApiResult<Word> {
    if let Some(word) = stored_answer(db, date).await? {
        return Ok(word);
    }
    let length = calendar::word_length(date);
    let used = db
        .prepare("SELECT word FROM daily_words WHERE length(word) = ?1 ORDER BY date")
        .bind(&[(length as u32).into()])?
        .all()
        .await?
        .results::<WordRow>()?
        .into_iter()
        .map(parse_stored)
        .collect::<ApiResult<Vec<_>>>()?;
    let word = dictionary::pick_answer(length, &used, u32::from_le_bytes(random_bytes()?))
        .ok_or_else(|| ApiError::Internal(format!("ni rešitev dolžine {length}")))?;
    db.prepare("INSERT OR IGNORE INTO daily_words (date, word) VALUES (?1, ?2)")
        .bind(&[date.to_string().into(), word.to_string().into()])?
        .run()
        .await?;
    stored_answer(db, date)
        .await?
        .ok_or_else(|| ApiError::Internal("beseda dneva se ni shranila".to_owned()))
}

async fn guessed_words(db: &D1Database, player: &str, date: NaiveDate) -> ApiResult<Vec<Word>> {
    db.prepare("SELECT word FROM guesses WHERE player_id = ?1 AND date = ?2 ORDER BY attempt")
        .bind(&[player.into(), date.to_string().into()])?
        .all()
        .await?
        .results::<WordRow>()?
        .into_iter()
        .map(parse_stored)
        .collect()
}

/// Poskusi igralca z oznakami, ne da bi igro začel ali spremenil.
pub async fn played(db: &D1Database, player: &str, date: NaiveDate) -> ApiResult<Vec<Guess>> {
    let guesses = guessed_words(db, player, date).await?;
    Ok(match stored_answer(db, date).await? {
        Some(answer) => view(date, &answer, &guesses).guesses,
        None => Vec::new(),
    })
}

fn view(date: NaiveDate, answer: &Word, guesses: &[Word]) -> Game {
    let attempts = guesses.len() as u8;
    let solved = guesses.last() == Some(answer);
    let status = match attempts {
        0 => GameStatus::Waiting,
        _ if solved => GameStatus::Solved,
        n if n >= MAX_ATTEMPTS => GameStatus::Failed,
        _ => GameStatus::Playing,
    };
    let finished = matches!(status, GameStatus::Solved | GameStatus::Failed);
    Game {
        date,
        length: answer.len(),
        max_attempts: MAX_ATTEMPTS,
        status,
        guesses: guesses
            .iter()
            .map(|g| Guess {
                word: g.to_string(),
                marks: mark_guess(answer, g),
            })
            .collect(),
        points: finished.then(|| points(attempts, solved)),
        answer: finished.then(|| answer.to_string()),
    }
}

#[worker::send]
pub async fn today(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(date): Today,
) -> ApiResult<Json<Game>> {
    let db = state.db()?;
    let answer = daily_answer(&db, date).await?;
    let guesses = guessed_words(&db, &player.id, date).await?;
    Ok(Json(view(date, &answer, &guesses)))
}

#[derive(Deserialize)]
struct ResultRow {
    date: NaiveDate,
    solved: u8,
    attempts: u8,
}

#[worker::send]
pub async fn stats(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(today): Today,
) -> ApiResult<Json<Stats>> {
    let games: Vec<Played> = state
        .db()?
        .prepare("SELECT date, solved, attempts FROM results WHERE player_id = ?1 ORDER BY date")
        .bind(&[player.id.into()])?
        .all()
        .await?
        .results::<ResultRow>()?
        .into_iter()
        .map(|r| Played {
            date: r.date,
            solved: r.solved == 1,
            attempts: r.attempts,
        })
        .collect();
    Ok(Json(stats::stats(&games, today)))
}

#[worker::send]
pub async fn guess(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(date): Today,
    Json(body): Json<GuessRequest>,
) -> ApiResult<Json<Game>> {
    if body.date != date {
        return Err(ApiError::conflict(
            "day_changed",
            "Začel se je nov dan, čaka te nova beseda.",
        ));
    }
    let word = Word::parse(&body.word).ok_or_else(|| {
        ApiError::invalid("invalid_word", "Beseda sme imeti samo slovenske črke.")
    })?;
    let length = calendar::word_length(date);
    if word.len() != length {
        return Err(ApiError::invalid(
            "wrong_length",
            format!("Današnja beseda ima {length} črk."),
        ));
    }
    if !dictionary::is_allowed(&word) {
        return Err(ApiError::invalid(
            "unknown_word",
            "Te besede ni v slovarju. Poskus ne šteje.",
        ));
    }

    let db = state.db()?;
    let answer = daily_answer(&db, date).await?;
    let mut guesses = guessed_words(&db, &player.id, date).await?;
    if view(date, &answer, &guesses).answer.is_some() {
        return Err(ApiError::conflict(
            "already_finished",
            "Današnja beseda je že odigrana.",
        ));
    }
    if guesses.contains(&word) {
        return Err(ApiError::invalid(
            "already_guessed",
            "Ta beseda je že med tvojimi poskusi.",
        ));
    }

    guesses.push(word);
    let game = view(date, &answer, &guesses);
    let attempt = guesses.len() as u32;
    let mut statements = vec![
        db.prepare("INSERT INTO guesses (player_id, date, attempt, word) VALUES (?1, ?2, ?3, ?4)")
            .bind(&[
                player.id.as_str().into(),
                date.to_string().into(),
                attempt.into(),
                guesses[guesses.len() - 1].to_string().into(),
            ])?,
    ];
    if let Some(points) = game.points {
        statements.push(
            db.prepare(
                "INSERT INTO results (player_id, date, solved, attempts, points)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )
            .bind(&[
                player.id.as_str().into(),
                date.to_string().into(),
                u32::from(game.status == GameStatus::Solved).into(),
                attempt.into(),
                points.into(),
            ])?,
        );
    }
    // Ključ (igralec, dan, poskus) prepreči, da bi dvojni dotik porabil dva poskusa.
    if let Err(e) = db.batch(statements).await {
        let e = ApiError::from(e);
        return Err(if e.is_duplicate() {
            ApiError::conflict("guess_in_progress", "Prejšnji poskus se še obdeluje.")
        } else {
            e
        });
    }
    Ok(Json(game))
}
