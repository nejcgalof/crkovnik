//! Pretvori sezname besed v zaporedje številk črk: vsaka črka en bajt, vse
//! besede v datoteki enako dolge in urejene. Strežnik tako po slovarju išče
//! neposredno, brez nalaganja v pomnilnik ob zagonu.

use std::{env, fs, path::Path};

use crkovnik_core::word::Word;

fn main() {
    let out = env::var("OUT_DIR").unwrap();
    for length in 5..=7 {
        let allowed = write("dovoljene", length, &out, read("dovoljene", length));
        let answers = read("resitve", length)
            .into_iter()
            .map(|line| {
                let (word, explanation) = line.split_once(": ").unwrap_or_default();
                assert!(!explanation.is_empty(), "rešitev »{line}« nima razlage");
                word.to_owned()
            })
            .collect();
        for answer in write("resitve", length, &out, answers) {
            assert!(
                allowed.binary_search(&answer).is_ok(),
                "rešitev »{answer}« ni med dovoljenimi besedami"
            );
        }
    }
}

fn read(name: &str, length: usize) -> Vec<String> {
    let path = format!("data/{name}-{length}.txt");
    println!("cargo::rerun-if-changed={path}");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

fn write(name: &str, length: usize, out: &str, lines: Vec<String>) -> Vec<Word> {
    let mut words: Vec<Word> = lines
        .iter()
        .map(|line| Word::parse(line).unwrap_or_else(|| panic!("neveljavna beseda »{line}«")))
        .collect();
    assert!(!words.is_empty(), "{name}-{length} je prazna");
    words.sort();
    words.dedup();
    let mut bytes = Vec::with_capacity(words.len() * length);
    for word in &words {
        assert_eq!(word.len(), length, "{name}: napačna dolžina »{word}«");
        bytes.extend_from_slice(word.letters());
    }
    fs::write(Path::new(out).join(format!("{name}-{length}.bin")), bytes).unwrap();
    words
}
