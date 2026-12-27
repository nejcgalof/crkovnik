use std::collections::HashMap;

use crkovnik_core::{
    api::{Game, GameStatus, GuessRequest},
    game::Mark,
    text,
    word::ALPHABET,
};
use leptos::{ev, prelude::*, task::spawn_local};

use crate::{Tab, answer::Answer, api, is_finished, share, use_app};

const KEYS: [&str; 3] = ["ertzuiopš", "asdfghjklčž", "cvbnm"];

pub fn mark_class(mark: Mark) -> &'static str {
    match mark {
        Mark::Correct => "correct",
        Mark::Present => "present",
        Mark::Absent => "absent",
    }
}

fn mark_label(mark: Mark) -> &'static str {
    match mark {
        Mark::Correct => "na pravem mestu",
        Mark::Present => "drugje v besedi",
        Mark::Absent => "je ni",
    }
}

/// Najboljša doslej znana oznaka vsake črke.
fn known_marks(game: &Game) -> HashMap<char, Mark> {
    let strength = |mark: &Mark| match mark {
        Mark::Correct => 2,
        Mark::Present => 1,
        Mark::Absent => 0,
    };
    let mut known = HashMap::new();
    for guess in &game.guesses {
        for (letter, mark) in guess.word.chars().zip(&guess.marks) {
            let best = known.entry(letter).or_insert(*mark);
            if strength(mark) > strength(best) {
                *best = *mark;
            }
        }
    }
    known
}

#[component]
pub fn Play() -> impl IntoView {
    let app = use_app();
    let draft = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let shake = RwSignal::new(false);
    // Vrstica, ki se je pravkar razkrila; starejše se ob vrnitvi ne obračajo.
    let revealed = RwSignal::new(None::<usize>);

    let submit = move || {
        let Some(game) = app.game.get_untracked() else {
            return;
        };
        let word = draft.get_untracked();
        if busy.get_untracked() || is_finished(&game) {
            return;
        }
        if word.chars().count() < game.length {
            app.say(format!("Beseda ima {} črk.", game.length));
            shake.set(true);
            return;
        }
        busy.set(true);
        spawn_local(async move {
            let date = game.date;
            let reply = api::post::<Game>("/today/guesses", &GuessRequest { date, word }).await;
            busy.set(false);
            match reply {
                Ok(game) => {
                    revealed.set(Some(game.guesses.len() - 1));
                    draft.set(String::new());
                    app.game.set(Some(game));
                }
                Err(e) => {
                    if matches!(e.code.as_str(), "day_changed" | "already_finished") {
                        draft.set(String::new());
                        revealed.set(None);
                        spawn_local(app.load_game());
                    }
                    shake.set(true);
                    app.fail(e);
                }
            }
        });
    };
    let type_letter = move |letter: char| {
        let Some((length, finished)) = app
            .game
            .with_untracked(|g| g.as_ref().map(|g| (g.length, is_finished(g))))
        else {
            return;
        };
        if !finished && !busy.get_untracked() {
            draft.update(|d| {
                if d.chars().count() < length {
                    d.push(letter);
                }
            });
        }
    };
    let erase = move || {
        if !busy.get_untracked() {
            draft.update(|d| {
                d.pop();
            });
        }
    };

    let overlay_open = move || {
        app.news.get_untracked()
            || app.rules.get_untracked()
            || app.stats.get_untracked()
            || app.update_shown.get_untracked()
            || app.new_code.with_untracked(Option::is_some)
    };
    let keyboard = window_event_listener(ev::keydown, move |event| {
        if event.ctrl_key() || event.meta_key() || overlay_open() {
            return;
        }
        match event.key().to_lowercase().as_str() {
            // Pritisk na gumb, ki ima fokus, bi sicer besedo oddal in še kliknil.
            "enter" => {
                event.prevent_default();
                submit();
            }
            "backspace" => erase(),
            key => {
                let mut letters = key.chars();
                if let (Some(letter), None) = (letters.next(), letters.next())
                    && ALPHABET.contains(&letter)
                {
                    type_letter(letter);
                }
            }
        }
    });
    on_cleanup(move || keyboard.remove());

    let row = move |game: &Game, index: usize| {
        let guess = game.guesses.get(index).cloned();
        let is_draft = index == game.guesses.len() && !is_finished(game);
        let tiles = (0..game.length)
            .map(|i| match &guess {
                Some(guess) => {
                    let letter = guess.word.chars().nth(i).unwrap_or(' ');
                    let mark = guess.marks[i];
                    view! {
                        <span
                            class=format!("tile {}", mark_class(mark))
                            style=format!("--i:{i}")
                            role="img"
                            aria-label=format!("{letter}, {}", mark_label(mark))
                        >
                            {letter}
                        </span>
                    }
                    .into_any()
                }
                None if is_draft => {
                    let letter = move || draft.with(|d| d.chars().nth(i));
                    view! {
                        <span class="tile" class:filled=move || letter().is_some()>
                            {letter}
                        </span>
                    }
                    .into_any()
                }
                None => view! { <span class="tile"></span> }.into_any(),
            })
            .collect_view();
        view! {
            <div
                class="row"
                class:reveal=move || revealed.get() == Some(index)
                class:shake=move || is_draft && shake.get()
                on:animationend=move |_| shake.set(false)
            >
                {tiles}
            </div>
        }
    };

    let key = move |letter: char| {
        let mark = move || {
            app.game.with(|g| {
                g.as_ref()
                    .and_then(|g| known_marks(g).get(&letter).copied())
            })
        };
        view! {
            <button
                class=move || mark().map_or("key", |m| match m {
                    Mark::Correct => "key correct",
                    Mark::Present => "key present",
                    Mark::Absent => "key absent",
                })
                on:click=move |_| type_letter(letter)
            >
                {letter}
            </button>
        }
    };

    view! {
        <Show
            when=move || app.game.with(Option::is_some)
            fallback=move || {
                view! {
                    <div class="empty">
                        <p>"Nalagam današnjo besedo …"</p>
                        <button on:click=move |_| spawn_local(app.load_game())>
                            "Poskusi znova"
                        </button>
                    </div>
                }
            }
        >
            {move || {
                app.game
                    .get()
                    .map(|game| {
                        let finished = is_finished(&game);
                        view! {
                            <section class="play" class:finished=finished>
                                <header>
                                    <h1>"Črkovnik"</h1>
                                    <p>{text::date(game.date)} " · " {game.length} " črk"</p>
                                    <button
                                        class="help"
                                        aria-label="Statistika"
                                        on:click=move |_| app.stats.set(true)
                                    >
                                        <svg viewBox="0 0 24 24" aria-hidden="true">
                                            <path d="M6 19v-6M12 19V5M18 19v-9" />
                                        </svg>
                                    </button>
                                    <button
                                        class="help"
                                        aria-label="Pravila igre"
                                        on:click=move |_| app.rules.set(true)
                                    >
                                        "?"
                                    </button>
                                </header>
                                <div class="board" style=format!("--n:{}", game.length)>
                                    {(0..usize::from(game.max_attempts))
                                        .map(|i| row(&game, i))
                                        .collect_view()}
                                </div>
                                {if finished {
                                    view! { <Outcome game=game.clone() /> }.into_any()
                                } else {
                                    view! {
                                        <div class="keyboard">
                                            <div>{KEYS[0].chars().map(key).collect_view()}</div>
                                            <div>{KEYS[1].chars().map(key).collect_view()}</div>
                                            <div>
                                                <button
                                                    class="key wide enter"
                                                    disabled=move || busy.get()
                                                    on:click=move |_| submit()
                                                >
                                                    "Potrdi"
                                                </button>
                                                {KEYS[2].chars().map(key).collect_view()}
                                                <button
                                                    class="key wide"
                                                    aria-label="Izbriši črko"
                                                    on:click=move |_| erase()
                                                >
                                                    "⌫"
                                                </button>
                                            </div>
                                        </div>
                                    }
                                        .into_any()
                                }}
                            </section>
                        }
                    })
            }}
        </Show>
    }
}

#[component]
fn Outcome(game: Game) -> impl IntoView {
    let app = use_app();
    let points = u32::from(game.points.unwrap_or_default());
    let message = share::message(&game);
    let title = match (game.status, points) {
        (GameStatus::Solved, 6) => "V prvo!",
        (GameStatus::Solved, 5) => "Odlično!",
        (GameStatus::Solved, 3 | 4) => "Lepo uganjeno!",
        (GameStatus::Solved, _) => "Uf, ravno še!",
        _ => "Danes ni šlo.",
    };
    view! {
        <div class="outcome">
            <h2>{title}</h2>
            <p class="big">{text::points(points)}</p>
            {game
                .answer
                .map(|word| view! { <Answer word /> })}
            <div class="actions">
                <button class="primary" on:click=move |_| share::share(app, &message)>
                    "Deli rezultat"
                </button>
                <button on:click=move |_| app.tab.set(Tab::Groups)>"Lestvica"</button>
            </div>
            <p class="hint">"Nova beseda pride opolnoči."</p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crkovnik_core::api::Guess;

    #[test]
    fn keyboard_has_every_letter_once() {
        let mut keys: Vec<char> = KEYS.concat().chars().collect();
        let mut alphabet = ALPHABET.to_vec();
        keys.sort_unstable();
        alphabet.sort_unstable();
        assert_eq!(keys, alphabet);
    }

    #[test]
    fn keyboard_keeps_the_best_mark() {
        let guess = |word: &str, marks| Guess {
            word: word.to_owned(),
            marks,
        };
        let game = Game {
            date: "2026-12-28".parse().unwrap(),
            length: 2,
            max_attempts: 6,
            status: GameStatus::Playing,
            guesses: vec![
                guess("aa", vec![Mark::Correct, Mark::Absent]),
                guess("ba", vec![Mark::Present, Mark::Present]),
            ],
            points: None,
            answer: None,
        };
        let known = known_marks(&game);
        assert_eq!(known[&'a'], Mark::Correct);
        assert_eq!(known[&'b'], Mark::Present);
    }
}
