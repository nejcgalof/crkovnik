//! Podatki, ki ostanejo na telefonu.

use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

const SESSION: &str = "session";
const SETTINGS: &str = "settings";
const RECOVERY: &str = "recovery";
const SEEN_VERSION: &str = "seen_version";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub token: String,
    pub nickname: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub reminder: bool,
    pub reminder_hour: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            reminder: true,
            reminder_hour: 19,
        }
    }
}

// Če shramba ni dosegljiva, aplikacija deluje naprej, le zapomni si ne.
fn save<T: Serialize>(key: &str, value: T) {
    let _ = LocalStorage::set(key, value);
}

pub fn session() -> Option<Session> {
    LocalStorage::get(SESSION).ok()
}

pub fn set_session(session: Option<&Session>) {
    match session {
        Some(s) => save(SESSION, s),
        None => LocalStorage::delete(SESSION),
    }
}

pub fn settings() -> Settings {
    LocalStorage::get(SETTINGS).unwrap_or_default()
}

pub fn set_settings(settings: Settings) {
    save(SETTINGS, settings);
}

/// Koda ostane shranjena tudi po odjavi, da se igralec lahko vrne.
pub fn recovery_code() -> Option<String> {
    LocalStorage::get(RECOVERY).ok()
}

pub fn set_recovery_code(code: &str) {
    save(RECOVERY, code);
}

pub fn clear() {
    for key in [SESSION, SETTINGS, RECOVERY] {
        LocalStorage::delete(key);
    }
}

/// Ali je to prvi zagon po posodobitvi. Ob prvi namestitvi ni.
pub fn is_updated(version: &str) -> bool {
    let seen: Option<String> = LocalStorage::get(SEEN_VERSION).ok();
    save(SEEN_VERSION, version);
    seen.is_some_and(|s| s != version)
}
