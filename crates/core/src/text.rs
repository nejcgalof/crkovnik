//! Slovenska besedila, ki se pregibajo ali izhajajo iz datuma.

use chrono::{Datelike, NaiveDate};

pub const DAY_LETTERS: [&str; 7] = ["P", "T", "S", "Č", "P", "S", "N"];
const DAYS: [&str; 7] = [
    "ponedeljek",
    "torek",
    "sreda",
    "četrtek",
    "petek",
    "sobota",
    "nedelja",
];

const MONTHS: [&str; 12] = [
    "januar",
    "februar",
    "marec",
    "april",
    "maj",
    "junij",
    "julij",
    "avgust",
    "september",
    "oktober",
    "november",
    "december",
];

/// Izbere obliko samostalnika: 1 točka, 2 točki, 3 točke, 5 točk, 101 točka.
fn plural(n: u32, forms: [&str; 4]) -> String {
    let form = match n % 100 {
        1 => forms[0],
        2 => forms[1],
        3 | 4 => forms[2],
        _ => forms[3],
    };
    format!("{n} {form}")
}

pub fn points(n: u32) -> String {
    plural(n, ["točka", "točki", "točke", "točk"])
}

pub fn days(n: u32) -> String {
    plural(n, ["dan", "dneva", "dnevi", "dni"])
}

pub fn weeks_won(n: u32) -> String {
    plural(
        n,
        [
            "osvojen teden",
            "osvojena tedna",
            "osvojeni tedni",
            "osvojenih tednov",
        ],
    )
}

pub fn members(n: u32) -> String {
    plural(n, ["član", "člana", "člani", "članov"])
}

pub fn date(date: NaiveDate) -> String {
    format!("{}. {}.", date.day(), date.month())
}

/// »december 2026«
pub fn month(date: NaiveDate) -> String {
    format!("{} {}", MONTHS[date.month0() as usize], date.year())
}

pub fn day(date_: NaiveDate, today: NaiveDate) -> String {
    match (today - date_).num_days() {
        0 => "danes".to_owned(),
        1 => "včeraj".to_owned(),
        _ => format!(
            "{}, {}",
            DAYS[date_.weekday().num_days_from_monday() as usize],
            date(date_)
        ),
    }
}

/// »Ana«, »Ana in Bor«, »Ana, Bor in Cene«.
pub fn list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} in {last}", rest.join(", ")),
    }
}

/// Glagol se ujema s številom zmagovalcev.
pub fn wins(count: usize) -> &'static str {
    match count {
        1 => "osvoji",
        2 => "osvojita",
        _ => "osvojijo",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nouns_agree_with_numbers() {
        let texts = [0, 1, 2, 3, 4, 5, 11, 101, 102].map(points);
        assert_eq!(
            texts,
            [
                "0 točk",
                "1 točka",
                "2 točki",
                "3 točke",
                "4 točke",
                "5 točk",
                "11 točk",
                "101 točka",
                "102 točki"
            ]
        );
    }

    #[test]
    fn dates_read_naturally() {
        let d = |t: &str| t.parse::<NaiveDate>().unwrap();
        let today = d("2026-12-28");
        assert_eq!(day(today, today), "danes");
        assert_eq!(day(d("2026-12-27"), today), "včeraj");
        assert_eq!(day(d("2026-12-24"), today), "četrtek, 24. 12.");
        assert_eq!(month(today), "december 2026");
    }

    #[test]
    fn names_are_joined() {
        let names = ["Ana", "Bor", "Cene"].map(String::from);
        assert_eq!(list(&names[..1]), "Ana");
        assert_eq!(list(&names[..2]), "Ana in Bor");
        assert_eq!(list(&names), "Ana, Bor in Cene");
    }
}
