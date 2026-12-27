//! Povezava z `Winners.kt`, ki ponoči prevzame zmagovalce in jih zjutraj
//! pokaže. Teče tudi, ko je aplikacija zaprta.

use tauri::{
    AppHandle, Runtime,
    plugin::{Builder, TauriPlugin},
};

#[cfg(target_os = "android")]
struct Winners<R: Runtime>(tauri::plugin::PluginHandle<R>);

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("winners")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let handle =
                    _api.register_android_plugin("si.nejcgalof.crkovnik", "WinnersPlugin")?;
                _app.manage(Winners(handle));
            }
            Ok(())
        })
        .build()
}

/// Brez žetona se obvestila o zmagovalcih izklopijo.
#[cfg(target_os = "android")]
pub fn watch<R: Runtime>(app: &AppHandle<R>, token: Option<String>) -> Result<(), String> {
    use tauri::Manager;

    #[derive(serde::Serialize)]
    struct Arguments {
        url: &'static str,
        token: Option<String>,
    }
    app.state::<Winners<R>>()
        .0
        .run_mobile_plugin(
            "watch",
            Arguments {
                url: crate::SERVER,
                token,
            },
        )
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "android"))]
pub fn watch<R: Runtime>(_app: &AppHandle<R>, _token: Option<String>) -> Result<(), String> {
    Ok(())
}
