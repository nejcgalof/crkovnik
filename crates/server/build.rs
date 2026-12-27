//! Pretvori sezname besed v zaporedje številk črk: vsaka črka en bajt, vse
//! besede v datoteki enako dolge in urejene. Strežnik tako po slovarju išče
//! neposredno, brez nalaganja v pomnilnik ob zagonu.

use std::{env, fs, path::Path};

use crkovnik_core::word::Word;

fn main() {
    let out = env::var("OUT_DIR").unwrap();
    for length in 5..=7 {
        let allowed = convert("dovoljene", length, &out);
        for answer in convert("resitve", length, &out) {
            assert!(
                allowed.binary_search(&answer).is_ok(),
                "rešitev »{answer}« ni med dovoljenimi besedami"
            );
        }
    }
}

fn convert(name: &str, length: usize, out: &str) -> Vec<Word> {
    let path = format!("data/{name}-{length}.txt");
    println!("cargo::rerun-if-changed={path}");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut words: Vec<Word> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            Word::parse(line).unwrap_or_else(|| panic!("{path}: neveljavna beseda »{line}«"))
        })
        .collect();
    assert!(!words.is_empty(), "{path} je prazna");
    words.sort();
    words.dedup();
    let mut bytes = Vec::with_capacity(words.len() * length);
    for word in &words {
        assert_eq!(word.len(), length, "{path}: napačna dolžina »{word}«");
        bytes.extend_from_slice(word.letters());
    }
    fs::write(Path::new(out).join(format!("{name}-{length}.bin")), bytes).unwrap();
    words
}
