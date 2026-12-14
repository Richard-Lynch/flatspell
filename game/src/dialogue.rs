//! Dialogue is authored as short turns with intentional line breaks. Both
//! clients and the build script read exactly the same script.
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub speaker: String,
    pub text: Vec<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Conversation {
    pub room: String,
    #[serde(default)]
    pub buddy: bool,
    pub lines: Vec<Line>,
}

impl Line {
    pub fn valid(&self) -> bool {
        !self.speaker.is_empty()
            && (1..=2).contains(&self.text.len())
            && self.text.iter().all(|s| {
                s.trim() == s
                    && !s.is_empty()
                    && s.chars().count() <= 45
                    && !s.chars().any(char::is_control)
            })
    }
}

fn parse(raw: &str) -> Result<Vec<Conversation>, String> {
    let scenes: Vec<Conversation> = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    for (index, scene) in scenes.iter().enumerate() {
        let room = &scene.room;
        if room.is_empty()
            || scenes[..index]
                .iter()
                .any(|s| s.room == *room && s.buddy == scene.buddy)
        {
            return Err(format!(
                "Missing or duplicate conversation for {room} (buddy={})",
                scene.buddy
            ));
        }
        if !(1..=12).contains(&scene.lines.len()) {
            return Err(format!("{room} needs one to twelve turns"));
        }
        for (turn, line) in scene.lines.iter().enumerate() {
            if !line.valid() {
                return Err(format!(
                    "{room} turn {} needs a speaker and one or two short rows",
                    turn + 1
                ));
            }
        }
    }
    Ok(scenes)
}

pub fn catalogue() -> &'static [Conversation] {
    static SCRIPT: OnceLock<Vec<Conversation>> = OnceLock::new();
    SCRIPT.get_or_init(|| parse(include_str!("../dialogue.json")).expect("Invalid dialogue.json"))
}

pub fn lines(room: &str, buddy: bool) -> &'static [Line] {
    &catalogue()
        .iter()
        .filter(|s| s.room == room && (!s.buddy || buddy))
        .max_by_key(|s| s.buddy)
        .unwrap_or_else(|| panic!("Missing conversation for {room}"))
        .lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_scripts_fail_before_rendering() {
        let good = r#"{"room":"Kitchen","lines":[{"speaker":"Richie","text":["Ready?"]}]}"#;
        assert!(parse(&format!("[{good}]")).is_ok());
        assert!(parse(&format!("[{good},{good}]")).is_err());
        for bad in ["", " padded", "literal\\nbreak", &"x".repeat(46)] {
            assert!(parse(&format!("[{good}]").replace("Ready?", bad)).is_err());
        }
        assert!(parse(&format!("[{good}]").replace("Ready?", r#"A","B","C"#)).is_err());
    }

    #[test]
    fn buddy_changes_the_sofa_story_only_after_joining() {
        assert_ne!(
            lines("Lounge", false)[0].text,
            lines("Lounge", true)[0].text
        );
        assert_eq!(
            lines("Kitchen", true)[0].text,
            lines("Kitchen", false)[0].text
        );
    }
}
