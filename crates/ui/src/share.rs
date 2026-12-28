//! Besedila, ki jih igralec pošlje drugim. Rešitve nikoli ne izdajo.

use crkovnik_core::{
    api::{Game, GameStatus, Group, Stats},
    game::Mark,
    text,
};
use leptos::{prelude::*, task::spawn_local};

use crate::{App, api, native};

/// Osebno sporočilo o današnji igri. Stavki se izogibajo oblikam, ki bi
/// razkrile ali zgrešile spol igralca.
fn message(game: &Game, nickname: &str, streak: u32) -> String {
    let outcome = match (game.status, game.guesses.len()) {
        (GameStatus::Solved, 1) => "uganjeno v prvem poskusu! 🤯",
        (GameStatus::Solved, 2) => "uganjeno že v drugem poskusu! 🔥",
        (GameStatus::Solved, 3) => "uganjeno v tretjem poskusu! 💪",
        (GameStatus::Solved, 4) => "uganjeno v četrtem poskusu 👏",
        (GameStatus::Solved, 5) => "uganjeno v petem poskusu 😅",
        (GameStatus::Solved, _) => "uganjeno v zadnjem poskusu! 😮",
        _ => "tokrat je zmagala beseda 🙈",
    };
    let mut details = vec![
        text::date(game.date),
        text::points(game.points.unwrap_or_default().into()),
    ];
    if streak > 1 {
        details.push(format!("niz: {}", text::days(streak)));
    }
    let rows: Vec<String> = game
        .guesses
        .iter()
        .map(|guess| {
            guess
                .marks
                .iter()
                .map(|mark| match mark {
                    Mark::Correct => '🟩',
                    Mark::Present => '🟨',
                    Mark::Absent => '⬜',
                })
                .collect()
        })
        .collect();
    format!(
        "{nickname} in beseda dneva: {outcome}\n{}\n\n{}\n\nPoskusi še ti v Črkovniku: {}",
        details.join(" · "),
        rows.join("\n"),
        api::BASE
    )
}

pub fn share_result(app: App, game: &Game) {
    let game = game.clone();
    let nickname = app
        .session
        .with_untracked(|s| s.as_ref().map(|s| s.nickname.clone()))
        .unwrap_or_default();
    spawn_local(async move {
        // Brez povezave gre sporočilo naprej pač brez niza.
        let streak = api::get::<Stats>("/me/stats")
            .await
            .map_or(0, |stats| stats.streak);
        send(app, message(&game, &nickname, streak)).await;
    });
}

pub fn share_app(app: App) {
    let invitation = format!(
        "Igram Črkovnik, slovensko besedno igro. Vsak dan nas čaka ena beseda, ista za vse, \
         točke pa štejejo za tedensko zmago v skupini. Pridruži se: {}",
        api::BASE
    );
    spawn_local(send(app, invitation));
}

fn group_invitation(name: &str, code: &str) -> String {
    format!(
        "Pridruži se skupini »{name}« v Črkovniku, slovenski besedni igri!\n\n\
         {}/s/{code}",
        api::BASE
    )
}

pub fn share_group(app: App, group: &Group) {
    spawn_local(send(app, group_invitation(&group.name, &group.invite_code)));
}

async fn send(app: App, message: String) {
    if !native::is_app() {
        copy(app, message);
    } else if native::share_text(&message).await.is_err() {
        app.say("Deljenje ni uspelo.");
    }
}

/// Namesto deljenja, kjer ga ni: besedilo gre v odložišče.
fn copy(app: App, text: String) {
    spawn_local(async move {
        let copied = wasm_bindgen_futures::JsFuture::from(
            window().navigator().clipboard().write_text(&text),
        )
        .await;
        app.say(if copied.is_ok() {
            "Besedilo je kopirano."
        } else {
            "Kopiranje ni uspelo."
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crkovnik_core::api::Guess;

    fn game(status: GameStatus) -> Game {
        let guess = |word: &str, marks| Guess {
            word: word.to_owned(),
            marks,
        };
        Game {
            date: "2026-12-28".parse().unwrap(),
            length: 3,
            max_attempts: 6,
            status,
            guesses: vec![
                guess("abc", vec![Mark::Absent, Mark::Present, Mark::Correct]),
                guess("bac", vec![Mark::Correct; 3]),
            ],
            points: Some(5),
            answer: Some("bac".to_owned()),
        }
    }

    #[test]
    fn describes_the_game_without_revealing_the_word() {
        assert_eq!(
            message(&game(GameStatus::Solved), "Ana", 5),
            format!(
                "Ana in beseda dneva: uganjeno že v drugem poskusu! 🔥\n\
                 28. 12. · 5 točk · niz: 5 dni\n\n⬜🟨🟩\n🟩🟩🟩\n\n\
                 Poskusi še ti v Črkovniku: {}",
                api::BASE
            )
        );
    }

    #[test]
    fn invitation_has_everything_needed_to_join() {
        let text = group_invitation("Druščina", "PBA6E8");
        for part in ["»Druščina«", "PBA6E8", api::BASE] {
            assert!(text.contains(part), "{part}");
        }
    }

    #[test]
    fn failure_and_short_streak() {
        let text = message(&game(GameStatus::Failed), "Bor", 1);
        assert!(text.starts_with("Bor in beseda dneva: tokrat je zmagala beseda"));
        assert!(!text.contains("niz") && !text.contains("bac"));
    }
}
