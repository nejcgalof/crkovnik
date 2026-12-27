//! Zapiski ob izdaji iz `CHANGELOG.md`.

/// Verzija oblike `1.2.3`; urejenost je številska, zato je 0.10.0 za 0.9.0.
pub type Version = (u32, u32, u32);

pub struct Release {
    pub title: String,
    pub changes: Vec<String>,
}

pub fn parse_version(text: &str) -> Option<Version> {
    let mut parts = text.trim().split('.').map(str::parse);
    let version = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    parts.next().is_none().then_some(version)
}

/// Prebere poglavja `## …` in njihove alineje. Vrstica z zamikom nadaljuje
/// prejšnjo alinejo.
pub fn releases(changelog: &str) -> Vec<Release> {
    let mut releases: Vec<Release> = Vec::new();
    for line in changelog.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            releases.push(Release {
                title: title.to_owned(),
                changes: Vec::new(),
            });
        } else if let Some(release) = releases.last_mut() {
            if let Some(change) = line.strip_prefix("- ") {
                release.changes.push(change.to_owned());
            } else if let (true, Some(change)) =
                (line.starts_with("  "), release.changes.last_mut())
            {
                change.push(' ');
                change.push_str(line.trim());
            }
        }
    }
    releases
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_wrapped_items() {
        let all = releases(
            "# Naslov\n\nUvod.\n\n## 0.2.0\n\n- prva\n  dolga\n- druga\n\n## 0.1.0\n- stara\n",
        );
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].title, "0.2.0");
        assert_eq!(all[0].changes, ["prva dolga", "druga"]);
    }

    #[test]
    fn versions_compare_by_number() {
        assert!(parse_version("0.10.0") > parse_version("0.9.9"));
        assert_eq!(parse_version("1.2.3"), Some((1, 2, 3)));
        for text in ["", "1.2", "1.2.3.4", "1.2.x"] {
            assert_eq!(parse_version(text), None, "{text}");
        }
    }
}
