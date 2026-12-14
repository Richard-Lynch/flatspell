//! The build script and the negative tests share exactly the same checks.
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Atlas {
    pub version: u8,
    pub tick_hz: u32,
    pub sheets: Vec<Sheet>,
    pub actors: Vec<Actor>,
    pub props: Vec<String>,
    pub scenes: Vec<String>,
    pub panels: Vec<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sheet {
    pub file: String,
    pub size: [u32; 2],
    pub frames: Vec<Frame>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    pub name: String,
    pub rect: [u32; 4],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Actor {
    pub id: String,
    pub name: String,
    pub role: Role,
    pub clips: Vec<Clip>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Player,
    Enemy,
    Friend,
    Effect,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    pub name: String,
    pub ticks: Vec<u16>,
    pub looping: bool,
    pub frames: Vec<String>,
}

pub type Regions<'a> = BTreeMap<&'a str, (usize, [u32; 4])>;

fn valid_id(name: &str) -> bool {
    name.starts_with(|ch: char| ch.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn png_size(path: &Path) -> Result<[u32; 2], String> {
    use std::io::Read;
    let mut header = [0; 24];
    fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut header))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if &header[..16] != b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR" {
        return Err(format!("Invalid PNG header in {}", path.display()));
    }
    Ok([
        u32::from_be_bytes(header[16..20].try_into().unwrap()),
        u32::from_be_bytes(header[20..24].try_into().unwrap()),
    ])
}

impl Atlas {
    pub fn validate(&self, root: &Path) -> Result<Regions<'_>, String> {
        if self.version != 1 {
            return Err(format!("Unknown atlas version {}", self.version));
        }
        if self.tick_hz != 60 {
            return Err("The animation clock must use 60 ticks per second".into());
        }
        if self.scenes.is_empty() {
            return Err("Include at least one scene".into());
        }
        let mut files = BTreeSet::new();
        let mut regions = Regions::new();
        for (page, sheet) in self.sheets.iter().enumerate() {
            let file = &sheet.file;
            if !file.strip_suffix(".png").is_some_and(valid_id)
                || !files.insert(file.clone())
                || sheet.frames.is_empty()
            {
                return Err(format!("Invalid, repeated or empty sheet {file}"));
            }
            let [width, height] = png_size(&root.join(file))?;
            if sheet.size != [width, height] {
                return Err(format!(
                    "{file} is {width}x{height}, expected {:?}",
                    sheet.size
                ));
            }
            for (i, frame) in sheet.frames.iter().enumerate() {
                let name = &frame.name;
                if !valid_id(name) || regions.insert(name, (page, frame.rect)).is_some() {
                    return Err(format!("Invalid or duplicate frame {name}"));
                }
                let [x, y, w, h] = frame.rect;
                if w < 2
                    || h < 2
                    || x.checked_add(w).is_none_or(|end| end > width)
                    || y.checked_add(h).is_none_or(|end| end > height)
                {
                    return Err(format!("{name} lies outside {file} or has no usable area"));
                }
                for other in &sheet.frames[..i] {
                    let [a, b, c, d] = other.rect;
                    if x < a + c && a < x + w && y < b + d && b < y + h {
                        return Err(format!("{name} overlaps {} on {file}", other.name));
                    }
                }
            }
        }
        let mut users = BTreeSet::new();
        let mut used = BTreeSet::new();
        let mut players = Vec::new();
        for actor in &self.actors {
            if !valid_id(&actor.id)
                || actor.name.trim().is_empty()
                || !users.insert(&actor.id)
                || actor.clips.is_empty()
            {
                return Err(format!("Invalid actor {}", actor.id));
            }
            if matches!(actor.id.as_str(), "actor" | "prop") {
                return Err(format!("Reserved actor id {}", actor.id));
            }
            let mut names = BTreeSet::new();
            for clip in &actor.clips {
                let name = &clip.name;
                if !valid_id(name) || !names.insert(name) {
                    return Err(format!(
                        "Invalid or duplicate action {name} on {}",
                        actor.id
                    ));
                }
                if clip.frames.is_empty()
                    || clip.ticks.len() != clip.frames.len()
                    || clip.ticks.contains(&0)
                {
                    return Err(format!("Invalid timing on {} {name}", actor.id));
                }
                if actor.role == Role::Player
                    && matches!(name.as_str(), "run" | "idle" | "cling")
                    && !clip.looping
                {
                    return Err(format!("{} {name} needs a loop", actor.id));
                }
                for key in &clip.frames {
                    if !regions.contains_key(key.as_str()) {
                        return Err(format!("Missing frame {key} in {} {name}", actor.id));
                    }
                    used.insert(key.as_str());
                }
            }
            if actor.role == Role::Player {
                players.push(names);
            }
        }
        if players.len() != 2 || players[0] != players[1] {
            return Err("Both players must define matching actions".into());
        }
        for key in &self.props {
            if !regions.contains_key(key.as_str()) || !used.insert(key.as_str()) {
                return Err(format!("Missing or reused prop {key}"));
            }
        }
        // These surfaces are all part of one mesh with a shared material.
        let mut material = None;
        for key in [
            "floor", "books", "box", "cushion", "table", "shelf", "top", "side",
        ] {
            let page = regions
                .get(key)
                .ok_or_else(|| format!("Missing mesh tile {key}"))?
                .0;
            if !self.props.iter().any(|p| p == key)
                || material.replace(page).is_some_and(|p| p != page)
            {
                return Err(format!("Mesh prop {key} must use the floor material"));
            }
        }
        if let Some(key) = regions.keys().find(|key| !used.contains(**key)) {
            return Err(format!("Unreferenced frame {key}"));
        }
        if self.scenes.len() != self.panels.len() {
            return Err("Missing scene panels".into());
        }
        for (scene, panels) in self.scenes.iter().zip(&self.panels) {
            if panels.first() != Some(scene) {
                return Err(format!("Missing first panel for {scene}"));
            }
            for panel in panels {
                let file = format!("{panel}.png");
                if !valid_id(panel) || !files.insert(file.clone()) {
                    return Err(format!("Invalid scene panel {panel}"));
                }
                if png_size(&root.join(file))? != [1440, 405] {
                    return Err(format!("Panel {panel} must be 1440 by 405"));
                }
            }
        }
        Ok(regions)
    }
}
