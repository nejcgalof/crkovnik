use leptos::prelude::*;

use crate::{VERSION, use_app};

const CHANGELOG: &str = include_str!("../../../CHANGELOG.md");

struct Release {
    title: String,
    changes: Vec<String>,
}

/// Prebere poglavja `## …` in njihove alineje. Vrstica z zamikom nadaljuje
/// prejšnjo alinejo.
fn releases(changelog: &str) -> Vec<Release> {
    let mut releases: Vec<Release> = Vec::new();
    for line in changelog.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            releases.push(Release {
                title: title.to_owned(),
                changes: Vec::new(),
            });
        } else if let Some(release) = releases.last_mut() {
            if let Some(change) = line.strip_prefix("- ") {
                release.changes.push(change.to_owned());
            } else if let (true, Some(change)) =
                (line.starts_with("  "), release.changes.last_mut())
            {
                change.push(' ');
                change.push_str(line.trim());
            }
        }
    }
    releases
}

#[component]
pub fn News() -> impl IntoView {
    let app = use_app();
    view! {
        <div class="overlay">
            <section class="sheet" role="dialog" aria-labelledby="news-title">
                <h2 id="news-title">"Kaj je novega"</h2>
                <div class="scroll">
                    {releases(CHANGELOG)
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
    fn reads_wrapped_items() {
        let all = releases(
            "# Naslov\n\nUvod.\n\n## 0.2.0\n\n- prva\n  dolga\n- druga\n\n## 0.1.0\n- stara\n",
        );
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].title, "0.2.0");
        assert_eq!(all[0].changes, ["prva dolga", "druga"]);
    }

    #[test]
    fn current_version_has_release_notes() {
        let first = &releases(CHANGELOG)[0];
        assert!(first.title.starts_with(VERSION), "{}", first.title);
        assert!(!first.changes.is_empty());
    }
}
