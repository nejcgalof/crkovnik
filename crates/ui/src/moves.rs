//! Okno s potezami enega igralca in odzivi skupine nanje.

use crkovnik_core::{
    api::{DayEntry, Guess, ReactRequest, Reaction, ReactionKind},
    text,
};
use leptos::{prelude::*, task::spawn_local};

use crate::{api, play::marked_tile, use_app};

/// Emoji, ki ga bralnik zaslona prebere z besedo.
fn icon(kind: ReactionKind) -> impl IntoView {
    view! {
        <span role="img" aria-label=kind.name()>
            {kind.emoji()}
        </span>
    }
}

/// Odzivi v vrstici lestvice: 👏 2 😂 1.
#[component]
pub fn ReactionCounts(reactions: Vec<Reaction>) -> impl IntoView {
    ReactionKind::ALL
        .into_iter()
        .filter_map(|kind| {
            let count = reactions.iter().filter(|r| r.kind == kind).count();
            (count > 0).then(|| view! { <i class="reaction">{icon(kind)} " " {count}</i> })
        })
        .collect_view()
}

/// `path` je pot dneva igralca, `entry` pa se po odzivu osveži.
#[component]
pub fn MovesSheet(
    path: String,
    entry: Signal<Option<DayEntry>>,
    on_react: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let app = use_app();
    let guesses = RwSignal::new(None::<Vec<Guess>>);
    let busy = RwSignal::new(false);
    let path = StoredValue::new(path);
    spawn_local(async move {
        match api::get::<Vec<Guess>>(&path.get_value()).await {
            Ok(data) => {
                guesses.try_set(Some(data));
            }
            Err(e) => {
                on_close.run(());
                app.fail(e);
            }
        }
    });

    let my_name = move || app.session.with(|s| s.as_ref().map(|s| s.nickname.clone()));
    let is_mine =
        move || entry.with(|e| e.as_ref().map(|e| e.player.nickname.clone())) == my_name();
    // Vzdevki so enolični, zato lastni odziv najdemo kar po njem.
    let given = move || {
        let me = my_name()?;
        entry.with(|e| {
            let reactions = &e.as_ref()?.reactions;
            Some(reactions.iter().find(|r| r.player.nickname == me)?.kind)
        })
    };
    let react = move |kind: ReactionKind| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        // Ponoven dotik istega odziva ga odstrani.
        let kind = (given() != Some(kind)).then_some(kind);
        spawn_local(async move {
            let path = format!("{}/reaction", path.get_value());
            match api::put(&path, &ReactRequest { kind }).await {
                Ok(()) => on_react.run(()),
                Err(e) => app.fail(e),
            }
            busy.try_set(false);
        });
    };
    let who = move |kind: ReactionKind| {
        entry.with(|e| {
            let names: Vec<String> = e
                .iter()
                .flat_map(|e| &e.reactions)
                .filter(|r| r.kind == kind)
                .map(|r| r.player.nickname.clone())
                .collect();
            (!names.is_empty()).then(|| view! { <p>{icon(kind)} " " {text::list(&names)}</p> })
        })
    };

    view! {
        <div class="overlay">
            <section class="sheet" role="dialog" aria-labelledby="moves-title">
                <h2 id="moves-title">
                    {move || entry.with(|e| e.as_ref().map(|e| e.player.nickname.clone()))}
                </h2>
                <div class="scroll moves">
                    {move || match guesses.get() {
                        None => view! { <p class="hint">"Nalagam …"</p> }.into_any(),
                        Some(guesses) => {
                            guesses
                                .into_iter()
                                .map(|guess| {
                                    let tiles = guess
                                        .word
                                        .chars()
                                        .zip(guess.marks)
                                        .enumerate()
                                        .map(|(i, (letter, mark))| marked_tile(letter, mark, i))
                                        .collect_view();
                                    let length = guess.word.chars().count();
                                    view! {
                                        <div class="row" style=format!("--n:{length}")>
                                            {tiles}
                                        </div>
                                    }
                                })
                                .collect_view()
                                .into_any()
                        }
                    }}
                </div>
                <div class="who">
                    {move || ReactionKind::ALL.into_iter().map(who).collect_view()}
                </div>
                <Show when=move || {
                    !is_mine() && entry.with(|e| e.as_ref().is_some_and(|e| e.points.is_some()))
                }>
                    <div class="reactions" role="group" aria-label="Odziv">
                        {ReactionKind::ALL
                            .into_iter()
                            .map(|kind| {
                                view! {
                                    <button
                                        aria-label=kind.name()
                                        aria-pressed=move || (given() == Some(kind)).to_string()
                                        on:click=move |_| react(kind)
                                    >
                                        {kind.emoji()}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </Show>
                <button class="primary" on:click=move |_| on_close.run(())>
                    "Zapri"
                </button>
            </section>
        </div>
    }
}
