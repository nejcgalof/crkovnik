//! Poteze drugih igralcev in odzivi nanje. Oboje je skrito, dokler igralec dneva
//! ne konča tudi sam, da nihče ne izve rešitve pred časom.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::NaiveDate;
use crkovnik_core::api::{Guess, ReactRequest};
use serde::Deserialize;
use worker::D1Database;

use crate::{
    AppState,
    auth::Auth,
    clock::Today,
    error::{ApiError, ApiResult},
    games::played,
    groups::require_member,
    standings::reject_future,
};

type ResultPath = (String, NaiveDate, String);

#[derive(Deserialize)]
struct Finished {
    me: u8,
    /// `None`, če igralec tisti dan še ni bil v skupini.
    them: Option<u8>,
}

/// Preveri, ali sme `me` videti dan igralca `them`, in pove, ali je ta končal.
async fn check_visible(
    db: &D1Database,
    today: NaiveDate,
    me: &str,
    (group, date, them): &ResultPath,
) -> ApiResult<bool> {
    require_member(db, group, me).await?;
    reject_future(*date, today)?;
    let finished: Option<Finished> = db
        .prepare(
            "SELECT EXISTS (SELECT 1 FROM results WHERE player_id = ?1 AND date = ?3) AS me,
                    (SELECT EXISTS (SELECT 1 FROM results r
                                    WHERE r.player_id = m.player_id AND r.date = ?3)
                     FROM memberships m
                     WHERE m.group_id = ?4 AND m.player_id = ?2 AND m.joined_on <= ?3) AS them",
        )
        .bind(&[
            me.into(),
            them.as_str().into(),
            date.to_string().into(),
            group.as_str().into(),
        ])?
        .first(None)
        .await?;
    let finished = finished.ok_or(ApiError::NotFound)?;
    let they_finished = finished.them.ok_or(ApiError::NotFound)? == 1;
    let is_final = *date < today;
    if !is_final && finished.me == 0 {
        return Err(ApiError::conflict(
            "still_hidden",
            "Poteze drugih vidiš, ko končaš tudi ti.",
        ));
    }
    if !is_final && !they_finished {
        return Err(ApiError::conflict(
            "still_playing",
            "Ta igralec današnje igre še ni končal.",
        ));
    }
    Ok(they_finished)
}

#[worker::send]
pub async fn show(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(today): Today,
    Path(path): Path<ResultPath>,
) -> ApiResult<Json<Vec<Guess>>> {
    let db = state.db()?;
    check_visible(&db, today, &player.id, &path).await?;
    let (_, date, them) = path;
    Ok(Json(played(&db, &them, date).await?))
}

#[worker::send]
pub async fn react(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(today): Today,
    Path(path): Path<ResultPath>,
    Json(body): Json<ReactRequest>,
) -> ApiResult<StatusCode> {
    let db = state.db()?;
    if !check_visible(&db, today, &player.id, &path).await? {
        return Err(ApiError::invalid(
            "no_result",
            "Ta igralec tisti dan ni končal igre.",
        ));
    }
    let (group, date, them) = path;
    if them == player.id {
        return Err(ApiError::invalid(
            "own_result",
            "Na svoj rezultat se ne moreš odzvati.",
        ));
    }
    let key = [
        group.into(),
        date.to_string().into(),
        them.into(),
        player.id.into(),
    ];
    match body.kind {
        Some(kind) => {
            let [group, date, them, me] = key;
            db.prepare(
                "INSERT OR REPLACE INTO reactions (group_id, date, player_id, reactor_id, kind)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )
            .bind(&[group, date, them, me, kind.id().into()])?
        }
        None => db
            .prepare(
                "DELETE FROM reactions
                 WHERE group_id = ?1 AND date = ?2 AND player_id = ?3 AND reactor_id = ?4",
            )
            .bind(&key)?,
    }
    .run()
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
