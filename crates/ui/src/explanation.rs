use leptos::{prelude::*, task::spawn_local};

use crate::{native, use_app};

/// Rešitev s kratkim pomenom in povezavo do uradnih slovarjev.
#[component]
pub fn Explanation(word: String, explanation: Option<String>) -> impl IntoView {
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
        <div class="explanation">
            <p>
                <strong>{word}</strong>
                {explanation.map(|text| format!(" – {text}"))}
            </p>
            <button class="link" on:click=open>
                "Več na portalu Fran"
            </button>
        </div>
    }
}
