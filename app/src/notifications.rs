use tauri::{AppHandle, plugin::PermissionState};
use tauri_plugin_notification::{NotificationExt, Schedule};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::winners;

const CHANNEL: &str = "opomnik";
const FIRST_ID: i32 = 1000;
/// Več opomnikov hkrati vmesnik nikoli ne pošlje.
const MAX_REMINDERS: usize = 14;

#[derive(serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Notifications {
    reminders: Vec<String>,
    winners_token: Option<String>,
    /// Vabila ureja `invites.rs`, tu štejejo samo za dovoljenje.
    invites: bool,
}

/// Zamenja vsa prej nastavljena obvestila. Za dovoljenje vpraša samo, če je
/// vklopljeno vsaj eno.
#[tauri::command(async)]
pub fn set_notifications(app: AppHandle, schedule: Notifications) -> Result<(), String> {
    let times = schedule
        .reminders
        .iter()
        .take(MAX_REMINDERS)
        .map(|t| OffsetDateTime::parse(t, &Rfc3339).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let any = !times.is_empty() || schedule.winners_token.is_some() || schedule.invites;
    winners::watch(&app, schedule.winners_token)?;
    replace_reminders(&app, times, any).map_err(|e| e.to_string())
}

fn replace_reminders(
    app: &AppHandle,
    times: Vec<OffsetDateTime>,
    ask: bool,
) -> tauri_plugin_notification::Result<()> {
    let notifications = app.notification();
    #[cfg(mobile)]
    notifications.cancel((0..MAX_REMINDERS as i32).map(|i| FIRST_ID + i).collect())?;
    if !ask
        || (notifications.permission_state()? != PermissionState::Granted
            && notifications.request_permission()? != PermissionState::Granted)
    {
        return Ok(());
    }
    #[cfg(target_os = "android")]
    notifications.create_channel(
        tauri_plugin_notification::Channel::builder(CHANNEL, "Opomnik za igro").build(),
    )?;
    for (id, date) in (FIRST_ID..).zip(times) {
        notifications
            .builder()
            .id(id)
            .channel_id(CHANNEL)
            .title("Današnja beseda te še čaka")
            .body("Do polnoči jo lahko še uganeš.")
            .icon("ic_notification")
            .auto_cancel()
            .schedule(Schedule::At {
                date,
                repeating: false,
                allow_while_idle: true,
            })
            .show()?;
    }
    Ok(())
}
