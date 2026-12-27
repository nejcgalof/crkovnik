use leptos::{prelude::*, task::spawn_local};

use crate::{native, use_app};

/// Rešitev s povezavo do njenega pomena v slovarjih.
#[component]
pub fn Answer(word: String) -> impl IntoView {
    let app = use_app();
    let query = word.clone();
    let open = move |_| {
        let query = query.clone();
        spawn_local(async move {
            if native::open_dictionary(&query).await.is_err() {
                app.say("Slovarja ni mogoče odpreti.");
            }
        });
    };
    view! {
        <div class="answer">
            <strong>{word}</strong>
            <button class="link" on:click=open>
                "Pomen na portalu Fran"
            </button>
        </div>
    }
}
