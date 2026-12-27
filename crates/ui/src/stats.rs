use crkovnik_core::api::{GameStatus, Stats};
use leptos::{prelude::*, task::spawn_local};

use crate::{api, use_app};

#[component]
pub fn StatsSheet() -> impl IntoView {
    let app = use_app();
    let stats = RwSignal::new(None::<Stats>);
    spawn_local(async move {
        match api::get::<Stats>("/me/stats").await {
            Ok(data) => {
                stats.try_set(Some(data));
            }
            Err(e) => {
                app.stats.set(false);
                app.fail(e);
            }
        }
    });
    view! {
        <div class="overlay">
            <section class="sheet" role="dialog" aria-labelledby="stats-title">
                <h2 id="stats-title">"Statistika"</h2>
                <div class="scroll">
                    {move || match stats.get() {
                        Some(stats) => view! { <Numbers stats /> }.into_any(),
                        None => view! { <p class="hint">"Nalagam …"</p> }.into_any(),
                    }}
                </div>
                <button class="primary" on:click=move |_| app.stats.set(false)>
                    "Zapri"
                </button>
            </section>
        </div>
    }
}

/// Zaokrožen delež; brez iger je 0.
fn percent(part: u32, whole: u32) -> u32 {
    (part * 100 + whole / 2)
        .checked_div(whole)
        .unwrap_or_default()
}

#[component]
fn Numbers(stats: Stats) -> impl IntoView {
    let app = use_app();
    // Vrstica, v katero sodi današnja igra.
    let today = app.game.with_untracked(|g| {
        g.as_ref()
            .filter(|g| g.status == GameStatus::Solved)
            .map(|g| g.guesses.len())
    });
    let most = stats.by_attempt.iter().copied().max().unwrap_or_default();
    let numbers = [
        (stats.played.to_string(), "odigranih"),
        (
            format!("{} %", percent(stats.solved, stats.played)),
            "uganjenih",
        ),
        (stats.streak.to_string(), "trenutni niz"),
        (stats.best_streak.to_string(), "najdaljši niz"),
    ];
    view! {
        <div class="numbers">
            {numbers
                .into_iter()
                .map(|(number, label)| {
                    view! {
                        <p>
                            <strong>{number}</strong>
                            {label}
                        </p>
                    }
                })
                .collect_view()}
        </div>
        <h3>"V katerem poskusu"</h3>
        <ol class="bars">
            {stats
                .by_attempt
                .into_iter()
                .enumerate()
                .map(|(i, count)| {
                    view! {
                        <li>
                            <span>{i + 1}</span>
                            <span
                                class="bar"
                                class:today=today == Some(i + 1)
                                style=format!("--part:{}%", percent(count, most))
                            >
                                {count}
                            </span>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
        <p class="hint">"Niz šteje zaporedne dni z uganjeno besedo."</p>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentages_are_rounded() {
        assert_eq!(percent(2, 3), 67);
        assert_eq!(percent(1, 3), 33);
        assert_eq!(percent(0, 0), 0);
    }
}
