//! Igralni dan in teden se menjata ob polnoči po slovenskem času.

use chrono::{DateTime, Datelike, Days, NaiveDate, Utc};

/// Dolžina besede od ponedeljka do nedelje.
pub const WEEKLY_LENGTHS: [usize; 7] = [5, 6, 5, 6, 5, 6, 7];

pub fn game_date(now: DateTime<Utc>) -> NaiveDate {
    now.with_timezone(&chrono_tz::Europe::Ljubljana)
        .date_naive()
}

pub fn word_length(date: NaiveDate) -> usize {
    WEEKLY_LENGTHS[date.weekday().num_days_from_monday() as usize]
}

/// Ponedeljek tedna, v katerem je `date`.
pub fn week_start(date: NaiveDate) -> NaiveDate {
    date - Days::new(date.weekday().num_days_from_monday().into())
}

/// Vseh sedem dni tedna, v katerem je `date`.
pub fn week_days(date: NaiveDate) -> [NaiveDate; 7] {
    let start = week_start(date);
    std::array::from_fn(|i| start + Days::new(i as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    fn at(text: &str) -> NaiveDate {
        game_date(text.parse().unwrap())
    }

    #[test]
    fn day_changes_at_local_midnight_in_winter_and_summer() {
        assert_eq!(at("2026-12-27T22:59:59Z"), day("2026-12-27"));
        assert_eq!(at("2026-12-27T23:00:00Z"), day("2026-12-28"));
        assert_eq!(at("2026-07-01T21:59:59Z"), day("2026-07-01"));
        assert_eq!(at("2026-07-01T22:00:00Z"), day("2026-07-02"));
    }

    #[test]
    fn week_runs_from_monday_to_sunday_across_new_year() {
        let week = week_days(day("2027-01-03"));
        assert_eq!(week[0], day("2026-12-28"));
        assert_eq!(week[6], day("2027-01-03"));
        assert_eq!(week_start(day("2026-12-28")), day("2026-12-28"));
    }

    #[test]
    fn sunday_has_the_longest_word() {
        let lengths = week_days(day("2026-12-28")).map(word_length);
        assert_eq!(lengths, [5, 6, 5, 6, 5, 6, 7]);
    }
}
