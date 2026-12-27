use crkovnik_core::changelog::{Release, releases};
use leptos::prelude::*;

use crate::{VERSION, use_app};

const CHANGELOG: &str = include_str!("../../../CHANGELOG.md");

#[component]
pub fn ReleaseNotes(releases: Vec<Release>) -> impl IntoView {
    view! {
        <div class="scroll">
            {releases
                .into_iter()
                .map(|release| {
                    view! {
                        <h3>{release.title}</h3>
                        <ul>
                            {release
                                .changes
                                .into_iter()
                                .map(|change| view! { <li>{change}</li> })
                                .collect_view()}
                        </ul>
                    }
                })
                .collect_view()}
        </div>
    }
}

#[component]
pub fn News() -> impl IntoView {
    let app = use_app();
    view! {
        <div class="overlay">
            <section class="sheet" role="dialog" aria-labelledby="news-title">
                <h2 id="news-title">"Kaj je novega"</h2>
                <ReleaseNotes releases=releases(CHANGELOG) />
                <p class="hint">"Nameščena verzija " {VERSION}</p>
                <button class="primary" on:click=move |_| app.news.set(false)>
                    "V redu"
                </button>
            </section>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_version_has_release_notes() {
        let first = &releases(CHANGELOG)[0];
        assert_eq!(first.title, VERSION);
        assert!(!first.changes.is_empty());
    }
}
