//! Vabila v skupine: prejeta po vzdevku, odprta s povezavo in poslana drugim.

use crkovnik_core::{
    api::{
        Group, GroupPreview, Inbox, Invite, InviteRequest, JoinGroupRequest, NicknameRequest,
        Player,
    },
    text,
};
use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};

use crate::{App, api, native, share::share_group, use_app};

pub async fn load(app: App) {
    // Vabila so stranska stvar, zato napake povezave tu ne kažemo še enkrat.
    if let Ok(inbox) = api::get::<Inbox>("/inbox").await
        && app.inbox.get_untracked().as_ref() != Some(&inbox)
    {
        app.inbox.set(Some(inbox));
    }
}

/// Prevzame povezavo, s katero je igralec odprl aplikacijo.
pub async fn take_link(app: App) {
    if let Some(code) = native::take_link().await {
        app.link.set(Some(code));
    }
}

fn joined(app: App, reply: api::ApiResult<Group>) {
    match reply {
        Ok(group) => {
            app.say(format!("Zdaj igraš v skupini »{}«.", group.name));
            app.show_group(group.id);
        }
        Err(e) => app.fail(e),
    }
    spawn_local(load(app));
}

#[component]
pub fn InviteActions(invite: Invite) -> impl IntoView {
    let app = use_app();
    let id = StoredValue::new(invite.group_id);
    let accept = move |_| {
        spawn_local(async move {
            let path = format!("/invites/{}/accept", id.get_value());
            joined(app, api::post(&path, &()).await);
        });
    };
    let decline = move |_| {
        spawn_local(async move {
            if let Err(e) = api::delete(&format!("/invites/{}", id.get_value())).await {
                app.fail(e);
            }
            load(app).await;
        });
    };
    view! {
        <p>
            <strong>{invite.invited_by}</strong>
            " te vabi v skupino "
            <strong>"»" {invite.group_name} "«"</strong>
            "."
        </p>
        <div class="pair">
            <button on:click=decline>"Zavrni"</button>
            <button class="primary" on:click=accept>
                "Sprejmi"
            </button>
        </div>
    }
}

/// Okna, ki igralca pričakajo ob odprtju. Vedno je odprto največ eno.
#[component]
pub fn InviteSheets() -> impl IntoView {
    let app = use_app();
    move || {
        if app.is_covered() {
            return None;
        }
        let inbox = app.inbox.get().unwrap_or_default();
        if inbox.name_taken {
            return Some(view! { <NewName /> }.into_any());
        }
        if let Some(code) = app.link.get() {
            return Some(view! { <JoinByLink code /> }.into_any());
        }
        let invite = inbox
            .invites
            .into_iter()
            .find(|i| app.postponed.with(|p| !p.contains(&i.group_id)))?;
        let id = invite.group_id.clone();
        Some(
            view! {
                <div class="overlay">
                    <section class="sheet" role="dialog" aria-labelledby="invite-title">
                        <h2 id="invite-title">"Vabilo v skupino"</h2>
                        <InviteActions invite />
                        <button
                            class="link"
                            on:click=move |_| app.postponed.update(|p| p.push(id.clone()))
                        >
                            "Pozneje"
                        </button>
                    </section>
                </div>
            }
            .into_any(),
        )
    }
}

/// Dva igralca z enakim vzdevkom sta mogoča samo iz časa pred verzijo 0.9.0.
#[component]
fn NewName() -> impl IntoView {
    let app = use_app();
    let nickname = RwSignal::new(String::new());
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let request = NicknameRequest {
            nickname: nickname.get_untracked(),
        };
        spawn_local(async move {
            match api::patch::<Player>("/me", &request).await {
                Ok(player) => app.renamed(player),
                Err(e) => app.fail(e),
            }
        });
    };
    view! {
        <div class="overlay">
            <section class="sheet" role="dialog" aria-labelledby="name-title">
                <h2 id="name-title">"Izberi nov vzdevek"</h2>
                <p>
                    "Vsak vzdevek ima odslej samo en igralec, da se lahko vabite po imenu. Tvojega že uporablja starejši račun. Rezultati in skupine ostanejo."
                </p>
                <form on:submit=submit>
                    <label>
                        "Vzdevek" <input bind:value=nickname maxlength="20" autocomplete="off" />
                    </label>
                    <button class="primary">"Shrani vzdevek"</button>
                </form>
            </section>
        </div>
    }
}

#[component]
fn JoinByLink(code: String) -> impl IntoView {
    let app = use_app();
    let code = StoredValue::new(code);
    let group = RwSignal::new(None::<GroupPreview>);
    spawn_local(async move {
        match api::get::<GroupPreview>(&format!("/invite-codes/{}", code.get_value())).await {
            Ok(found) => {
                group.try_set(Some(found));
            }
            Err(e) => {
                app.link.set(None);
                app.fail(e);
            }
        }
    });
    let join = move |already: bool| {
        spawn_local(async move {
            let request = JoinGroupRequest {
                invite_code: code.get_value(),
            };
            let reply = api::post::<Group>("/groups/join", &request).await;
            app.link.set(None);
            match reply {
                Ok(group) if already => app.show_group(group.id),
                reply => joined(app, reply),
            }
        });
    };
    move || {
        group.get().map(|found| {
            let title = if found.joined {
                "V tej skupini že igraš"
            } else {
                "Se pridružiš skupini?"
            };
            view! {
                <div class="overlay">
                    <section class="sheet" role="dialog" aria-labelledby="join-title">
                        <h2 id="join-title">{title}</h2>
                        <p>
                            <strong>"»" {found.name} "«"</strong>
                            " ("
                            {text::members(found.members)}
                            ")"
                        </p>
                        <button class="primary" on:click=move |_| join(found.joined)>
                            {if found.joined { "Pokaži skupino" } else { "Pridruži se" }}
                        </button>
                        <button on:click=move |_| app.link.set(None)>"Zapri"</button>
                    </section>
                </div>
            }
        })
    }
}

/// Okno za vabljenje: po vzdevku, če prijatelj že igra, sicer s povezavo.
#[component]
pub fn InviteSheet(group: Group, on_close: Callback<()>) -> impl IntoView {
    let app = use_app();
    let nickname = RwSignal::new(String::new());
    let id = StoredValue::new(group.id.clone());
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let request = InviteRequest {
            nickname: nickname.get_untracked(),
        };
        spawn_local(async move {
            match api::post_only(&format!("/groups/{}/invites", id.get_value()), &request).await {
                Ok(()) => {
                    app.say(format!("Vabilo je poslano: {}.", request.nickname.trim()));
                    nickname.try_set(String::new());
                }
                Err(e) => app.fail(e),
            }
        });
    };
    view! {
        <div class="overlay">
            <section class="sheet" role="dialog" aria-labelledby="send-title">
                <h2 id="send-title">"Povabi v »" {group.name.clone()} "«"</h2>
                <form on:submit=submit>
                    <label>
                        "Vzdevek igralca"
                        <input bind:value=nickname maxlength="20" autocomplete="off" />
                    </label>
                    <button class="primary">"Pošlji vabilo"</button>
                </form>
                <hr />
                <p class="hint">"Prijatelj še ne igra ali ne poznaš vzdevka?"</p>
                <button on:click=move |_| share_group(app, &group)>"Deli povezavo"</button>
                <button class="link" on:click=move |_| on_close.run(())>
                    "Zapri"
                </button>
            </section>
        </div>
    }
}
