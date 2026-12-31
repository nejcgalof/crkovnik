//! Obvestila na telefonu. Opomnik za neodigrano igro telefon sproži sam, brez
//! interneta, zato ga aplikacija ob vsakem odprtju in po končani igri razporedi
//! na novo. Po zmagovalce gre telefon na strežnik vsako noč.

use chrono::{DateTime, Days, NaiveDate, SecondsFormat, Utc};
use crkovnik_core::calendar;
use serde::Serialize;

use crate::{native, store::Settings};

/// Če igralec aplikacije teden dni ne odpre, ga pustimo pri miru.
const DAYS_AHEAD: u64 = 7;

fn times(
    now: DateTime<Utc>,
    finished: Option<NaiveDate>,
    settings: Settings,
) -> Vec<DateTime<Utc>> {
    if !settings.reminder {
        return Vec::new();
    }
    let today = calendar::game_date(now);
    (0..DAYS_AHEAD)
        .map(|i| today + Days::new(i))
        .filter(|day| finished != Some(*day))
        .filter_map(|day| calendar::at_hour(day, settings.reminder_hour))
        .filter(|time| *time > now)
        .collect()
}

#[derive(Serialize)]
struct Schedule {
    reminders: Vec<String>,
    /// S tem žetonom telefon vpraša po zmagovalcih; `None` obvestila izklopi.
    winners_token: Option<String>,
    invites: bool,
}

#[derive(Serialize)]
struct Arguments {
    schedule: Schedule,
}

/// `finished` je dan, ki ga je igralec že odigral.
pub async fn schedule(
    now: DateTime<Utc>,
    finished: Option<NaiveDate>,
    settings: Settings,
    token: &str,
) {
    let reminders = times(now, finished, settings)
        .iter()
        .map(|t| t.to_rfc3339_opts(SecondsFormat::Secs, true))
        .collect();
    send(Schedule {
        reminders,
        winners_token: settings.winners.then(|| token.to_owned()),
        invites: settings.invites,
    })
    .await;
}

pub async fn cancel_all() {
    send(Schedule {
        reminders: Vec::new(),
        winners_token: None,
        invites: false,
    })
    .await;
    watch_invites(None, &[]).await;
}

/// `seen` so vabila, ki jih aplikacija že kaže in zanje obvestilo ni potrebno.
pub async fn watch_invites(token: Option<&str>, seen: &[String]) {
    if let Err(e) = native::watch_invites(token, seen).await {
        leptos::logging::warn!("vabil ni mogoče spremljati: {e:?}");
    }
}

async fn send(schedule: Schedule) {
    if let Err(e) = native::invoke("set_notifications", &Arguments { schedule }).await {
        leptos::logging::warn!("obvestil ni mogoče nastaviti: {e:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::KeyboardLayout;

    const ON: Settings = Settings {
        reminder: true,
        reminder_hour: 19,
        winners: true,
        invites: true,
        keyboard: KeyboardLayout::Qwertz,
    };

    fn plan(now: &str, finished: Option<&str>, settings: Settings) -> Vec<String> {
        times(
            now.parse().unwrap(),
            finished.map(|f| f.parse().unwrap()),
            settings,
        )
        .iter()
        .map(|t| t.format("%d.%H").to_string())
        .collect()
    }

    #[test]
    fn reminds_today_only_if_not_played_and_not_too_late() {
        let morning = "2026-12-20T08:00:00Z";
        assert_eq!(plan(morning, None, ON)[0], "20.18");
        assert_eq!(plan(morning, Some("2026-12-20"), ON)[0], "21.18");
        assert_eq!(plan("2026-12-20T18:30:00Z", None, ON)[0], "21.18");
        assert_eq!(plan(morning, Some("2026-12-19"), ON).len(), 7);
    }

    #[test]
    fn can_be_turned_off() {
        let off = Settings {
            reminder: false,
            ..ON
        };
        assert!(plan("2026-12-20T08:00:00Z", None, off).is_empty());
    }
}
