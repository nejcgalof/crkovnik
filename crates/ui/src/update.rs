//! Nova verzija, dokler aplikacije ni v trgovini. Trgovina posodablja sama in
//! česa takega ne dovoli, zato se to pred objavo tam izklopi.

use crkovnik_core::{
    api::Latest,
    changelog::{Version, parse_version, releases},
};
use gloo_net::http::{Request, Response};
use leptos::{prelude::*, task::spawn_local};

use crate::{App, VERSION, api, news::ReleaseNotes, notifications, store, today, use_app};

#[derive(Clone, PartialEq)]
pub struct Update {
    pub version: String,
    changelog: String,
}

async fn fetch(file: &str) -> Result<Response, gloo_net::Error> {
    let response = Request::get(&format!("{}/{file}", api::BASE.trim_end_matches('/')))
        .cache(web_sys::RequestCache::NoStore)
        .send()
        .await?;
    if response.ok() {
        Ok(response)
    } else {
        Err(gloo_net::Error::GlooError(format!(
            "{file}: {}",
            response.status()
        )))
    }
}

fn is_newer(version: &str, than: Version) -> bool {
    parse_version(version).is_some_and(|v| v > than)
}

/// Tiho preveri, ali je izšla nova verzija; napaka igre ne sme motiti.
pub async fn check(app: App) {
    let found = async {
        let latest: Latest = fetch("latest.json").await.ok()?.json().await.ok()?;
        is_newer(&latest.version, parse_version(VERSION)?).then_some(())?;
        Some(Update {
            version: latest.version,
            changelog: fetch("CHANGELOG.md").await.ok()?.text().await.ok()?,
        })
    }
    .await;
    let Some(update) = found else { return };
    if app.update.get_untracked().as_ref() == Some(&update) {
        return;
    }
    // Kdor je verzijo danes odložil, jo do jutri najde v nastavitvah.
    let postponed = store::postponed_update() == Some((update.version.clone(), today()));
    app.update.set(Some(update));
    app.update_shown.set(!postponed);
}

#[component]
pub fn UpdateSheet() -> impl IntoView {
    let app = use_app();
    let download = move |_| {
        spawn_local(async move {
            if notifications::open_download().await.is_err() {
                app.say(format!("Prenosa ni mogoče odpreti. Obišči {}", api::BASE));
            }
        });
    };
    let postpone = move |_| {
        if let Some(update) = app.update.get_untracked() {
            store::postpone_update(&update.version, today());
        }
        app.update_shown.set(false);
    };
    move || {
        let update = app.update.get().filter(|_| app.update_shown.get())?;
        let current = parse_version(VERSION)?;
        let mut notes = releases(&update.changelog);
        notes.retain(|r| is_newer(&r.title, current));
        Some(view! {
            <div class="overlay">
                <section class="sheet" role="dialog" aria-labelledby="update-title">
                    <h2 id="update-title">"Na voljo je nova verzija " {update.version}</h2>
                    <ReleaseNotes releases=notes />
                    <p class="hint">
                        "Ko se datoteka prenese, jo odpri in potrdi posodobitev. Račun in rezultati ostanejo."
                    </p>
                    <button class="primary" on:click=download>
                        "Prenesi"
                    </button>
                    <button on:click=postpone>"Pozneje"</button>
                </section>
            </div>
        })
    }
}
