use std::cmp::Reverse;

use axum::{
    Json,
    extract::{Path, State},
};
use chrono::{Days, NaiveDate};
use crkovnik_core::{
    api::{
        Announcement, DayEntry, DayStandings, GameStatus, Player, Reaction, ReactionKind,
        WeekEntry, WeekStandings,
    },
    calendar,
    game::ranks,
    text,
};
use serde::Deserialize;
use worker::{D1Database, wasm_bindgen::JsValue};

use crate::{
    AppState,
    auth::Auth,
    clock::Today,
    error::{ApiError, ApiResult},
    games::stored_answer,
    groups::{groups_of, require_member},
};

/// Zapiše zmagovalce končanih dni, tednov in mesecev, ki še niso zapisani. Klic sme
/// ponoviti kdorkoli in kadarkoli: že zapisan izid se ne spremeni več.
///
/// Pogleda dva tedna in en mesec nazaj, zato nadomesti tudi izpuščeno nočno opravilo.
pub async fn record_winners(
    db: &D1Database,
    today: NaiveDate,
    group: Option<&str>,
) -> ApiResult<()> {
    let this_week = calendar::week_start(today);
    let two_weeks_ago = this_week - Days::new(14);
    let this_month = calendar::month_start(today);
    let last_month = calendar::month_start(this_month - Days::new(1));
    let group = group.map_or(JsValue::NULL, JsValue::from);
    let statement = |period: &str, start: &str, since: NaiveDate, until: NaiveDate| {
        db.prepare(format!(
            "INSERT OR IGNORE INTO winners (group_id, period, start_date, player_id, points)
             SELECT group_id, '{period}', start_date, player_id, points FROM (
                 SELECT m.group_id, {start} AS start_date, m.player_id, sum(r.points) AS points,
                        rank() OVER (PARTITION BY m.group_id, {start}
                                     ORDER BY sum(r.points) DESC) AS place
                 FROM memberships m
                 JOIN results r ON r.player_id = m.player_id AND r.date >= m.joined_on
                 WHERE r.date >= ?1 AND r.date < ?2 AND (?3 IS NULL OR m.group_id = ?3)
                 GROUP BY m.group_id, start_date, m.player_id
             ) t
             WHERE place = 1 AND points > 0 AND NOT EXISTS (
                 SELECT 1 FROM winners w
                 WHERE w.group_id = t.group_id AND w.period = '{period}'
                   AND w.start_date = t.start_date)"
        ))
        .bind(&[
            since.to_string().into(),
            until.to_string().into(),
            group.clone(),
        ])
    };
    db.batch(vec![
        statement("day", "r.date", two_weeks_ago, today)?,
        // Naslednja nedelja (ali isti dan) minus šest dni je ponedeljek.
        statement(
            "week",
            "date(r.date, 'weekday 0', '-6 days')",
            two_weeks_ago,
            this_week,
        )?,
        statement(
            "month",
            "date(r.date, 'start of month')",
            last_month,
            this_month,
        )?,
    ])
    .await?;
    Ok(())
}

async fn winners(
    db: &D1Database,
    group: &str,
    period: &str,
    start: NaiveDate,
) -> ApiResult<Vec<Player>> {
    Ok(db
        .prepare(
            "SELECT p.id, p.nickname FROM winners w JOIN players p ON p.id = w.player_id
             WHERE w.group_id = ?1 AND w.period = ?2 AND w.start_date = ?3 ORDER BY p.nickname",
        )
        .bind(&[group.into(), period.into(), start.to_string().into()])?
        .all()
        .await?
        .results()?)
}

pub fn reject_future(date: NaiveDate, today: NaiveDate) -> ApiResult<()> {
    if date > today {
        return Err(ApiError::invalid("future_date", "Ta dan še ni prišel."));
    }
    Ok(())
}

#[derive(Deserialize)]
struct DayRow {
    id: String,
    nickname: String,
    started: u8,
    solved: Option<u8>,
    points: Option<u8>,
}

#[derive(Deserialize)]
struct ReactionRow {
    target: String,
    kind: ReactionKind,
    id: String,
    nickname: String,
}

async fn reactions(db: &D1Database, group: &str, date: NaiveDate) -> ApiResult<Vec<ReactionRow>> {
    Ok(db
        .prepare(
            "SELECT r.player_id AS target, r.kind, p.id, p.nickname
             FROM reactions r JOIN players p ON p.id = r.reactor_id
             WHERE r.group_id = ?1 AND r.date = ?2 ORDER BY p.name_key",
        )
        .bind(&[group.into(), date.to_string().into()])?
        .all()
        .await?
        .results()?)
}

#[worker::send]
pub async fn day(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(today): Today,
    Path((group, date)): Path<(String, NaiveDate)>,
) -> ApiResult<Json<DayStandings>> {
    let db = state.db()?;
    require_member(&db, &group, &player.id).await?;
    reject_future(date, today)?;
    let is_final = date < today;
    if is_final {
        record_winners(&db, today, Some(&group)).await?;
    }
    let mut rows: Vec<DayRow> = db
        .prepare(
            "SELECT p.id, p.nickname, r.solved, r.points,
                    (SELECT count(*) FROM guesses g
                     WHERE g.player_id = p.id AND g.date = ?2) AS started
             FROM memberships m
             JOIN players p ON p.id = m.player_id
             LEFT JOIN results r ON r.player_id = p.id AND r.date = ?2
             WHERE m.group_id = ?1 AND m.joined_on <= ?2",
        )
        .bind(&[group.as_str().into(), date.to_string().into()])?
        .all()
        .await?
        .results()?;
    rows.sort_by_cached_key(|r| (Reverse(r.points), r.nickname.to_lowercase()));
    let finished: Vec<u32> = rows
        .iter()
        .filter_map(|r| r.points)
        .map(u32::from)
        .collect();
    let ranks = ranks(&finished);

    let i_finished = rows.iter().any(|r| r.id == player.id && r.points.is_some());
    let (answer, reactions) = if is_final || i_finished {
        (
            stored_answer(&db, date).await?.map(|w| w.to_string()),
            reactions(&db, &group, date).await?,
        )
    } else {
        (None, Vec::new())
    };
    let entries = rows
        .into_iter()
        .enumerate()
        .map(|(i, r)| DayEntry {
            reactions: reactions
                .iter()
                .filter(|reaction| reaction.target == r.id)
                .map(|reaction| Reaction {
                    player: Player {
                        id: reaction.id.clone(),
                        nickname: reaction.nickname.clone(),
                    },
                    kind: reaction.kind,
                })
                .collect(),
            player: Player {
                id: r.id,
                nickname: r.nickname,
            },
            status: match (r.solved, r.started) {
                (Some(0), _) => GameStatus::Failed,
                (Some(_), _) => GameStatus::Solved,
                (None, 0) => GameStatus::Waiting,
                (None, _) => GameStatus::Playing,
            },
            attempts: r.started,
            points: r.points,
            // Nedokončani so zaradi urejenosti vedno za končanimi.
            rank: ranks.get(i).copied(),
        })
        .collect();
    Ok(Json(DayStandings {
        date,
        is_final,
        answer,
        entries,
        winners: winners(&db, &group, "day", date).await?,
    }))
}

#[derive(Deserialize)]
struct MemberRow {
    id: String,
    nickname: String,
    weeks_won: u32,
}

#[derive(Deserialize)]
struct PointsRow {
    player_id: String,
    date: NaiveDate,
    points: u8,
}

#[worker::send]
pub async fn week(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(today): Today,
    Path((group, date)): Path<(String, NaiveDate)>,
) -> ApiResult<Json<WeekStandings>> {
    let db = state.db()?;
    require_member(&db, &group, &player.id).await?;
    let days = calendar::week_days(date);
    let (start, end) = (days[0], days[6]);
    reject_future(start, today)?;
    record_winners(&db, today, Some(&group)).await?;

    let members: Vec<MemberRow> = db
        .prepare(
            "SELECT p.id, p.nickname,
                    (SELECT count(*) FROM winners w
                     WHERE w.group_id = m.group_id AND w.period = 'week'
                       AND w.player_id = p.id) AS weeks_won
             FROM memberships m JOIN players p ON p.id = m.player_id
             WHERE m.group_id = ?1 AND m.joined_on <= ?2",
        )
        .bind(&[group.as_str().into(), end.to_string().into()])?
        .all()
        .await?
        .results()?;
    let results: Vec<PointsRow> = db
        .prepare(
            "SELECT r.player_id, r.date, r.points
             FROM memberships m
             JOIN results r ON r.player_id = m.player_id AND r.date >= m.joined_on
             WHERE m.group_id = ?1 AND r.date BETWEEN ?2 AND ?3",
        )
        .bind(&[
            group.as_str().into(),
            start.to_string().into(),
            end.to_string().into(),
        ])?
        .all()
        .await?
        .results()?;

    let mut entries: Vec<WeekEntry> = members
        .into_iter()
        .map(|m| {
            let days = days.map(|d| {
                results
                    .iter()
                    .find(|r| r.player_id == m.id && r.date == d)
                    .map(|r| r.points)
            });
            WeekEntry {
                points: days.iter().flatten().copied().map(u32::from).sum(),
                player: Player {
                    id: m.id,
                    nickname: m.nickname,
                },
                rank: 0,
                days,
                weeks_won: m.weeks_won,
            }
        })
        .collect();
    entries.sort_by_cached_key(|e| (Reverse(e.points), e.player.nickname.to_lowercase()));
    let points: Vec<u32> = entries.iter().map(|e| e.points).collect();
    for (entry, rank) in entries.iter_mut().zip(ranks(&points)) {
        entry.rank = rank;
    }
    Ok(Json(WeekStandings {
        week_start: start,
        is_final: end < today,
        entries,
        winners: winners(&db, &group, "week", start).await?,
    }))
}

#[derive(Deserialize)]
struct WinnerRow {
    group_id: String,
    group_name: String,
    period: String,
    points: u32,
    nickname: String,
}

/// Ena vrstica za vsak dan ali teden v skupini. Ime skupine je odveč, če je
/// igralec samo v eni. Vrstice istega izida morajo biti skupaj.
fn announcement_lines(rows: &[WinnerRow], several_groups: bool) -> Vec<String> {
    rows.chunk_by(|a, b| (&a.group_id, &a.period) == (&b.group_id, &b.period))
        .map(|winners| {
            let first = &winners[0];
            let names: Vec<String> = winners.iter().map(|w| w.nickname.clone()).collect();
            let period = if first.period == "week" {
                "teden"
            } else {
                "dan"
            };
            let group = if several_groups {
                format!("{}: ", first.group_name)
            } else {
                String::new()
            };
            format!(
                "{group}{} {} {period} ({})",
                text::list(&names),
                text::wins(names.len()),
                text::points(first.points)
            )
        })
        .collect()
}

/// Zmagovalci včerajšnjega dne, ob ponedeljkih tudi prejšnjega tedna.
#[worker::send]
pub async fn announcement(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(today): Today,
) -> ApiResult<Json<Announcement>> {
    let db = state.db()?;
    let groups = groups_of(&db, &player.id).await?;
    for group in &groups {
        record_winners(&db, today, Some(&group.id)).await?;
    }
    let yesterday = today - Days::new(1);
    let week = calendar::week_start(yesterday);
    let week_ended = calendar::week_start(today) == today;
    let rows: Vec<WinnerRow> = db
        .prepare(
            "SELECT g.id AS group_id, g.name AS group_name, w.period, w.points, p.nickname
             FROM memberships m
             JOIN groups g ON g.id = m.group_id
             JOIN winners w ON w.group_id = m.group_id
             JOIN players p ON p.id = w.player_id
             WHERE m.player_id = ?1 AND m.joined_on <= ?2
               AND ((w.period = 'day' AND w.start_date = ?2)
                    OR (w.period = 'week' AND w.start_date = ?3 AND ?4 = 1))
             ORDER BY g.name, g.id, w.period DESC, p.nickname",
        )
        .bind(&[
            player.id.into(),
            yesterday.to_string().into(),
            week.to_string().into(),
            u32::from(week_ended).into(),
        ])?
        .all()
        .await?
        .results()?;
    Ok(Json(Announcement {
        date: yesterday,
        title: "Znani so zmagovalci".to_owned(),
        lines: announcement_lines(&rows, groups.len() > 1),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(group: &str, period: &str, points: u32, nickname: &str) -> WinnerRow {
        WinnerRow {
            group_id: group.to_owned(),
            group_name: group.to_owned(),
            period: period.to_owned(),
            points,
            nickname: nickname.to_owned(),
        }
    }

    #[test]
    fn announces_ties_together() {
        let rows = [
            row("Druščina", "week", 21, "Ana"),
            row("Druščina", "week", 21, "Bor"),
            row("Druščina", "day", 5, "Cene"),
            row("Služba", "day", 2, "Ana"),
        ];
        assert_eq!(
            announcement_lines(&rows, true),
            [
                "Druščina: Ana in Bor osvojita teden (21 točk)",
                "Druščina: Cene osvoji dan (5 točk)",
                "Služba: Ana osvoji dan (2 točki)",
            ]
        );
        assert_eq!(
            announcement_lines(&rows[2..3], false),
            ["Cene osvoji dan (5 točk)"]
        );
        assert!(announcement_lines(&[], false).is_empty());
    }
}
