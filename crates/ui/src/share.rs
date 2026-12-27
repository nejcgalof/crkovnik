//! Rezultat v obliki, ki rešitve ne izda.

use crkovnik_core::{
    api::{Game, GameStatus},
    game::Mark,
    text,
};
use leptos::task::spawn_local;

use crate::{App, api, native, welcome::copy};

pub fn message(game: &Game) -> String {
    let attempts = match game.status {
        GameStatus::Solved => game.guesses.len().to_string(),
        _ => "X".to_owned(),
    };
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
        "Črkovnik {} · {attempts}/{}\n\n{}\n\n{}",
        text::date(game.date),
        game.max_attempts,
        rows.join("\n"),
        api::BASE
    )
}

pub fn share(app: App, message: &str) {
    let message = message.to_owned();
    if !native::is_app() {
        copy(app, message, "Rezultat je kopiran.");
        return;
    }
    spawn_local(async move {
        if native::share_text(&message).await.is_err() {
            app.say("Rezultata ni mogoče deliti.");
        }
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
    fn shows_squares_without_letters() {
        let text = message(&game(GameStatus::Solved));
        assert!(text.starts_with("Črkovnik 28. 12. · 2/6\n\n⬜🟨🟩\n🟩🟩🟩\n\nhttp"));
        assert!(!text.contains("bac") && !text.contains("abc"));
    }

    #[test]
    fn failed_game_is_marked_with_x() {
        assert!(message(&game(GameStatus::Failed)).contains("· X/6"));
    }
}
