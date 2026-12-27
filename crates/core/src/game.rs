use serde::{Deserialize, Serialize};

use crate::word::Word;

pub const MAX_ATTEMPTS: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    /// Črka je na pravem mestu.
    Correct,
    /// Črka je v besedi, a drugje.
    Present,
    /// Črke ni v besedi (ali pa so vse njene pojavitve že porabljene).
    Absent,
}

/// Oceni poskus. Ponovljena črka je označena največ tolikokrat, kolikorkrat
/// je v rešitvi, pri čemer imajo prednost zadetki na pravem mestu.
///
/// Besedi morata biti enako dolgi.
pub fn mark_guess(answer: &Word, guess: &Word) -> Vec<Mark> {
    assert_eq!(answer.len(), guess.len(), "besedi nista enako dolgi");
    let mut marks = vec![Mark::Absent; guess.len()];
    let mut left = [0u8; crate::word::ALPHABET.len()];

    for (i, (a, g)) in answer.letters().iter().zip(guess.letters()).enumerate() {
        if a == g {
            marks[i] = Mark::Correct;
        } else {
            left[usize::from(*a)] += 1;
        }
    }
    for (mark, g) in marks.iter_mut().zip(guess.letters()) {
        let left = &mut left[usize::from(*g)];
        if *mark == Mark::Absent && *left > 0 {
            *mark = Mark::Present;
            *left -= 1;
        }
    }
    marks
}

/// 6 točk za rešitev v prvem poskusu, 1 v šestem, 0 za nerešeno.
pub fn points(attempts: u8, solved: bool) -> u8 {
    if solved {
        (MAX_ATTEMPTS + 1).saturating_sub(attempts)
    } else {
        0
    }
}

/// Uvrstitve za padajoče urejene točke: izenačeni si delijo mesto (1, 1, 3).
pub fn ranks(sorted_points: &[u32]) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::with_capacity(sorted_points.len());
    for (i, p) in sorted_points.iter().enumerate() {
        let tied = i > 0 && sorted_points[i - 1] == *p;
        out.push(if tied { out[i - 1] } else { i as u32 + 1 });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marks(answer: &str, guess: &str) -> String {
        mark_guess(&Word::parse(answer).unwrap(), &Word::parse(guess).unwrap())
            .iter()
            .map(|m| match m {
                Mark::Correct => 'C',
                Mark::Present => 'P',
                Mark::Absent => '-',
            })
            .collect()
    }

    #[test]
    fn marks_plain_words() {
        assert_eq!(marks("miška", "miška"), "CCCCC");
        assert_eq!(marks("miška", "vojne"), "-----");
        assert_eq!(marks("sonce", "cesno"), "PPPPP");
    }

    #[test]
    fn s_and_š_are_different_letters() {
        assert_eq!(marks("miška", "miska"), "CC-CC");
    }

    #[test]
    fn repeated_letter_is_marked_only_as_often_as_it_occurs() {
        // Rešitev ima en »a« (na koncu), zato prvi »a« ostane siv.
        assert_eq!(marks("miška", "banka"), "---CC");
        // Rešitev ima dva »a«, oba sta na drugih mestih.
        assert_eq!(marks("kanal", "alarm"), "PPP--");
        // Tretji »a« nima več para.
        assert_eq!(marks("banka", "aaabc"), "PC-P-");
    }

    #[test]
    fn scoring() {
        let solved: Vec<u8> = (1..=6).map(|a| points(a, true)).collect();
        assert_eq!(solved, [6, 5, 4, 3, 2, 1]);
        assert_eq!(points(6, false), 0);
    }

    #[test]
    fn ties_share_a_rank() {
        assert_eq!(ranks(&[9, 9, 7, 0]), [1, 1, 3, 4]);
        assert_eq!(ranks(&[]), Vec::<u32>::new());
    }
}
