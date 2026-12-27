//! Zasloni igre Črkovnik. Tečejo v spletnem pogledu aplikacije Tauri, za
//! razvoj pa tudi v navadnem brskalniku.

mod answer;
mod api;
mod groups;
mod native;
mod news;
mod notifications;
mod play;
mod rules;
mod settings;
mod share;
mod stats;
mod store;
mod update;
mod welcome;

use chrono::{DateTime, NaiveDate, Utc};
use crkovnik_core::{
    api::{Credentials, ErrorBody, Game, GameStatus},
    calendar,
};
use leptos::{ev, prelude::*, task::spawn_local};
use wasm_bindgen::JsCast;

use store::{Session, Settings};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn now() -> DateTime<Utc> {
    DateTime::from_timestamp_millis(js_sys::Date::now() as i64).unwrap_or_default()
}

pub fn today() -> NaiveDate {
    calendar::game_date(now())
}

pub fn is_finished(game: &Game) -> bool {
    matches!(game.status, GameStatus::Solved | GameStatus::Failed)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Play,
    Groups,
    Settings,
}

/// Stanje, ki si ga delijo vsi zasloni.
#[derive(Clone, Copy)]
pub struct App {
    pub session: RwSignal<Option<Session>>,
    pub settings: RwSignal<Settings>,
    pub game: RwSignal<Option<Game>>,
    pub tab: RwSignal<Tab>,
    pub news: RwSignal<bool>,
    pub rules: RwSignal<bool>,
    pub stats: RwSignal<bool>,
    pub update: RwSignal<Option<update::Update>>,
    pub update_shown: RwSignal<bool>,
    /// Koda, ki jo je treba pokazati takoj po prijavi.
    pub new_code: RwSignal<Option<String>>,
    toast: RwSignal<Option<(u32, String)>>,
}

impl App {
    fn new() -> Self {
        let session = store::session();
        let updated = store::is_updated(VERSION);
        Self {
            news: RwSignal::new(updated && session.is_some()),
            session: RwSignal::new(session),
            settings: RwSignal::new(store::settings()),
            update: RwSignal::new(None),
            update_shown: RwSignal::new(false),
            rules: RwSignal::new(false),
            stats: RwSignal::new(false),
            game: RwSignal::new(None),
            tab: RwSignal::new(Tab::Play),
            new_code: RwSignal::new(None),
            toast: RwSignal::new(None),
        }
    }

    pub fn say(self, message: impl Into<String>) {
        let id = self.toast.get_untracked().map_or(0, |(id, _)| id + 1);
        self.toast.set(Some((id, message.into())));
        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(3500).await;
            if self.toast.get_untracked().is_some_and(|(i, _)| i == id) {
                self.toast.set(None);
            }
        });
    }

    /// Pokaže napako; če prijava ne velja več, igralca vrne na začetek.
    pub fn fail(self, error: ErrorBody) {
        if error.code == "unauthorized" {
            store::set_session(None);
            self.session.set(None);
            self.game.set(None);
        }
        self.say(error.message);
    }

    pub fn sign_in(self, credentials: &Credentials) {
        let session = Session {
            token: credentials.token.clone(),
            nickname: credentials.player.nickname.clone(),
        };
        store::set_session(Some(&session));
        store::set_recovery_code(&credentials.recovery_code);
        self.game.set(None);
        self.tab.set(Tab::Play);
        self.session.set(Some(session));
    }

    pub async fn load_game(self) {
        match api::get::<Game>("/today").await {
            Ok(game) => {
                if self.game.get_untracked().as_ref() != Some(&game) {
                    self.game.set(Some(game));
                }
            }
            Err(e) => self.fail(e),
        }
    }
}

pub fn use_app() -> App {
    expect_context()
}

#[component]
fn Root() -> impl IntoView {
    let app = App::new();
    provide_context(app);

    let signed_in = Memo::new(move |_| app.session.with(Option::is_some));
    Effect::new(move |_| {
        if signed_in.get() {
            spawn_local(app.load_game());
            spawn_local(update::check(app));
        }
    });
    // Ob vrnitvi v aplikacijo je lahko že nov dan ali pa je igralec igral drugje.
    let handle = window_event_listener(ev::visibilitychange, move |_| {
        let visible = document().visibility_state() == web_sys::VisibilityState::Visible;
        if visible && signed_in.get_untracked() {
            spawn_local(app.load_game());
            spawn_local(update::check(app));
        }
    });
    on_cleanup(move || handle.remove());

    // Obvestila sledijo prijavi, nastavitvam in odigrani igri.
    let finished = Memo::new(move |_| {
        app.game
            .with(|g| g.as_ref().map(|g| is_finished(g).then_some(g.date)))
    });
    Effect::new(move |_| {
        let settings = app.settings.get();
        signed_in.track();
        let token = app
            .session
            .with_untracked(|s| Some(s.as_ref()?.token.clone()));
        if let (Some(token), Some(finished)) = (token, finished.get()) {
            spawn_local(async move {
                notifications::schedule(now(), finished, settings, &token).await;
            });
        }
    });

    let tab_button = move |tab: Tab, icon: &'static str, label: &'static str| {
        view! {
            <button
                aria-current=move || (app.tab.get() == tab).then_some("page")
                on:click=move |_| app.tab.set(tab)
            >
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d=icon /></svg>
                {label}
            </button>
        }
    };

    view! {
        <Show when=move || signed_in.get() fallback=welcome::Welcome>
            <main>
                {move || match app.tab.get() {
                    Tab::Play => view! { <play::Play /> }.into_any(),
                    Tab::Groups => view! { <groups::Groups /> }.into_any(),
                    Tab::Settings => view! { <settings::SettingsPage /> }.into_any(),
                }}
            </main>
            <nav>
                {tab_button(Tab::Play, "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z", "Igra")}
                {tab_button(Tab::Groups, "M4 20v-7h5v7M9.500 20V5h5v15M15 20v-10h5v10", "Skupine")}
                {tab_button(
                    Tab::Settings,
                    "M4 7h9M17 7h3M4 17h3M11 17h9M15 4.500v5M9 14.500v5",
                    "Nastavitve",
                )}
            </nav>
            <Show when=move || app.news.get()>
                <news::News />
            </Show>
            <Show when=move || app.rules.get()>
                <rules::Rules />
            </Show>
            <Show when=move || app.stats.get()>
                <stats::StatsSheet />
            </Show>
            <update::UpdateSheet />
            <welcome::RecoveryCode />
        </Show>
        <div class="toast" role="status" class:shown=move || app.toast.with(Option::is_some)>
            {move || app.toast.get().map(|(_, message)| message)}
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    // Zadrži običajno povečevanje z dvojnim dotikom v spletnem pogledu.
    if let Some(root) = document().document_element() {
        root.unchecked_into::<web_sys::HtmlElement>()
            .set_class_name("app");
    }
    mount_to_body(Root);
}
