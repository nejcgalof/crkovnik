//! Povezava s `Share.kt`.

use tauri::{
    AppHandle, Runtime,
    plugin::{Builder, TauriPlugin},
};

#[cfg(target_os = "android")]
struct Share<R: Runtime>(tauri::plugin::PluginHandle<R>);

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("share")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let handle =
                    _api.register_android_plugin("si.nejcgalof.crkovnik", "SharePlugin")?;
                _app.manage(Share(handle));
            }
            Ok(())
        })
        .build()
}

#[cfg(target_os = "android")]
#[tauri::command(async)]
pub fn share_text(app: AppHandle, text: String) -> Result<(), String> {
    use tauri::Manager;

    #[derive(serde::Serialize)]
    struct Arguments {
        text: String,
    }
    app.state::<Share<tauri::Wry>>()
        .0
        .run_mobile_plugin("share", Arguments { text })
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "android"))]
#[tauri::command(async)]
pub fn share_text(_app: AppHandle, _text: String) -> Result<(), String> {
    Err("deljenje je na voljo samo na telefonu".to_owned())
}
