use chrono::Days;
use crkovnik_core::{
    api::{GroupHistory, Player},
    text,
};
use leptos::prelude::*;

fn names(players: Vec<Player>) -> String {
    let names: Vec<String> = players.into_iter().map(|p| p.nickname).collect();
    text::list(&names)
}

#[component]
pub fn HistoryView(data: GroupHistory) -> impl IntoView {
    view! {
        <ol class="standings">
            {data
                .members
                .into_iter()
                .map(|m| {
                    let numbers = [
                        (m.days_won, "dnevi"),
                        (m.weeks_won, "tedni"),
                        (m.months_won, "meseci"),
                        (m.best_streak, "najdaljši niz"),
                    ];
                    view! {
                        <li class="record">
                            <span class="name">{m.player.nickname}</span>
                            <div class="numbers">
                                {numbers
                                    .into_iter()
                                    .map(|(number, label)| {
                                        view! {
                                            <p>
                                                <strong>{number}</strong>
                                                {label}
                                            </p>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
        <p class="hint">
            "Prve tri številke so osvojeni dnevi, tedni in meseci. Niz šteje zaporedne dni z uganjeno besedo."
        </p>
        {data
            .best_week
            .map(|best| {
                let end = best.week_start + Days::new(6);
                view! {
                    <h2>"Najboljši teden"</h2>
                    <div class="card line">
                        <span>
                            <strong>{names(best.players)}</strong>
                            <small>
                                {text::date(best.week_start)} " – " {text::date(end)}
                            </small>
                        </span>
                        <span>{text::points(best.points)}</span>
                    </div>
                }
            })}
        {(!data.months.is_empty())
            .then(|| {
                view! {
                    <h2>"Zmagovalci mesecev"</h2>
                    <ol class="standings months">
                        {data
                            .months
                            .into_iter()
                            .map(|m| {
                                let leading = match (m.is_final, m.players.len()) {
                                    (true, _) => "",
                                    (false, 1) => " (trenutno vodi)",
                                    (false, 2) => " (trenutno vodita)",
                                    (false, _) => " (trenutno vodijo)",
                                };
                                view! {
                                    <li>
                                        <span class="name">
                                            {names(m.players)}
                                            <small>{text::month(m.month)} {leading}</small>
                                        </span>
                                        <span>{text::points(m.points)}</span>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ol>
                }
            })}
    }
}
