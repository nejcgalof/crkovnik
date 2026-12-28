use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use crkovnik_core::api::{CreateGroupRequest, Group, JoinGroupRequest};
use serde::Deserialize;
use worker::{D1Database, D1PreparedStatement};

use crate::{
    AppState,
    auth::{Auth, hex, normalize_code, random_bytes, random_code},
    clock::{Today, utc_now},
    error::{ApiError, ApiResult},
    invites::delete_accepted,
    players::clean_name,
};

const MAX_GROUPS: u32 = 10;
pub const MAX_MEMBERS: u32 = 50;

const SELECT_GROUPS: &str = "SELECT g.id, g.name, g.invite_code,
        (SELECT count(*) FROM memberships c WHERE c.group_id = g.id) AS members
     FROM groups g JOIN memberships m ON m.group_id = g.id
     WHERE m.player_id = ?1";

#[derive(Deserialize)]
struct Count {
    n: u32,
}

pub fn delete_empty(db: &D1Database) -> D1PreparedStatement {
    db.prepare("DELETE FROM groups WHERE id NOT IN (SELECT group_id FROM memberships)")
}

/// Skupino vidijo samo njeni člani; za druge je, kot da je ni.
pub async fn require_member(db: &D1Database, group: &str, player: &str) -> ApiResult<()> {
    db.prepare("SELECT count(*) AS n FROM memberships WHERE group_id = ?1 AND player_id = ?2")
        .bind(&[group.into(), player.into()])?
        .first::<Count>(None)
        .await?
        .filter(|c| c.n > 0)
        .map(|_| ())
        .ok_or(ApiError::NotFound)
}

pub async fn groups_of(db: &D1Database, player: &str) -> ApiResult<Vec<Group>> {
    Ok(db
        .prepare(format!("{SELECT_GROUPS} ORDER BY g.name"))
        .bind(&[player.into()])?
        .all()
        .await?
        .results()?)
}

pub fn check_group_limit(groups: &[Group]) -> ApiResult<()> {
    if groups.len() as u32 >= MAX_GROUPS {
        return Err(ApiError::conflict(
            "too_many_groups",
            format!("Hkrati si lahko v največ {MAX_GROUPS} skupinah."),
        ));
    }
    Ok(())
}

#[worker::send]
pub async fn list(
    State(state): State<AppState>,
    Auth(player): Auth,
) -> ApiResult<Json<Vec<Group>>> {
    Ok(Json(groups_of(&state.db()?, &player.id).await?))
}

#[worker::send]
pub async fn create(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(today): Today,
    Json(body): Json<CreateGroupRequest>,
) -> ApiResult<(StatusCode, Json<Group>)> {
    let db = state.db()?;
    check_group_limit(&groups_of(&db, &player.id).await?)?;
    let group = Group {
        id: hex(&random_bytes::<16>()?),
        name: clean_name(&body.name, 30)?,
        invite_code: random_code(6)?,
        members: 1,
    };
    db.batch(vec![
        db.prepare(
            "INSERT INTO groups (id, name, invite_code, created_at) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(&[
            group.id.as_str().into(),
            group.name.as_str().into(),
            group.invite_code.as_str().into(),
            utc_now().to_rfc3339().into(),
        ])?,
        db.prepare("INSERT INTO memberships (group_id, player_id, joined_on) VALUES (?1, ?2, ?3)")
            .bind(&[
                group.id.as_str().into(),
                player.id.into(),
                today.to_string().into(),
            ])?,
    ])
    .await?;
    Ok((StatusCode::CREATED, Json(group)))
}

#[worker::send]
pub async fn join(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(today): Today,
    Json(body): Json<JoinGroupRequest>,
) -> ApiResult<Json<Group>> {
    let db = state.db()?;
    let code = normalize_code(&body.invite_code);
    let mine = groups_of(&db, &player.id).await?;
    if let Some(group) = mine.iter().find(|g| g.invite_code == code) {
        return Ok(Json(group.clone()));
    }
    check_group_limit(&mine)?;

    // Pogoj je del vnosa, zato meje članov ne preseže niti sočasna pridružitev.
    db.batch(vec![
        db.prepare(
            "INSERT INTO memberships (group_id, player_id, joined_on)
             SELECT g.id, ?2, ?3 FROM groups g
             WHERE g.invite_code = ?1
               AND (SELECT count(*) FROM memberships c WHERE c.group_id = g.id) < ?4",
        )
        .bind(&[
            code.as_str().into(),
            player.id.as_str().into(),
            today.to_string().into(),
            MAX_MEMBERS.into(),
        ])?,
        delete_accepted(&db, &player.id)?,
    ])
    .await?;
    let joined = groups_of(&db, &player.id)
        .await?
        .into_iter()
        .find(|g| g.invite_code == code);
    joined.map(Json).ok_or_else(|| {
        ApiError::invalid(
            "wrong_invite",
            "Koda skupine ni pravilna ali pa je skupina polna.",
        )
    })
}

#[worker::send]
pub async fn leave(
    State(state): State<AppState>,
    Auth(player): Auth,
    Path(group): Path<String>,
) -> ApiResult<StatusCode> {
    let db = state.db()?;
    require_member(&db, &group, &player.id).await?;
    db.batch(vec![
        db.prepare("DELETE FROM memberships WHERE group_id = ?1 AND player_id = ?2")
            .bind(&[group.into(), player.id.into()])?,
        delete_empty(&db),
    ])
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
