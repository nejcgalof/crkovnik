//! Podatki, ki ostanejo na telefonu.

use chrono::NaiveDate;
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

const SESSION: &str = "session";
const SETTINGS: &str = "settings";
const SEEN_VERSION: &str = "seen_version";
const POSTPONED: &str = "postponed_update";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub token: String,
    pub nickname: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardLayout {
    #[default]
    Qwertz,
    Alphabetical,
}

impl KeyboardLayout {
    pub const ALL: [Self; 2] = [Self::Qwertz, Self::Alphabetical];

    pub fn name(self) -> &'static str {
        match self {
            Self::Qwertz => "QWERTZ",
            Self::Alphabetical => "Po abecedi",
        }
    }

    /// Zgornji vrsti imata po deset črk, da so tipke široke in poravnane.
    pub fn rows(self) -> [&'static str; 3] {
        match self {
            Self::Qwertz => ["ertzuiopšž", "asdfghjklč", "cvbnm"],
            Self::Alphabetical => ["abcčdefghi", "jklmnoprsš", "tuvzž"],
        }
    }
}

// Privzete vrednosti dopolnijo nastavitve, shranjene v starejši verziji.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub reminder: bool,
    pub reminder_hour: u32,
    pub winners: bool,
    pub invites: bool,
    pub keyboard: KeyboardLayout,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            reminder: true,
            reminder_hour: 19,
            winners: true,
            invites: true,
            keyboard: KeyboardLayout::default(),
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

pub fn clear() {
    for key in [SESSION, SETTINGS] {
        LocalStorage::delete(key);
    }
}

/// Verzija, ki jo je igralec odložil, in dan, ko jo je.
pub fn postponed_update() -> Option<(String, NaiveDate)> {
    LocalStorage::get(POSTPONED).ok()
}

pub fn postpone_update(version: &str, today: NaiveDate) {
    save(POSTPONED, (version, today));
}

/// Ali je to prvi zagon po posodobitvi. Ob prvi namestitvi ni.
pub fn is_updated(version: &str) -> bool {
    let seen: Option<String> = LocalStorage::get(SEEN_VERSION).ok();
    save(SEEN_VERSION, version);
    seen.is_some_and(|s| s != version)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crkovnik_core::word::ALPHABET;

    #[test]
    fn every_layout_has_every_letter_once() {
        let mut alphabet = ALPHABET.to_vec();
        alphabet.sort_unstable();
        for layout in KeyboardLayout::ALL {
            let mut keys: Vec<char> = layout.rows().concat().chars().collect();
            keys.sort_unstable();
            assert_eq!(keys, alphabet, "{layout:?}");
            assert_eq!(layout.rows().map(|row| row.chars().count()), [10, 10, 5]);
        }
    }

    #[test]
    fn settings_from_older_versions_stay() {
        let old = r#"{"reminder":false,"reminder_hour":21,"winners":true,"invites":false}"#;
        let settings: Settings = serde_json::from_str(old).unwrap();
        assert_eq!(settings.reminder_hour, 21);
        assert!(!settings.reminder && !settings.invites);
        assert_eq!(settings.keyboard, KeyboardLayout::Qwertz);
    }
}
