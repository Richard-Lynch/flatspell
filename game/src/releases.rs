//! The catalogue is shared by both clients and checked in build.rs.
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub version: String,
    pub title: String,
    pub lines: Vec<String>,
}

impl Release {
    pub fn label(&self, index: usize) -> String {
        format!("v{}  ·  Release {}", self.version, index + 1)
    }
}

fn parse(text: &str, package: &str) -> Result<Vec<Release>, String> {
    let entries: Vec<Release> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let short = |s: &str, width| {
        !s.is_empty()
            && s.trim() == s
            && !s.chars().any(char::is_control)
            && s.chars().count() <= width
    };
    let mut previous = [0u16; 3];
    for (index, item) in entries.iter().enumerate() {
        let label = item.label(index);
        let fields = item.version.split('.').collect::<Vec<_>>();
        if !(fields.len() == 3
            && fields
                .iter()
                .all(|s| s.parse::<u16>().is_ok_and(|n| n.to_string() == *s)))
            || !short(&item.version, 10)
        {
            return Err(format!("{label} needs a numeric major.minor.patch version"));
        }
        let parts = std::array::from_fn(|i| fields[i].parse::<u16>().unwrap());
        // The playable build, stable menu and Q swap all shipped as 0.1.0.
        let original = index < 3 && item.version == "0.1.0";
        if parts < previous || (index > 0 && parts == previous && !original) {
            return Err(format!("{label} needs a version bump"));
        }
        previous = parts;
        if !short(&item.title, 32)
            || !(1..=4).contains(&item.lines.len())
            || item.lines.iter().any(|line| !short(line, 54))
        {
            return Err(format!(
                "{label} needs a short title and one to four lines of up to 54 characters"
            ));
        }
    }
    let last = entries.last().ok_or("No release notes")?;
    if last.version != package {
        return Err(format!("Final release must match Cargo.toml {package}"));
    }
    Ok(entries)
}

pub fn catalogue() -> &'static [Release] {
    static NOTES: OnceLock<Vec<Release>> = OnceLock::new();
    NOTES.get_or_init(|| {
        parse(include_str!("../releases.json"), env!("CARGO_PKG_VERSION"))
            .expect("Invalid game/releases.json")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_history_is_checked_and_distinguishes_older_builds() {
        let releases = catalogue();
        for (i, item) in releases.iter().enumerate() {
            assert_ne!(item.label(i), item.label(i + 1));
        }
        let valid = r#"[{"version":"1.0.1","title":"New","lines":["One line"]}]"#;
        assert!(parse(valid, "1.0.1").is_ok());
        assert!(parse("[]", "1.0.1").is_err());
        assert!(parse(valid, "1.0.0").is_err());
        for replacement in ["", "  ", "two\\nlines", &"w".repeat(55)] {
            assert!(parse(&valid.replace("One line", replacement), "1.0.1").is_err());
        }
        assert!(parse(&valid.replace("1.0.1", "1.x"), "1.x").is_err());
        let repeat = format!("{},{}", &valid[..valid.len() - 1], &valid[1..]);
        assert!(parse(&repeat, "1.0.1").is_err());
        let many = (0..128)
            .map(|i| valid[1..valid.len() - 1].replace("1.0.1", &format!("1.0.{i}")))
            .collect::<Vec<_>>();
        let history = parse(&format!("[{}]", many.join(",")), "1.0.127").unwrap();
        assert!(history[127].label(127).ends_with("Release 128"));
        let earlier = valid.replace("1.0.1", "0.9.0");
        assert!(
            parse(
                &format!("{},{}", &valid[..valid.len() - 1], &earlier[1..]),
                "0.9.0"
            )
            .is_err()
        );
    }
}
