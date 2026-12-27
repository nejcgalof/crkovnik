use tauri::{AppHandle, plugin::PermissionState};
use tauri_plugin_notification::{NotificationExt, Schedule};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

const CHANNEL: &str = "opomnik";
const FIRST_ID: i32 = 1000;
/// Več opomnikov hkrati vmesnik nikoli ne pošlje.
const MAX_REMINDERS: usize = 14;

/// Zamenja vse prej razporejene opomnike. Za dovoljenje vpraša šele, ko je
/// opomnik vklopljen.
#[tauri::command(async)]
pub fn set_reminders(app: AppHandle, times: Vec<String>) -> Result<(), String> {
    let times = times
        .iter()
        .take(MAX_REMINDERS)
        .map(|t| OffsetDateTime::parse(t, &Rfc3339).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    replace(&app, times).map_err(|e| e.to_string())
}

fn replace(app: &AppHandle, times: Vec<OffsetDateTime>) -> tauri_plugin_notification::Result<()> {
    let notifications = app.notification();
    #[cfg(mobile)]
    notifications.cancel((0..MAX_REMINDERS as i32).map(|i| FIRST_ID + i).collect())?;
    if times.is_empty() {
        return Ok(());
    }
    if notifications.permission_state()? != PermissionState::Granted
        && notifications.request_permission()? != PermissionState::Granted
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
