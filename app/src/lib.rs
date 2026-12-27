//! Ovoj Tauri: zaslone izriše `crates/ui`, tu je samo to, česar spletni pogled
//! ne zna.

mod notifications;
mod winners;

use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

/// Isti naslov kot v `crates/ui/src/api.rs`.
const SERVER: &str = match option_env!("CRKOVNIK_API_URL") {
    Some(url) => url,
    None => "http://localhost:8787",
};

/// Odpre prenos zadnjega APK-ja v brskalniku. Naslova vmesnik ne more izbrati.
#[tauri::command(async)]
fn open_download(app: AppHandle) -> Result<(), String> {
    app.opener()
        .open_url(format!("{SERVER}/crkovnik.apk"), None::<&str>)
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[expect(clippy::expect_used, reason = "brez okna aplikacija nima česa početi")]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(winners::init())
        .invoke_handler(tauri::generate_handler![
            notifications::set_notifications,
            open_download
        ])
        .run(tauri::generate_context!())
        .expect("aplikacije ni mogoče zagnati");
}
