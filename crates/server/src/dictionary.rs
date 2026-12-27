use crkovnik_core::word::Word;

macro_rules! list {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".bin"))
    };
}

fn allowed(length: usize) -> &'static [u8] {
    match length {
        5 => list!("dovoljene-5"),
        6 => list!("dovoljene-6"),
        7 => list!("dovoljene-7"),
        _ => &[],
    }
}

fn answers(length: usize) -> &'static [u8] {
    match length {
        5 => list!("resitve-5"),
        6 => list!("resitve-6"),
        7 => list!("resitve-7"),
        _ => &[],
    }
}

/// Kratka razlaga rešitve. Besede, ki so bile pozneje izločene, je nimajo.
pub fn explanation(answer: &Word) -> Option<&'static str> {
    let lines = match answer.len() {
        5 => include_str!("../data/resitve-5.txt"),
        6 => include_str!("../data/resitve-6.txt"),
        7 => include_str!("../data/resitve-7.txt"),
        _ => return None,
    };
    let answer = answer.to_string();
    lines
        .lines()
        .find_map(|line| line.strip_prefix(answer.as_str())?.strip_prefix(": "))
}

/// Dvojiško iskanje po besedah stalne dolžine.
pub fn is_allowed(word: &Word) -> bool {
    let (words, target) = (allowed(word.len()), word.letters());
    let (mut low, mut high) = (0, words.len() / word.len());
    while low < high {
        let middle = usize::midpoint(low, high);
        let start = middle * word.len();
        match words[start..start + word.len()].cmp(target) {
            std::cmp::Ordering::Equal => return true,
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
        }
    }
    false
}

/// Rešitev, ki je še ni bilo. `used` je urejen od najstarejše naprej; ko besed
/// zmanjka, pride znova na vrsto najstarejša.
pub fn pick_answer(length: usize, used: &[Word], random: u32) -> Option<Word> {
    let unused: Vec<&[u8]> = answers(length)
        .chunks_exact(length)
        .filter(|a| !used.iter().any(|u| u.letters() == *a))
        .collect();
    if unused.is_empty() {
        return used.first().cloned();
    }
    Word::from_letters(unused[random as usize % unused.len()])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str) -> Word {
        Word::parse(text).unwrap()
    }

    #[test]
    fn knows_base_and_inflected_forms() {
        for text in [
            "mačka", "mačke", "hruška", "knjigo", "čebela", "sonce", "žlica",
        ] {
            assert!(is_allowed(&word(text)), "{text}");
        }
        for text in ["aaaaa", "žžžžž", "bflmp", "mačkaa", "dan"] {
            assert!(!is_allowed(&word(text)), "{text}");
        }
    }

    #[test]
    fn finds_every_answer() {
        for length in 5..=7 {
            assert!(answers(length).len() / length > 500);
            for answer in answers(length).chunks_exact(length) {
                let answer = Word::from_letters(answer).unwrap();
                assert!(is_allowed(&answer));
                assert!(explanation(&answer).is_some(), "{answer}");
            }
        }
    }

    #[test]
    fn explains_only_answers() {
        assert_eq!(
            explanation(&word("naselje")),
            Some("skupina hiš, kjer živijo ljudje")
        );
        assert_eq!(explanation(&word("naselja")), None);
    }

    #[test]
    fn answers_do_not_repeat_until_exhausted() {
        let mut used = Vec::new();
        let count = answers(5).len() / 5;
        for i in 0..count {
            let next = pick_answer(5, &used, i as u32 * 7919).unwrap();
            assert!(!used.contains(&next));
            used.push(next);
        }
        assert_eq!(pick_answer(5, &used, 3), Some(used[0].clone()));
    }
}
