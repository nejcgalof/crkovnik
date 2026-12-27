//! Statistika enega igralca.

use chrono::{Days, NaiveDate};

use crate::{api::Stats, game::MAX_ATTEMPTS};

/// Ena odigrana igra.
#[derive(Clone, Copy, Debug)]
pub struct Played {
    pub date: NaiveDate,
    pub solved: bool,
    pub attempts: u8,
}

/// `games` morajo biti urejene po datumu, za vsak dan največ ena.
///
/// Niz so zaporedni dnevi z uganjeno besedo. Današnja neodigrana igra ga še ne
/// prekine.
pub fn stats(games: &[Played], today: NaiveDate) -> Stats {
    let mut by_attempt = [0; MAX_ATTEMPTS as usize];
    let (mut run, mut best_streak) = (0, 0);
    let mut last_solved: Option<NaiveDate> = None;
    for game in games {
        if !game.solved {
            run = 0;
            last_solved = None;
            continue;
        }
        if let Some(count) = usize::from(game.attempts)
            .checked_sub(1)
            .and_then(|i| by_attempt.get_mut(i))
        {
            *count += 1;
        }
        let follows = last_solved.is_some_and(|d| d + Days::new(1) == game.date);
        run = if follows { run + 1 } else { 1 };
        best_streak = best_streak.max(run);
        last_solved = Some(game.date);
    }
    let alive = last_solved.is_some_and(|d| d + Days::new(1) >= today);
    Stats {
        played: games.len() as u32,
        solved: by_attempt.iter().sum(),
        streak: if alive { run } else { 0 },
        best_streak,
        by_attempt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, n).unwrap()
    }

    /// Pari (dan, poskusi); 0 poskusov pomeni neuganjeno.
    fn of(games: &[(u32, u8)], today: u32) -> Stats {
        let games: Vec<Played> = games
            .iter()
            .map(|(d, attempts)| Played {
                date: day(*d),
                solved: *attempts > 0,
                attempts: if *attempts > 0 { *attempts } else { 6 },
            })
            .collect();
        stats(&games, day(today))
    }

    #[test]
    fn counts_games_and_attempts() {
        let s = of(&[(1, 3), (2, 0), (3, 3), (4, 6)], 4);
        assert_eq!((s.played, s.solved), (4, 3));
        assert_eq!(s.by_attempt, [0, 0, 2, 0, 0, 1]);
        assert_eq!(of(&[], 4), Stats::default());
    }

    #[test]
    fn streak_survives_until_the_end_of_an_unplayed_day() {
        let games = [(1, 2), (2, 2), (3, 2)];
        assert_eq!(of(&games, 3).streak, 3);
        assert_eq!(of(&games, 4).streak, 3);
        assert_eq!(of(&games, 5).streak, 0);
        assert_eq!(of(&games, 5).best_streak, 3);
    }

    #[test]
    fn missed_or_failed_day_breaks_the_streak() {
        let missed = of(&[(1, 2), (2, 2), (4, 2)], 4);
        assert_eq!((missed.streak, missed.best_streak), (1, 2));
        let failed = of(&[(1, 2), (2, 2), (3, 0)], 3);
        assert_eq!((failed.streak, failed.best_streak), (0, 2));
    }
}
