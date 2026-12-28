//! Geslo zapusti telefon samo kot ključ, izračunan z Argon2id. Brezplačni
//! strežnik za tako drag izračun nima časa, tako pa gesla niti ne vidi.

use argon2::{Algorithm, Argon2, Params, Version};
use crkovnik_core::api::PasswordKey;
use leptos::prelude::*;

pub const MIN_LENGTH: usize = 8;

/// Priporočilo OWASP: 19 MiB pomnilnika in dva prehoda. Sprememba bi
/// razveljavila vsa gesla.
const PARAMS: (u32, u32, u32) = (19 * 1024, 2, 1);

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Ključ za prijavo; sol pove strežnik.
pub fn key(password: &str, salt: &str) -> Result<String, argon2::Error> {
    let (memory, passes, lanes) = PARAMS;
    let mut key = [0; 32];
    Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(memory, passes, lanes, Some(key.len()))?,
    )
    .hash_password_into(password.as_bytes(), salt.as_bytes(), &mut key)?;
    Ok(hex(&key))
}

/// Novo geslo dobi novo sol. Napaka je besedilo za igralca.
pub fn create(password: &str) -> Result<PasswordKey, String> {
    if password.chars().count() < MIN_LENGTH {
        return Err(format!("Geslo naj ima vsaj {MIN_LENGTH} znakov."));
    }
    let failed = |_| "Gesla na tem telefonu ni mogoče pripraviti.".to_owned();
    let mut salt = [0; 16];
    window()
        .crypto()
        .and_then(|c| c.get_random_values_with_u8_array(&mut salt))
        .map_err(failed)?;
    let salt = hex(&salt);
    let key = key(password, &salt).map_err(|e| failed(e.to_string().into()))?;
    Ok(PasswordKey { salt, key })
}

/// Polje za geslo z gumbom, ki ga pokaže, zato ga ni treba vpisati dvakrat.
#[component]
pub fn PasswordInput(
    value: RwSignal<String>,
    /// `new-password` ali `current-password`, za shranjevalnik gesel.
    #[prop(into)]
    autocomplete: Signal<&'static str>,
    #[prop(into)] placeholder: Signal<Option<String>>,
) -> impl IntoView {
    let shown = RwSignal::new(false);
    view! {
        <span class="password">
            <input
                type=move || if shown.get() { "text" } else { "password" }
                bind:value=value
                maxlength="128"
                autocapitalize="none"
                spellcheck="false"
                autocomplete=move || autocomplete.get()
                placeholder=move || placeholder.get()
            />
            <button type="button" on:click=move |_| shown.update(|s| *s = !*s)>
                {move || if shown.get() { "Skrij" } else { "Pokaži" }}
            </button>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Isti ključ uporablja `app/test/seed.js`. Če se spremeni, se z obstoječimi
    /// gesli ni več mogoče prijaviti.
    #[test]
    fn key_never_changes() {
        assert_eq!(
            key("geslo-123", "00112233445566778899aabbccddeeff").unwrap(),
            "4e8d25aea63f1eb87656510c595b6d9a1b6def466e36c0caf215c11ec8803ec0"
        );
    }
}
