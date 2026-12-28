//! Zgodovina skupine: zmage, nizi, rekordni teden in zmagovalci mesecev.

use axum::{
    Json,
    extract::{Path, State},
};
use chrono::{Months, NaiveDate};
use crkovnik_core::{
    api::{BestWeek, GroupHistory, HistoryEntry, MonthResult, Player},
    calendar,
};
use serde::Deserialize;

use crate::{
    AppState, auth::Auth, clock::Today, error::ApiResult, groups::require_member,
    standings::record_winners,
};

/// Koliko končanih mesecev pokaže zgodovina.
const MONTHS_SHOWN: u32 = 12;

#[derive(Deserialize)]
struct MemberRow {
    id: String,
    nickname: String,
    days_won: u32,
    weeks_won: u32,
    months_won: u32,
    best_streak: u32,
}

/// Igralec, ki si z drugimi v istem obdobju deli prvo mesto.
#[derive(Deserialize)]
struct FirstRow {
    start_date: NaiveDate,
    points: u32,
    id: String,
    nickname: String,
}

impl FirstRow {
    fn player(&self) -> Player {
        Player {
            id: self.id.clone(),
            nickname: self.nickname.clone(),
        }
    }
}

fn months(rows: &[FirstRow], this_month: NaiveDate) -> Vec<MonthResult> {
    rows.chunk_by(|a, b| a.start_date == b.start_date)
        .map(|first| MonthResult {
            month: first[0].start_date,
            is_final: first[0].start_date < this_month,
            points: first[0].points,
            players: first.iter().map(FirstRow::player).collect(),
        })
        .collect()
}

#[worker::send]
pub async fn show(
    State(state): State<AppState>,
    Auth(player): Auth,
    Today(today): Today,
    Path(group): Path<String>,
) -> ApiResult<Json<GroupHistory>> {
    let db = state.db()?;
    require_member(&db, &group, &player.id).await?;
    record_winners(&db, today, Some(&group)).await?;

    // Zaporedni dnevi imajo enako razliko med datumom in zaporedno številko.
    let members: Vec<MemberRow> = db
        .prepare(
            "WITH solved AS (
                 SELECT r.player_id, julianday(r.date)
                        - row_number() OVER (PARTITION BY r.player_id ORDER BY r.date) AS run
                 FROM memberships m
                 JOIN results r ON r.player_id = m.player_id AND r.date >= m.joined_on
                 WHERE m.group_id = ?1 AND r.solved = 1
             ), streaks AS (
                 SELECT player_id, count(*) AS days FROM solved GROUP BY player_id, run
             ), won AS (
                 SELECT player_id, sum(period = 'day') AS days, sum(period = 'week') AS weeks,
                        sum(period = 'month') AS months
                 FROM winners WHERE group_id = ?1 GROUP BY player_id
             )
             SELECT p.id, p.nickname, coalesce(w.days, 0) AS days_won,
                    coalesce(w.weeks, 0) AS weeks_won, coalesce(w.months, 0) AS months_won,
                    coalesce((SELECT max(days) FROM streaks s WHERE s.player_id = p.id), 0)
                        AS best_streak
             FROM memberships m
             JOIN players p ON p.id = m.player_id
             LEFT JOIN won w ON w.player_id = p.id
             WHERE m.group_id = ?1
             ORDER BY months_won DESC, weeks_won DESC, days_won DESC, p.name_key",
        )
        .bind(&[group.as_str().into()])?
        .all()
        .await?
        .results()?;

    // Ob enakih točkah rekord ostane tistemu, ki ga je dosegel prvi.
    let best_week: Vec<FirstRow> = db
        .prepare(
            "SELECT start_date, points, id, nickname FROM (
                 SELECT *, rank() OVER (ORDER BY points DESC, start_date) AS place FROM (
                     SELECT date(r.date, 'weekday 0', '-6 days') AS start_date,
                            sum(r.points) AS points, p.id, p.nickname
                     FROM memberships m
                     JOIN players p ON p.id = m.player_id
                     JOIN results r ON r.player_id = m.player_id AND r.date >= m.joined_on
                     WHERE m.group_id = ?1
                     GROUP BY start_date, p.id
                 )
             ) WHERE place = 1 AND points > 0 ORDER BY nickname",
        )
        .bind(&[group.as_str().into()])?
        .all()
        .await?
        .results()?;

    // Za tekoči mesec še ni zmagovalca, samo vodilni.
    let this_month = calendar::month_start(today);
    let since = this_month
        .checked_sub_months(Months::new(MONTHS_SHOWN))
        .unwrap_or(this_month);
    let first: Vec<FirstRow> = db
        .prepare(
            "SELECT start_date, points, id, nickname FROM (
                 SELECT ?2 AS start_date, sum(r.points) AS points, p.id, p.nickname,
                        rank() OVER (ORDER BY sum(r.points) DESC) AS place
                 FROM memberships m
                 JOIN players p ON p.id = m.player_id
                 JOIN results r ON r.player_id = m.player_id AND r.date >= m.joined_on
                 WHERE m.group_id = ?1 AND r.date >= ?2
                 GROUP BY p.id
             ) WHERE place = 1 AND points > 0
             UNION ALL
             SELECT w.start_date, w.points, p.id, p.nickname
             FROM winners w JOIN players p ON p.id = w.player_id
             WHERE w.group_id = ?1 AND w.period = 'month' AND w.start_date >= ?3
             ORDER BY start_date DESC, nickname",
        )
        .bind(&[
            group.into(),
            this_month.to_string().into(),
            since.to_string().into(),
        ])?
        .all()
        .await?
        .results()?;

    Ok(Json(GroupHistory {
        members: members
            .into_iter()
            .map(|m| HistoryEntry {
                player: Player {
                    id: m.id,
                    nickname: m.nickname,
                },
                days_won: m.days_won,
                weeks_won: m.weeks_won,
                months_won: m.months_won,
                best_streak: m.best_streak,
            })
            .collect(),
        best_week: best_week.first().map(|first| BestWeek {
            week_start: first.start_date,
            points: first.points,
            players: best_week.iter().map(FirstRow::player).collect(),
        }),
        months: months(&first, this_month),
    }))
}
