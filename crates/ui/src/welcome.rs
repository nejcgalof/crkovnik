use crkovnik_core::api::{Credentials, LoginRequest, NicknameRequest, RegisterRequest, Salt};
use gloo_timers::future::TimeoutFuture;
use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};

use crate::{
    api,
    password::{self, PasswordInput},
    use_app,
};

/// Napačen vnos, ki ga opazi že aplikacija.
fn rejected(message: impl Into<String>) -> crkovnik_core::api::ErrorBody {
    crkovnik_core::api::ErrorBody {
        code: "invalid_input".to_owned(),
        message: message.into(),
    }
}

async fn register(nickname: String, password: &str) -> api::ApiResult<Credentials> {
    let password = password::create(password).map_err(rejected)?;
    api::post("/players", &RegisterRequest { nickname, password }).await
}

async fn log_in(nickname: String, password: &str) -> api::ApiResult<Credentials> {
    let request = NicknameRequest { nickname };
    let Salt { salt } = api::post("/login/salt", &request).await?;
    let key = password::key(password, &salt).map_err(|e| rejected(e.to_string()))?;
    let nickname = request.nickname;
    api::post("/login", &LoginRequest { nickname, key }).await
}

#[component]
pub fn Welcome() -> impl IntoView {
    let app = use_app();
    let returning = RwSignal::new(false);
    let nickname = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let busy = RwSignal::new(false);

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        spawn_local(async move {
            // Izračun ključa zaslon za hip ustavi, zato naj se prej osveži.
            TimeoutFuture::new(30).await;
            let is_new = !returning.get_untracked();
            let name = nickname.get_untracked();
            let password = password.get_untracked();
            let reply = if is_new {
                register(name, &password).await
            } else {
                log_in(name, &password).await
            };
            busy.set(false);
            match reply {
                Ok(credentials) => {
                    if is_new {
                        // Nov igralec najprej spozna pravila, novosti ga ne zanimajo.
                        app.news.set(false);
                        app.rules.set(true);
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
                <label>
                    "Vzdevek"
                    <input
                        bind:value=nickname
                        maxlength="20"
                        autocomplete="username"
                        autocapitalize="words"
                        spellcheck="false"
                        placeholder=move || {
                            (!returning.get()).then_some("Po njem te najdejo prijatelji")
                        }
                    />
                </label>
                <label>
                    "Geslo"
                    <PasswordInput
                        value=password
                        autocomplete=Signal::derive(move || {
                            if returning.get() { "current-password" } else { "new-password" }
                        })
                        placeholder=Signal::derive(move || {
                            (!returning.get())
                                .then(|| format!("Vsaj {} znakov", password::MIN_LENGTH))
                        })
                    />
                </label>
                <p class="hint">
                    {move || {
                        if returning.get() {
                            "Na prejšnjem telefonu te bo odjavilo."
                        } else {
                            "Geslo potrebuješ, ko zamenjaš telefon. Zapomni si ga."
                        }
                    }}
                </p>
                <button class="primary" disabled=move || busy.get()>
                    {move || if returning.get() { "Prijavi se" } else { "Začni igrati" }}
                </button>
            </form>
            <button class="link" on:click=move |_| returning.update(|r| *r = !*r)>
                {move || if returning.get() { "Nov igralec" } else { "Račun že imam" }}
            </button>
        </main>
    }
}
