//! Ovoj Tauri: zaslone izriše `crates/ui`, tu je samo to, česar spletni pogled
//! ne zna.

mod reminder;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[expect(clippy::expect_used, reason = "brez okna aplikacija nima česa početi")]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![reminder::set_reminders])
        .run(tauri::generate_context!())
        .expect("aplikacije ni mogoče zagnati");
}
