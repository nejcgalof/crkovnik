use chrono::{Days, NaiveDate};
use crkovnik_core::{
    api::{
        CreateGroupRequest, DayEntry, DayStandings, GameStatus, Group, JoinGroupRequest, Player,
        WeekStandings,
    },
    calendar, text,
};
use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};

use crate::{
    answer::Answer,
    api,
    invites::{InviteActions, InviteSheet},
    today, use_app,
};

#[component]
pub fn Groups() -> impl IntoView {
    let app = use_app();
    let groups = RwSignal::new(None::<Vec<Group>>);
    let selected = RwSignal::new(None::<String>);
    let adding = RwSignal::new(false);

    let load = move |select: Option<String>| {
        spawn_local(async move {
            match api::get::<Vec<Group>>("/groups").await {
                Ok(list) => {
                    let known = select.filter(|id| list.iter().any(|g| g.id == *id));
                    selected.set(known.or_else(|| list.first().map(|g| g.id.clone())));
                    adding.set(false);
                    groups.set(Some(list));
                }
                Err(e) => app.fail(e),
            }
        });
    };
    // Tudi po sprejetem vabilu ali povezavi, ko je ta zaslon lahko že odprt.
    Effect::new(move |_| load(app.group.get()));

    let current = Memo::new(move |_| {
        let id = selected.get()?;
        groups.with(|list| list.as_ref()?.iter().find(|g| g.id == id).cloned())
    });
    let show_form = move || adding.get() || groups.with(|g| g.as_ref().is_some_and(Vec::is_empty));

    view! {
        <section class="page">
            <header>
                <h1>"Skupine"</h1>
            </header>
            <For
                each=move || app.inbox.get().unwrap_or_default().invites
                key=|i| i.group_id.clone()
                let:invite
            >
                <div class="card">
                    <InviteActions invite />
                </div>
            </For>
            <Show
                when=move || groups.with(Option::is_some)
                fallback=|| view! { <p class="hint">"Nalagam …"</p> }
            >
                <Show when=move || groups.with(|g| g.as_ref().is_some_and(|g| !g.is_empty()))>
                    <div class="chips">
                        <For each=move || groups.get().unwrap_or_default() key=|g| g.id.clone() let:group>
                            {
                                let id = StoredValue::new(group.id);
                                let active = move || {
                                    !adding.get() && selected.get() == Some(id.get_value())
                                };
                                view! {
                                    <button
                                        aria-pressed=move || active().to_string()
                                        on:click=move |_| {
                                            adding.set(false);
                                            selected.set(Some(id.get_value()));
                                        }
                                    >
                                        {group.name}
                                    </button>
                                }
                            }
                        </For>
                        <button
                            aria-pressed=move || adding.get().to_string()
                            aria-label="Dodaj skupino"
                            on:click=move |_| adding.set(true)
                        >
                            "+"
                        </button>
                    </div>
                </Show>
                <Show
                    when=show_form
                    fallback=move || {
                        view! {
                            {move || {
                                current
                                    .get()
                                    .map(|group| {
                                        view! {
                                            <GroupView group on_leave=Callback::new(move |()| load(None)) />
                                        }
                                    })
                            }}
                        }
                    }
                >
                    <AddGroup on_added=Callback::new(move |id| load(Some(id))) />
                </Show>
            </Show>
        </section>
    }
}

#[component]
fn AddGroup(on_added: Callback<String>) -> impl IntoView {
    let app = use_app();
    let code = RwSignal::new(String::new());
    let name = RwSignal::new(String::new());
    let finish = move |reply: api::ApiResult<Group>| match reply {
        Ok(group) => on_added.run(group.id),
        Err(e) => app.fail(e),
    };
    let join = move |event: SubmitEvent| {
        event.prevent_default();
        let invite_code = code.get_untracked();
        spawn_local(async move {
            finish(api::post("/groups/join", &JoinGroupRequest { invite_code }).await);
        });
    };
    let create = move |event: SubmitEvent| {
        event.prevent_default();
        let name = name.get_untracked();
        spawn_local(async move {
            finish(api::post("/groups", &CreateGroupRequest { name }).await);
        });
    };
    view! {
        <form class="card" on:submit=join>
            <label>
                "Koda skupine"
                <input
                    bind:value=code
                    autocomplete="off"
                    autocapitalize="characters"
                    placeholder="Dobiš jo od prijatelja"
                />
            </label>
            <button class="primary">"Pridruži se"</button>
        </form>
        <form class="card" on:submit=create>
            <label>
                "Ime nove skupine"
                <input bind:value=name maxlength="30" autocomplete="off" placeholder="Na primer Sodelavci" />
            </label>
            <button>"Ustvari skupino"</button>
        </form>
    }
}

#[component]
fn GroupView(group: Group, on_leave: Callback<()>) -> impl IntoView {
    let app = use_app();
    let weekly = RwSignal::new(false);
    let date = RwSignal::new(today());
    let day_data = RwSignal::new(None::<DayStandings>);
    let week_data = RwSignal::new(None::<WeekStandings>);
    let id = StoredValue::new(group.id.clone());
    let last_member = group.members == 1;
    let inviting = RwSignal::new(false);
    let invited_group = StoredValue::new(group.clone());

    Effect::new(move |_| {
        let (weekly, date) = (weekly.get(), date.get());
        day_data.set(None);
        week_data.set(None);
        let id = id.get_value();
        spawn_local(async move {
            // Med nalaganjem je lahko igralec že prešel na drug dan ali skupino.
            let done = if weekly {
                api::get::<WeekStandings>(&format!("/groups/{id}/weeks/{date}"))
                    .await
                    .map(|data| {
                        week_data.try_set(Some(data));
                    })
            } else {
                api::get::<DayStandings>(&format!("/groups/{id}/days/{date}"))
                    .await
                    .map(|data| {
                        day_data.try_set(Some(data));
                    })
            };
            if let Err(e) = done {
                app.fail(e);
            }
        });
    });

    let step = move || Days::new(if weekly.get() { 7 } else { 1 });
    let next = move || Some(date.get() + step()).filter(|d| calendar_allows(*d, weekly.get()));
    let label = move || {
        let date = date.get();
        if weekly.get() {
            let days = calendar::week_days(date);
            if days.contains(&today()) {
                "ta teden".to_owned()
            } else {
                format!("{} – {}", text::date(days[0]), text::date(days[6]))
            }
        } else {
            text::day(date, today())
        }
    };
    let leave = move |_| {
        let question = if last_member {
            "Zapustim skupino? V njej ni nikogar drugega, zato se bo izbrisala z vsemi rezultati."
        } else {
            "Zapustim skupino? Če se vrneš, stari rezultati ne štejejo več."
        };
        let sure = window().confirm_with_message(question).unwrap_or(false);
        if sure {
            spawn_local(async move {
                match api::delete(&format!("/groups/{}/membership", id.get_value())).await {
                    Ok(()) => on_leave.run(()),
                    Err(e) => app.fail(e),
                }
            });
        }
    };

    view! {
        <div class="segments" role="group">
            <button
                aria-pressed=move || (!weekly.get()).to_string()
                on:click=move |_| weekly.set(false)
            >
                "Dan"
            </button>
            <button aria-pressed=move || weekly.get().to_string() on:click=move |_| weekly.set(true)>
                "Teden"
            </button>
        </div>
        <div class="pager">
            <button aria-label="Nazaj" on:click=move |_| date.set(date.get() - step())>
                "‹"
            </button>
            <h2>{label}</h2>
            <button
                aria-label="Naprej"
                disabled=move || next().is_none()
                on:click=move |_| {
                    if let Some(d) = next() {
                        date.set(d.min(today()));
                    }
                }
            >
                "›"
            </button>
        </div>
        {move || day_data.get().map(|data| view! { <DayView data /> })}
        {move || week_data.get().map(|data| view! { <WeekView data /> })}
        <div class="card invite">
            <p>"Koda skupine (" {text::members(group.members)} ")"</p>
            <p class="code">{group.invite_code.clone()}</p>
            <button class="primary" on:click=move |_| inviting.set(true)>"Povabi v skupino"</button>
        </div>
        <Show when=move || inviting.get()>
            <InviteSheet
                group=invited_group.get_value()
                on_close=Callback::new(move |()| inviting.set(false))
            />
        </Show>
        <button class="link" on:click=leave>
            "Zapusti skupino"
        </button>
    }
}

/// V prihodnost ni mogoče, teden pa se sme začeti najpozneje danes.
fn calendar_allows(date: NaiveDate, weekly: bool) -> bool {
    let first = if weekly {
        calendar::week_start(date)
    } else {
        date
    };
    first <= today()
}

#[component]
fn Winners(winners: Vec<Player>, period: &'static str) -> impl IntoView {
    let names: Vec<String> = winners.into_iter().map(|w| w.nickname).collect();
    (!names.is_empty()).then(|| {
        view! {
            <p class="winners">
                <strong>{text::list(&names)}</strong>
                " "
                {text::wins(names.len())}
                " "
                {period}
                "."
            </p>
        }
    })
}

fn describe(entry: &DayEntry, is_final: bool) -> String {
    match entry.status {
        GameStatus::Solved => format!("{}. poskus", entry.attempts),
        GameStatus::Failed => "neuganjeno".to_owned(),
        _ if is_final => "neodigrano".to_owned(),
        GameStatus::Playing => "še ugiba".to_owned(),
        GameStatus::Waiting => "še ne igra".to_owned(),
    }
}

#[component]
fn DayView(data: DayStandings) -> impl IntoView {
    let is_final = data.is_final;
    view! {
        <Winners winners=data.winners period="dan" />
        {data
            .answer
            .map(|word| view! { <Answer word /> })}
        <ol class="standings">
            {data
                .entries
                .into_iter()
                .map(|entry| {
                    view! {
                        <li class:first=entry.rank == Some(1) && entry.points != Some(0)>
                            <span class="rank">
                                {entry.rank.map_or("–".to_owned(), |r| format!("{r}."))}
                            </span>
                            <span class="name">
                                {entry.player.nickname.clone()}
                                <small>{describe(&entry, is_final)}</small>
                            </span>
                            <span class="points">{entry.points}</span>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}

#[component]
fn WeekView(data: WeekStandings) -> impl IntoView {
    view! {
        <Winners winners=data.winners period="teden" />
        <ol class="standings week">
            {data
                .entries
                .into_iter()
                .map(|entry| {
                    let days = entry
                        .days
                        .iter()
                        .zip(text::DAY_LETTERS)
                        .map(|(points, day)| {
                            view! {
                                <span class:played=points.is_some()>
                                    <i>{day}</i>
                                    {points.map_or("·".to_owned(), |p| p.to_string())}
                                </span>
                            }
                        })
                        .collect_view();
                    view! {
                        <li class:first=entry.rank == 1 && entry.points != 0>
                            <span class="rank">{entry.rank} "."</span>
                            <span class="name">
                                {entry.player.nickname}
                                <small>
                                    {match entry.weeks_won {
                                        0 => "brez osvojenega tedna".to_owned(),
                                        n => text::weeks_won(n),
                                    }}
                                </small>
                            </span>
                            <span class="points">{entry.points}</span>
                            <span class="days">{days}</span>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}
