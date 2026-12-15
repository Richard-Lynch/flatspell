//! The opening is compiled into both clients. This same parser runs from build.rs.
use crate::dialogue::Line;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Script {
    pub triggers: Triggers,
    pub beats: Vec<Beat>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Triggers {
    pub new_game: bool,
    pub title_replay: bool,
    pub skip_seen: bool,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Beat {
    pub id: String,
    pub line: Line,
    pub shot: Shot,
    pub poses: [Pose; 2],
    pub stage: Stage,
    /// Length of the move into this shot, never a deadline on its text.
    pub ticks: u64,
}

#[derive(Deserialize, Debug, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Shot {
    Bedside,
    Snooze,
    Melt,
    Roll,
    Wish,
    Tiny,
    Duck,
    Ceiling,
    Kitchen,
    Stars,
}

#[derive(Deserialize, Debug, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Pose {
    Idle,
    Wave,
    Look,
    Cheer,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub zoom: f32,
    pub pan: f32,
    pub size: f32,
    pub centres: [f32; 2],
}

impl Stage {
    fn valid(&self) -> bool {
        let [left, right] = self.centres;
        (1.03..=2.5).contains(&self.zoom)
            && (0.0..=480.).contains(&self.pan)
            && (34.0..=144.0).contains(&self.size)
            && left >= self.size * 0.35
            && right <= 480. - self.size * 0.35
            && right - left >= self.size * 0.60
    }
}

fn parse(raw: &str) -> Result<Script, String> {
    let data: Script = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let triggers = &data.triggers;
    if !(triggers.new_game || triggers.title_replay) || (!triggers.new_game && !triggers.skip_seen)
    {
        return Err("Opening has no entry point or an invalid resume rule".into());
    }
    if !(1..=12).contains(&data.beats.len()) {
        return Err("The opening needs one to twelve beats".into());
    }
    for (n, beat) in data.beats.iter().enumerate() {
        if beat.id.is_empty()
            || !beat.id.bytes().all(|c| c.is_ascii_lowercase() || c == b'_')
            || data.beats[..n].iter().any(|b| b.id == beat.id)
            || !(1..=180).contains(&beat.ticks)
            || !beat.stage.valid()
            || !beat.line.valid()
        {
            return Err(format!("Check opening beat {} (id, timing or line)", n + 1));
        }
    }
    Ok(data)
}

pub fn script() -> &'static Script {
    static STORY: OnceLock<Script> = OnceLock::new();
    STORY.get_or_init(|| parse(include_str!("../opening.json")).expect("Invalid opening.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_unplayable_or_ambiguous_shots() {
        let story = include_str!("../opening.json");
        assert!(parse(story).is_ok());
        let valid: serde_json::Value = serde_json::from_str(story).unwrap();
        for (field, value) in [
            ("id", valid["beats"][1]["id"].clone()),
            ("shot", "wardrobe".into()),
            ("poses", serde_json::json!(["dance", "wave"])),
            ("ticks", 0.into()),
            (
                "stage",
                serde_json::json!({"zoom":0,"pan":0,"size":20,"centres":[70,20]}),
            ),
            ("direction", "up".into()),
        ] {
            let mut data = valid.clone();
            data["beats"][0][field] = value;
            assert!(parse(&data.to_string()).is_err(), "{field}");
        }
    }
}
