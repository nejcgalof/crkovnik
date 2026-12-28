use crkovnik_core::api::{Credentials, NicknameRequest, RecoverRequest};
use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};

use crate::{api, store, use_app};

#[component]
pub fn Welcome() -> impl IntoView {
    let app = use_app();
    let returning = RwSignal::new(false);
    let nickname = RwSignal::new(String::new());
    let code = RwSignal::new(store::recovery_code().unwrap_or_default());
    let busy = RwSignal::new(false);

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        spawn_local(async move {
            let reply: api::ApiResult<Credentials> = if returning.get_untracked() {
                let recovery_code = code.get_untracked();
                api::post("/players/recover", &RecoverRequest { recovery_code }).await
            } else {
                let nickname = nickname.get_untracked();
                api::post("/players", &NicknameRequest { nickname }).await
            };
            busy.set(false);
            match reply {
                Ok(credentials) => {
                    if !returning.get_untracked() {
                        app.new_code.set(Some(credentials.recovery_code.clone()));
                    }
                    app.sign_in(&credentials);
                }
                Err(e) => app.fail(e),
            }
        });
    };

    view! {
        <main class="welcome">
            <h1 class="logo" aria-label="Črkovnik">
                {"ČRKOVNIK"
                    .chars()
                    .map(|c| view! { <span aria-hidden="true">{c}</span> })
                    .collect_view()}
            </h1>
            <p class="lead">"Ena slovenska beseda na dan, za vso družbo ista."</p>
            <form on:submit=submit>
                <Show
                    when=move || returning.get()
                    fallback=move || {
                        view! {
                            <label>
                                "Vzdevek"
                                <input
                                    bind:value=nickname
                                    maxlength="20"
                                    autocomplete="off"
                                    placeholder="Po njem te najdejo prijatelji"
                                />
                            </label>
                        }
                    }
                >
                    <label>
                        "Koda za obnovitev"
                        <input
                            bind:value=code
                            autocomplete="off"
                            autocapitalize="characters"
                            placeholder="XXXX-XXXX-XXXX-XXXX"
                        />
                    </label>
                    <p class="hint">"Na prejšnjem telefonu te bo odjavilo."</p>
                </Show>
                <button class="primary" disabled=move || busy.get()>
                    {move || if returning.get() { "Obnovi račun" } else { "Začni igrati" }}
                </button>
            </form>
            <button class="link" on:click=move |_| returning.update(|r| *r = !*r)>
                {move || {
                    if returning.get() { "Nov igralec" } else { "Račun že imam" }
                }}
            </button>
        </main>
    }
}

pub fn copy(app: crate::App, text: String, done: &'static str) {
    spawn_local(async move {
        let copied = wasm_bindgen_futures::JsFuture::from(
            window().navigator().clipboard().write_text(&text),
        )
        .await;
        app.say(if copied.is_ok() {
            done
        } else {
            "Kopiranje ni uspelo. Kodo prepiši."
        });
    });
}

/// Po prijavi igralec dobi kodo, brez katere računa ne more prenesti.
#[component]
pub fn RecoveryCode() -> impl IntoView {
    let app = use_app();
    view! {
        <Show when=move || app.new_code.with(Option::is_some)>
            <div class="overlay">
                <section class="sheet" role="dialog" aria-labelledby="code-title">
                    <h2 id="code-title">"Shrani si kodo"</h2>
                    <p>
                        "S to kodo preneseš račun in rezultate na nov telefon. Najdeš jo tudi v nastavitvah."
                    </p>
                    <p class="code">{move || app.new_code.get()}</p>
                    <button on:click=move |_| copy(
                        app,
                        app.new_code.get_untracked().unwrap_or_default(),
                        "Koda je kopirana.",
                    )>"Kopiraj"</button>
                    <button
                        class="primary"
                        on:click=move |_| {
                            app.new_code.set(None);
                            // Nov igralec najprej spozna pravila.
                            app.rules.set(true);
                        }
                    >
                        "Koda je shranjena"
                    </button>
                </section>
            </div>
        </Show>
    }
}
