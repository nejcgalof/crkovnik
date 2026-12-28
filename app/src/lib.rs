//! Ovoj Tauri: zaslone izriše `crates/ui`, tu je samo to, česar spletni pogled
//! ne zna.

mod invites;
mod notifications;
mod share;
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

/// Odpre slovarski portal Fran; dovoljene so samo besede.
#[tauri::command(async)]
fn open_dictionary(app: AppHandle, word: String) -> Result<(), String> {
    if word.is_empty() || !word.chars().all(char::is_alphabetic) {
        return Err("neveljavna beseda".to_owned());
    }
    let url = tauri::Url::parse_with_params(
        "https://fran.si/iskanje",
        [("View", "1"), ("Query", word.as_str())],
    )
    .map_err(|e| e.to_string())?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[expect(clippy::expect_used, reason = "brez okna aplikacija nima česa početi")]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(winners::init())
        .plugin(share::init())
        .plugin(invites::init())
        .invoke_handler(tauri::generate_handler![
            notifications::set_notifications,
            open_download,
            open_dictionary,
            share::share_text,
            invites::watch_invites,
            invites::take_link
        ])
        .run(tauri::generate_context!())
        .expect("aplikacije ni mogoče zagnati");
}
