use std::fmt;

/// Slovenska abeceda. Vrstni red določa tudi urejenost slovarja.
pub const ALPHABET: [char; 25] = [
    'a', 'b', 'c', 'č', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'r', 's',
    'š', 't', 'u', 'v', 'z', 'ž',
];

/// Beseda, zapisana z zaporednimi številkami črk v [`ALPHABET`].
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Word(Vec<u8>);

impl Word {
    /// Sprejme male in velike črke. Vrne `None`, če je v besedi karkoli, česar
    /// ni v slovenski abecedi.
    pub fn parse(text: &str) -> Option<Self> {
        let letters: Option<Vec<u8>> = text
            .trim()
            .chars()
            .flat_map(char::to_lowercase)
            .map(|c| ALPHABET.iter().position(|a| *a == c).map(|i| i as u8))
            .collect();
        letters.filter(|l| !l.is_empty()).map(Self)
    }

    /// Vrne `None`, če katera od številk ne pomeni črke.
    pub fn from_letters(letters: &[u8]) -> Option<Self> {
        let valid = !letters.is_empty() && letters.iter().all(|l| usize::from(*l) < ALPHABET.len());
        valid.then(|| Self(letters.to_vec()))
    }

    pub fn letters(&self) -> &[u8] {
        &self.0
    }

    #[expect(clippy::len_without_is_empty, reason = "beseda ni nikoli prazna")]
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl fmt::Display for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|l| write!(f, "{}", ALPHABET[usize::from(*l)]))
    }
}

impl fmt::Debug for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Word({self})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_any_case_and_round_trips() {
        assert_eq!(Word::parse(" ŽiVaL ").unwrap().to_string(), "žival");
    }

    #[test]
    fn rejects_foreign_letters_and_empty_input() {
        for text in ["", "  ", "taxi", "wales", "ćevap", "dan-1"] {
            assert_eq!(Word::parse(text), None, "{text}");
        }
    }

    #[test]
    fn orders_by_slovenian_alphabet() {
        assert!(Word::parse("cesta") < Word::parse("čebela"));
        assert!(Word::parse("čebela") < Word::parse("dan"));
    }
}
