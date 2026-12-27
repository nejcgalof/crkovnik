//! Obvestila na telefonu. Opomnik za neodigrano igro telefon sproži sam, brez
//! interneta, zato ga aplikacija ob vsakem odprtju in po končani igri razporedi
//! na novo. Po zmagovalce gre telefon na strežnik vsako noč.

use chrono::{DateTime, Days, NaiveDate, SecondsFormat, Utc};
use crkovnik_core::calendar;
use js_sys::{Function, Promise, Reflect};
use serde::Serialize;
use serde_wasm_bindgen::Serializer;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::store::Settings;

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
}

#[derive(Serialize)]
struct Arguments {
    schedule: Schedule,
}

/// `finished` je dan, ki ga je igralec že odigral. V navadnem brskalniku, kjer
/// ovoja Tauri ni, se ne zgodi nič.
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
    })
    .await;
}

pub async fn cancel_all() {
    send(Schedule {
        reminders: Vec::new(),
        winners_token: None,
    })
    .await;
}

async fn send(schedule: Schedule) {
    if let Err(e) = invoke("set_notifications", &Arguments { schedule }).await {
        leptos::logging::warn!("obvestil ni mogoče nastaviti: {e:?}");
    }
}

/// Odpre prenos zadnjega APK-ja v brskalniku telefona.
pub async fn open_download() -> Result<(), JsValue> {
    #[derive(Serialize)]
    struct NoArguments {}
    invoke("open_download", &NoArguments {}).await
}

async fn invoke(command: &str, arguments: &impl Serialize) -> Result<(), JsValue> {
    let tauri = Reflect::get(&js_sys::global(), &"__TAURI_INTERNALS__".into())?;
    if tauri.is_undefined() {
        return Ok(());
    }
    let invoke: Function = Reflect::get(&tauri, &"invoke".into())?.dyn_into()?;
    // Manjkajoča vrednost mora biti `null`, slovarji pa navadni objekti.
    let arguments = arguments.serialize(&Serializer::json_compatible())?;
    let promise: Promise = invoke
        .call2(&tauri, &command.into(), &arguments)?
        .dyn_into()?;
    JsFuture::from(promise).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: Settings = Settings {
        reminder: true,
        reminder_hour: 19,
        winners: true,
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
