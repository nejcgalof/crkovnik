//! Vzdevki igralcev.

/// Ključ, po katerem je vzdevek enoličen in po katerem ga najdejo drugi:
/// velikost črk, strešice in odvečni presledki niso pomembni.
///
/// Enak izračun za starejše račune je v migraciji `0002` strežnika.
pub fn key(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'č' | 'ć' => 'c',
            'š' => 's',
            'ž' => 'z',
            'đ' => 'd',
            c => c,
        })
        .collect()
}

/// Črke latinice, števke in ločila, ki jih je mogoče brez težav pretipkati.
pub fn is_allowed(name: &str) -> bool {
    name.chars()
        .all(|c| (c.is_alphanumeric() && c <= '\u{24f}') || matches!(c, ' ' | '.' | '-' | '_'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn similar_names_share_a_key() {
        for name in ["Žiga Č", "ziga c", "  ŽIGA   č "] {
            assert_eq!(key(name), "ziga c", "{name}");
        }
        assert_ne!(key("Ana"), key("Ana 2"));
    }

    #[test]
    fn rejects_lookalike_and_hidden_characters() {
        assert!(is_allowed("Špela_92"));
        // Cirilični »а« in presledek brez širine.
        for name in ["Аnа", "Ana\u{200b}", "Ana🙂"] {
            assert!(!is_allowed(name), "{name}");
        }
    }
}
