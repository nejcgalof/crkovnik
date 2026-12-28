//! Povezava z `Invites.kt`, ki občasno preveri nova vabila v skupine in
//! prevzame povezavo, s katero je igralec odprl aplikacijo.

use tauri::{
    AppHandle, Runtime,
    plugin::{Builder, TauriPlugin},
};

#[cfg(target_os = "android")]
struct Invites<R: Runtime>(tauri::plugin::PluginHandle<R>);

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("invites")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let handle =
                    _api.register_android_plugin("si.nejcgalof.crkovnik", "InvitesPlugin")?;
                _app.manage(Invites(handle));
            }
            Ok(())
        })
        .build()
}

/// Brez žetona telefon vabil ne preverja. `seen` so skupine, katerih vabila je
/// igralec že videl.
#[cfg(target_os = "android")]
#[tauri::command(async)]
pub fn watch_invites(
    app: AppHandle,
    token: Option<String>,
    seen: Vec<String>,
) -> Result<(), String> {
    use tauri::Manager;

    #[derive(serde::Serialize)]
    struct Arguments {
        url: &'static str,
        token: Option<String>,
        seen: Vec<String>,
    }
    app.state::<Invites<tauri::Wry>>()
        .0
        .run_mobile_plugin(
            "watch",
            Arguments {
                url: crate::SERVER,
                token,
                seen,
            },
        )
        .map_err(|e| e.to_string())
}

/// Koda skupine iz povezave; vsako povezavo vrne samo enkrat.
#[cfg(target_os = "android")]
#[tauri::command(async)]
pub fn take_link(app: AppHandle) -> Result<Option<String>, String> {
    use tauri::Manager;

    #[derive(serde::Deserialize)]
    struct Link {
        code: Option<String>,
    }
    app.state::<Invites<tauri::Wry>>()
        .0
        .run_mobile_plugin::<Link>("takeLink", ())
        .map(|link| {
            link.code
                .filter(|c| !c.is_empty() && c.chars().all(|c| c.is_ascii_alphanumeric()))
        })
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "android"))]
#[tauri::command(async)]
pub fn watch_invites(
    _app: AppHandle,
    _token: Option<String>,
    _seen: Vec<String>,
) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_os = "android"))]
#[tauri::command(async)]
pub fn take_link(_app: AppHandle) -> Result<Option<String>, String> {
    Ok(None)
}
