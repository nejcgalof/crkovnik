//! Igralni dan in teden se menjata ob polnoči po slovenskem času.

use chrono::{DateTime, Datelike, Days, NaiveDate, NaiveTime, TimeZone, Utc};
use chrono_tz::Europe::Ljubljana;

/// Dolžina besede od ponedeljka do nedelje.
pub const WEEKLY_LENGTHS: [usize; 7] = [5, 6, 5, 6, 5, 6, 7];

pub fn game_date(now: DateTime<Utc>) -> NaiveDate {
    now.with_timezone(&Ljubljana).date_naive()
}

/// Trenutek, ko je na dan `date` v Sloveniji ura `hour`.
pub fn at_hour(date: NaiveDate, hour: u32) -> Option<DateTime<Utc>> {
    let local = date.and_time(NaiveTime::from_hms_opt(hour, 0, 0)?);
    let moment = Ljubljana.from_local_datetime(&local).earliest()?;
    Some(moment.with_timezone(&Utc))
}

pub fn word_length(date: NaiveDate) -> usize {
    WEEKLY_LENGTHS[date.weekday().num_days_from_monday() as usize]
}

/// Ponedeljek tedna, v katerem je `date`.
pub fn week_start(date: NaiveDate) -> NaiveDate {
    date - Days::new(date.weekday().num_days_from_monday().into())
}

/// Prvi dan meseca, v katerem je `date`.
pub fn month_start(date: NaiveDate) -> NaiveDate {
    date - Days::new(date.day0().into())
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
    fn hours_follow_daylight_saving_time() {
        let utc = |date| at_hour(day(date), 19).unwrap().to_rfc3339();
        assert_eq!(utc("2026-12-27"), "2026-12-27T18:00:00+00:00");
        assert_eq!(utc("2026-07-01"), "2026-07-01T17:00:00+00:00");
        assert_eq!(at_hour(day("2026-07-01"), 24), None);
    }

    #[test]
    fn week_runs_from_monday_to_sunday_across_new_year() {
        let week = week_days(day("2027-01-03"));
        assert_eq!(week[0], day("2026-12-28"));
        assert_eq!(week[6], day("2027-01-03"));
        assert_eq!(week_start(day("2026-12-28")), day("2026-12-28"));
    }

    #[test]
    fn month_starts_on_the_first() {
        assert_eq!(month_start(day("2028-02-29")), day("2028-02-01"));
        assert_eq!(month_start(day("2027-01-01")), day("2027-01-01"));
    }

    #[test]
    fn sunday_has_the_longest_word() {
        let lengths = week_days(day("2026-12-28")).map(word_length);
        assert_eq!(lengths, [5, 6, 5, 6, 5, 6, 7]);
    }
}
