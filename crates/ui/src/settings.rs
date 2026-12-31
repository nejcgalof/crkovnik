use crkovnik_core::api::{NicknameRequest, Player};
use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};

use crate::{
    VERSION, api,
    password::{self, PasswordInput},
    share::share_app,
    store::{self, KeyboardLayout},
    use_app,
};

#[component]
pub fn SettingsPage() -> impl IntoView {
    let app = use_app();
    let nickname = RwSignal::new(
        app.session
            .get_untracked()
            .map(|s| s.nickname)
            .unwrap_or_default(),
    );
    let new_password = RwSignal::new(String::new());

    let rename = move |event: SubmitEvent| {
        event.prevent_default();
        let request = NicknameRequest {
            nickname: nickname.get_untracked(),
        };
        spawn_local(async move {
            match api::patch::<Player>("/me", &request).await {
                Ok(player) => {
                    nickname.set(player.nickname.clone());
                    app.renamed(player);
                }
                Err(e) => app.fail(e),
            }
        });
    };
    let change_password = move |event: SubmitEvent| {
        event.prevent_default();
        let request = match password::create(&new_password.get_untracked()) {
            Ok(request) => request,
            Err(message) => return app.say(message),
        };
        spawn_local(async move {
            match api::put("/me/password", &request).await {
                Ok(()) => {
                    new_password.try_set(String::new());
                    app.say("Geslo je spremenjeno.");
                }
                Err(e) => app.fail(e),
            }
        });
    };
    let change = move |update: fn(&mut store::Settings, u32), value: u32| {
        app.settings.update(|s| update(s, value));
        store::set_settings(app.settings.get_untracked());
    };
    let choose = move |layout: KeyboardLayout| {
        app.settings.update(|s| s.keyboard = layout);
        store::set_settings(app.settings.get_untracked());
    };
    let remove = move |_| {
        let sure = window()
            .confirm_with_message(
                "Izbrišem račun z vsemi rezultati in članstvi? Tega ni mogoče razveljaviti.",
            )
            .unwrap_or(false);
        if sure {
            spawn_local(async move {
                match api::delete("/me").await {
                    Ok(()) => {
                        crate::notifications::cancel_all().await;
                        store::clear();
                        app.settings.set(store::Settings::default());
                        app.game.set(None);
                        app.inbox.set(None);
                        app.session.set(None);
                        app.say("Račun je izbrisan.");
                    }
                    Err(e) => app.fail(e),
                }
            });
        }
    };

    view! {
        <section class="page">
            <header>
                <h1>"Nastavitve"</h1>
            </header>
            <h2>"Profil"</h2>
            <form class="card" on:submit=rename>
                <label>
                    "Vzdevek" <input bind:value=nickname maxlength="20" autocomplete="off" />
                </label>
                <button>"Shrani vzdevek"</button>
            </form>
            <button class="card line" on:click=move |_| app.stats.set(true)>
                "Statistika"
            </button>

            <h2>"Tipkovnica"</h2>
            <div class="card">
                <div class="segments two" role="group" aria-label="Razporeditev tipk">
                    {KeyboardLayout::ALL
                        .into_iter()
                        .map(|layout| {
                            view! {
                                <button
                                    aria-pressed=move || {
                                        (app.settings.get().keyboard == layout).to_string()
                                    }
                                    on:click=move |_| choose(layout)
                                >
                                    {layout.name()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="layout" aria-hidden="true">
                    {move || {
                        app.settings
                            .get()
                            .keyboard
                            .rows()
                            .map(|row| {
                                let keys = row
                                    .chars()
                                    .map(|c| view! { <span>{c}</span> })
                                    .collect_view();
                                view! { <p>{keys}</p> }
                            })
                            .collect_view()
                    }}
                </div>
            </div>

            <h2>"Obvestila"</h2>
            <div class="card">
                <label class="line">
                    <span>
                        "Opomnik za igro"
                        <small>"Samo, če današnja beseda še čaka"</small>
                    </span>
                    <input
                        type="checkbox"
                        role="switch"
                        prop:checked=move || app.settings.get().reminder
                        on:change:target=move |e| {
                            change(|s, v| s.reminder = v == 1, u32::from(e.target().checked()));
                        }
                    />
                </label>
                <Show when=move || app.settings.get().reminder>
                    <label class="line">
                        "Ura opomnika"
                        <select on:change:target=move |e| {
                            if let Ok(hour) = e.target().value().parse() {
                                change(|s, v| s.reminder_hour = v, hour);
                            }
                        }>
                            {(0..24)
                                .map(|hour| {
                                    view! {
                                        <option
                                            value=hour
                                            selected=app.settings.get_untracked().reminder_hour == hour
                                        >
                                            {hour}
                                            ".00"
                                        </option>
                                    }
                                })
                                .collect_view()}
                        </select>
                    </label>
                </Show>
                <hr />
                <label class="line">
                    <span>
                        "Zmagovalci"
                        <small>"Vsako jutro ob 8.00, ob ponedeljkih tudi tedenski"</small>
                    </span>
                    <input
                        type="checkbox"
                        role="switch"
                        prop:checked=move || app.settings.get().winners
                        on:change:target=move |e| {
                            change(|s, v| s.winners = v == 1, u32::from(e.target().checked()));
                        }
                    />
                </label>
                <hr />
                <label class="line">
                    <span>
                        "Vabila v skupine"
                        <small>"Telefon jih preveri približno enkrat na uro"</small>
                    </span>
                    <input
                        type="checkbox"
                        role="switch"
                        prop:checked=move || app.settings.get().invites
                        on:change:target=move |e| {
                            change(|s, v| s.invites = v == 1, u32::from(e.target().checked()));
                        }
                    />
                </label>
                <hr />
                <p class="hint">
                    "Ure veljajo po slovenskem času. Telefon lahko obvestilo nekoliko zamakne."
                </p>
            </div>

            <h2>"O aplikaciji"</h2>
            <Show when=move || app.update.with(Option::is_some)>
                <button class="card line" on:click=move |_| app.update_shown.set(true)>
                    "Na voljo je nova verzija"
                    <span class="hint">{move || app.update.get().map(|u| u.version)}</span>
                </button>
            </Show>
            <button class="card line" on:click=move |_| app.rules.set(true)>
                "Pravila igre"
            </button>
            <button class="card line" on:click=move |_| app.news.set(true)>
                "Kaj je novega"
                <span class="hint">"verzija " {VERSION}</span>
            </button>
            <button class="card line" on:click=move |_| share_app(app)>
                "Povabi prijatelje"
                <span class="hint">"deli povezavo"</span>
            </button>
            <p class="hint small">"Avtor igre: Nejc Galof"</p>
            <p class="hint small">
                "Besede izhajajo iz prostega slovenskega slovarja za črkovanje (Amebis, T. Erjavec, A. Košir, P. Peterlin, R. Ludvik), izbrane s pomočjo podatkov wordfreq. Pisava: Bricolage Grotesque."
            </p>

            <h2>"Račun"</h2>
            <form class="card" on:submit=change_password>
                <label>
                    "Novo geslo"
                    <PasswordInput
                        value=new_password
                        autocomplete="new-password"
                        placeholder=Some(format!("Vsaj {} znakov", password::MIN_LENGTH))
                    />
                </label>
                <p class="hint">"Z vzdevkom in geslom se prijaviš na novem telefonu."</p>
                <button>"Spremeni geslo"</button>
            </form>
            <button class="link danger" on:click=remove>
                "Izbriši račun"
            </button>
        </section>
    }
}
