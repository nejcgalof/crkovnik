//! Vabila v skupino: po vzdevku znotraj igre in po povezavi s kodo.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::Redirect,
};
use crkovnik_core::{
    api::{Group, GroupPreview, Inbox, Invite, InviteRequest},
    name,
};
use serde::Deserialize;
use worker::{D1Database, D1PreparedStatement};

use crate::{
    AppState,
    auth::{Auth, normalize_code},
    clock::{Today, utc_now},
    error::{ApiError, ApiResult},
    groups::{MAX_MEMBERS, check_group_limit, groups_of, require_member},
};

/// Več nerešenih vabil bi pomenilo, da kdo nadleguje.
const MAX_PENDING: u32 = 20;

/// Pobriše vabila v skupine, katerih član je igralec že postal.
pub fn delete_accepted(db: &D1Database, player: &str) -> ApiResult<D1PreparedStatement> {
    Ok(db
        .prepare(
            "DELETE FROM group_invites WHERE player_id = ?1
               AND group_id IN (SELECT group_id FROM memberships WHERE player_id = ?1)",
        )
        .bind(&[player.into()])?)
}

#[derive(Deserialize)]
struct NameRow {
    name_key: Option<String>,
}

/// Vse, kar igralca čaka ob odprtju aplikacije.
#[worker::send]
pub async fn inbox(State(state): State<AppState>, Auth(player): Auth) -> ApiResult<Json<Inbox>> {
    let db = state.db()?;
    let invites: Vec<Invite> = db
        .prepare(
            "SELECT i.group_id, g.name AS group_name, p.nickname AS invited_by
             FROM group_invites i
             JOIN groups g ON g.id = i.group_id
             JOIN players p ON p.id = i.invited_by
             WHERE i.player_id = ?1 ORDER BY i.created_at",
        )
        .bind(&[player.id.as_str().into()])?
        .all()
        .await?
        .results()?;
    let row: Option<NameRow> = db
        .prepare("SELECT name_key FROM players WHERE id = ?1")
        .bind(&[player.id.into()])?
        .first(None)
        .await?;
    Ok(Json(Inbox {
        name_taken: row.is_some_and(|r| r.name_key.is_none()),
        invites,
    }))
}

#[derive(Deserialize)]
struct Invited {
    id: String,
    member: u32,
    pending: u32,
}

#[worker::send]
pub async fn invite(
    State(state): State<AppState>,
    Auth(player): Auth,
    Path(group): Path<String>,
    Json(body): Json<InviteRequest>,
) -> ApiResult<StatusCode> {
    let db = state.db()?;
    require_member(&db, &group, &player.id).await?;
    let invited: Option<Invited> = db
        .prepare(
            "SELECT p.id,
                    (SELECT count(*) FROM memberships m
                     WHERE m.group_id = ?2 AND m.player_id = p.id) AS member,
                    (SELECT count(*) FROM group_invites i
                     WHERE i.player_id = p.id AND i.group_id <> ?2) AS pending
             FROM players p WHERE p.name_key = ?1",
        )
        .bind(&[name::key(&body.nickname).into(), group.as_str().into()])?
        .first(None)
        .await?;
    let invited = invited.ok_or_else(|| {
        ApiError::invalid(
            "unknown_player",
            "Igralca s tem vzdevkom ni. Preveri zapis.",
        )
    })?;
    if invited.member > 0 {
        return Err(ApiError::conflict(
            "already_member",
            "Ta igralec je že v skupini.",
        ));
    }
    if invited.pending >= MAX_PENDING {
        return Err(ApiError::conflict(
            "too_many_invites",
            "Ta igralec ima že preveč nerešenih vabil.",
        ));
    }
    // Ponovno vabilo v isto skupino ne naredi nič, prvo še čaka.
    db.prepare(
        "INSERT OR IGNORE INTO group_invites (player_id, group_id, invited_by, created_at)
         VALUES (?1, ?2, ?3, ?4)",
    )
    .bind(&[
        invited.id.into(),
        group.into(),
        player.id.into(),
        utc_now().to_rfc3339().into(),
    ])?
    .run()
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[worker::send]
pub async fn accept(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(today): Today,
    Path(group): Path<String>,
) -> ApiResult<Json<Group>> {
    let db = state.db()?;
    check_group_limit(&groups_of(&db, &player.id).await?)?;
    db.batch(vec![
        db.prepare(
            "INSERT OR IGNORE INTO memberships (group_id, player_id, joined_on)
             SELECT i.group_id, i.player_id, ?3 FROM group_invites i
             WHERE i.group_id = ?1 AND i.player_id = ?2
               AND (SELECT count(*) FROM memberships c WHERE c.group_id = i.group_id) < ?4",
        )
        .bind(&[
            group.as_str().into(),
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
        .find(|g| g.id == group);
    joined.map(Json).ok_or_else(|| {
        ApiError::invalid(
            "invite_gone",
            "Vabilo ne velja več ali pa je skupina polna.",
        )
    })
}

#[worker::send]
pub async fn decline(
    State(state): State<AppState>,
    Auth(player): Auth,
    Path(group): Path<String>,
) -> ApiResult<StatusCode> {
    state
        .db()?
        .prepare("DELETE FROM group_invites WHERE player_id = ?1 AND group_id = ?2")
        .bind(&[player.id.into(), group.into()])?
        .run()
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct PreviewRow {
    name: String,
    members: u32,
    joined: u32,
}

/// Kaj se skriva za kodo iz povezave, preden se igralec pridruži.
#[worker::send]
pub async fn preview(
    State(state): State<AppState>,
    Auth(player): Auth,
    Path(code): Path<String>,
) -> ApiResult<Json<GroupPreview>> {
    let row: Option<PreviewRow> = state
        .db()?
        .prepare(
            "SELECT g.name,
                    (SELECT count(*) FROM memberships m WHERE m.group_id = g.id) AS members,
                    (SELECT count(*) FROM memberships m
                     WHERE m.group_id = g.id AND m.player_id = ?2) AS joined
             FROM groups g WHERE g.invite_code = ?1",
        )
        .bind(&[normalize_code(&code).into(), player.id.into()])?
        .first(None)
        .await?;
    row.map(|r| {
        Json(GroupPreview {
            name: r.name,
            members: r.members,
            joined: r.joined > 0,
        })
    })
    .ok_or_else(|| ApiError::invalid("wrong_invite", "Skupine s to kodo ni več."))
}

/// Povezavo iz vabila odpre aplikacija; če je ni, igralec pristane na strani za
/// prenos, ki pokaže kodo.
pub async fn landing(Path(code): Path<String>) -> Redirect {
    Redirect::temporary(&format!("/?skupina={}", normalize_code(&code)))
}

/// S tem Android preveri, da povezave te strani sme odpirati najina aplikacija.
/// Odtis pripada ključu, s katerim je podpisan APK.
pub async fn asset_links() -> ([(&'static str, &'static str); 1], &'static str) {
    (
        [("content-type", "application/json")],
        r#"[{
  "relation": ["delegate_permission/common.handle_all_urls"],
  "target": {
    "namespace": "android_app",
    "package_name": "si.nejcgalof.crkovnik",
    "sha256_cert_fingerprints": ["D5:A6:3A:BE:DB:59:6C:F6:77:9C:3F:9F:78:CC:32:58:1D:33:D3:DD:3B:3D:2F:14:A1:93:5A:3E:6B:FE:91:3C"]
  }
}]"#,
    )
}
