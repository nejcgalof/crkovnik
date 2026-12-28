use chrono::{Days, NaiveDate};
use crkovnik_core::{
    api::{
        CreateGroupRequest, DayEntry, DayStandings, GameStatus, Group, GroupHistory,
        JoinGroupRequest, Player, WeekStandings,
    },
    calendar, text,
};
use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};

use crate::{
    answer::Answer,
    api,
    history::HistoryView,
    invites::{InviteActions, InviteSheet},
    moves::{MovesSheet, ReactionCounts},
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

#[derive(Clone, Copy, PartialEq)]
enum View {
    Day,
    Week,
    History,
}

#[derive(Clone)]
enum Data {
    Day(DayStandings),
    Week(WeekStandings),
    History(GroupHistory),
}

async fn fetch(group: String, view: View, date: NaiveDate) -> api::ApiResult<Data> {
    let path = format!("/groups/{group}");
    match view {
        View::Day => api::get(&format!("{path}/days/{date}"))
            .await
            .map(Data::Day),
        View::Week => api::get(&format!("{path}/weeks/{date}"))
            .await
            .map(Data::Week),
        View::History => api::get(&format!("{path}/history"))
            .await
            .map(Data::History),
    }
}

#[component]
fn GroupView(group: Group, on_leave: Callback<()>) -> impl IntoView {
    let app = use_app();
    let view = RwSignal::new(View::Day);
    let date = RwSignal::new(today());
    let data = RwSignal::new(None::<Data>);
    // Igralec, čigar poteze so odprte.
    let opened = RwSignal::new(None::<String>);
    let id = StoredValue::new(group.id.clone());
    let last_member = group.members == 1;
    let inviting = RwSignal::new(false);
    let invited_group = StoredValue::new(group.clone());

    let load = move |shown: View, day: NaiveDate| {
        spawn_local(async move {
            let reply = fetch(id.get_value(), shown, day).await;
            // Med nalaganjem je lahko igralec že prešel na drug dan ali skupino.
            let current = (view.try_get_untracked(), date.try_get_untracked());
            if current != (Some(shown), Some(day)) {
                return;
            }
            match reply {
                Ok(reply) => data.set(Some(reply)),
                Err(e) => app.fail(e),
            }
        });
    };
    Effect::new(move |_| {
        data.set(None);
        opened.set(None);
        load(view.get(), date.get());
    });
    let entry = Signal::derive(move || {
        let opened = opened.get()?;
        data.with(|data| match data {
            Some(Data::Day(day)) => day.entries.iter().find(|e| e.player.id == opened).cloned(),
            _ => None,
        })
    });

    let weekly = move || view.get() == View::Week;
    let step = move || Days::new(if weekly() { 7 } else { 1 });
    let next = move || Some(date.get() + step()).filter(|d| calendar_allows(*d, weekly()));
    let label = move || {
        let date = date.get();
        if weekly() {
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
            {[(View::Day, "Dan"), (View::Week, "Teden"), (View::History, "Zgodovina")]
                .into_iter()
                .map(|(option, label)| {
                    view! {
                        <button
                            aria-pressed=move || (view.get() == option).to_string()
                            on:click=move |_| view.set(option)
                        >
                            {label}
                        </button>
                    }
                })
                .collect_view()}
        </div>
        <Show when=move || view.get() != View::History>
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
        </Show>
        {move || {
            data.get()
                .map(|data| match data {
                    Data::Day(data) => view! { <DayView data opened /> }.into_any(),
                    Data::Week(data) => view! { <WeekView data /> }.into_any(),
                    Data::History(data) => view! { <HistoryView data /> }.into_any(),
                })
        }}
        {move || {
            opened
                .get()
                .map(|player| {
                    let date = date.get_untracked();
                    view! {
                        <MovesSheet
                            path=format!(
                                "/groups/{}/days/{date}/players/{player}",
                                id.get_value(),
                            )
                            entry
                            on_react=Callback::new(move |()| load(View::Day, date))
                            on_close=Callback::new(move |()| opened.set(None))
                        />
                    }
                })
        }}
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
fn DayView(data: DayStandings, opened: RwSignal<Option<String>>) -> impl IntoView {
    let is_final = data.is_final;
    let visible = data.answer.is_some();
    // Poskusi so znani vsem, poteze pa samo tistim, ki so dan že končali.
    let has_moves =
        move |entry: &DayEntry| entry.points.is_some() || is_final && entry.attempts > 0;
    let hint = data.entries.iter().any(has_moves).then_some(if visible {
        "Tapni igralca in poglej njegove poteze."
    } else {
        "Poteze drugih vidiš, ko končaš tudi ti."
    });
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
                    let first = entry.rank == Some(1) && entry.points != Some(0);
                    let can_open = visible && has_moves(&entry);
                    let status = describe(&entry, is_final);
                    let name = entry.player.nickname;
                    let points = u32::from(entry.points.unwrap_or_default());
                    let label = format!(
                        "{name}: {status}, {}. Pokaži poteze.",
                        text::points(points),
                    );
                    let row = view! {
                        <span class="rank">
                            {entry.rank.map_or("–".to_owned(), |r| format!("{r}."))}
                        </span>
                        <span class="name">
                            {name}
                            <small>{status} <ReactionCounts reactions=entry.reactions /></small>
                        </span>
                        <span class="points">{entry.points}</span>
                    };
                    let id = entry.player.id;
                    view! {
                        <li class:first=first>
                            {if can_open {
                                view! {
                                    <button
                                        class="entry"
                                        aria-label=label
                                        on:click=move |_| opened.set(Some(id.clone()))
                                    >
                                        {row}
                                    </button>
                                }
                                    .into_any()
                            } else {
                                view! { <div class="entry">{row}</div> }.into_any()
                            }}
                        </li>
                    }
                })
                .collect_view()}
        </ol>
        {hint.map(|hint| view! { <p class="hint">{hint}</p> })}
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
