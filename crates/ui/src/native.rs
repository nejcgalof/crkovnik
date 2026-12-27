//! Klici v ovoj Tauri. V navadnem brskalniku, kjer ovoja ni, ne naredijo nič.

use js_sys::{Function, Promise, Reflect};
use serde::Serialize;
use serde_wasm_bindgen::Serializer;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// Ali aplikacija teče na telefonu in ne v brskalniku.
pub fn is_app() -> bool {
    Reflect::has(&js_sys::global(), &"__TAURI_INTERNALS__".into()).unwrap_or(false)
}

pub async fn invoke(command: &str, arguments: &impl Serialize) -> Result<(), JsValue> {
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

/// Odpre prenos zadnjega APK-ja v brskalniku telefona.
pub async fn open_download() -> Result<(), JsValue> {
    #[derive(Serialize)]
    struct NoArguments {}
    invoke("open_download", &NoArguments {}).await
}

/// Odpre besedo v slovarjih na portalu Fran.
pub async fn open_dictionary(word: &str) -> Result<(), JsValue> {
    #[derive(Serialize)]
    struct Arguments<'a> {
        word: &'a str,
    }
    invoke("open_dictionary", &Arguments { word }).await
}

/// Odpre izbiro aplikacije, v katero igralec pošlje besedilo.
pub async fn share_text(text: &str) -> Result<(), JsValue> {
    #[derive(Serialize)]
    struct Arguments<'a> {
        text: &'a str,
    }
    invoke("share_text", &Arguments { text }).await
}
