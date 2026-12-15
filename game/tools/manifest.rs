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
    pub version: u32,
    pub tick_hz: u32,
    pub viewport: [u32; 2],
    pub target: [u32; 2],
    pub panel_logical: [u32; 2],
    pub panel_size: [u32; 2],
    pub panel_columns: u32,
    pub profiles: Profiles,
    pub portrait: [f32; 4],
    pub sheets: Vec<Sheet>,
    pub actors: Vec<Actor>,
    pub props: Vec<String>,
    pub scenes: Vec<String>,
    pub panels: Vec<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profiles {
    pub default: String,
    pub full: u32,
    pub lite: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sheet {
    pub file: String,
    pub size: [u32; 2],
    pub logical: [u32; 2],
    pub anchor: [u32; 2],
    pub cell: u32,
    pub padding: u32,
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

pub fn panel_file(name: &str, column: u32) -> String {
    format!("{name}-part-{}.png", u64::from(column) + 1)
}

// Full textures fit 4096. Halving both axes must yield integral lite textures up to 2048.
fn check_texture(name: &str, size: [u32; 2]) -> Result<(), String> {
    if size
        .iter()
        .any(|n| !(2..=4096).contains(n) || !n.is_multiple_of(2))
    {
        return Err(format!(
            "{name} size {size:?} needs even sides from 2 to 4096"
        ));
    }
    Ok(())
}

fn check_png(path: &Path, expected: [u32; 2]) -> Result<(), String> {
    use std::io::Read;
    let mut header = [0; 24];
    fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut header))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if &header[..16] != b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR" {
        return Err(format!("Invalid PNG header in {}", path.display()));
    }
    let actual = [
        u32::from_be_bytes(header[16..20].try_into().unwrap()),
        u32::from_be_bytes(header[20..24].try_into().unwrap()),
    ];
    if actual != expected {
        return Err(format!(
            "{} is {actual:?}, expected {expected:?}",
            path.display()
        ));
    }
    Ok(())
}

impl Sheet {
    fn validate_layout(&self) -> Result<(), String> {
        let file = &self.file;
        check_texture(file, self.size)?;
        let [width, height] = self.size;
        let edge = width.min(height);
        if self.cell < 4 || self.cell > edge || !self.cell.is_multiple_of(2) {
            return Err(format!("{file} needs an even cell between 4 and {edge}"));
        }
        let pad = self.padding;
        if pad < 2 || !pad.is_multiple_of(2) || pad > (edge - self.cell) / 2 {
            return Err(format!(
                "{file} needs room for even padding of at least 2 on all sides"
            ));
        }
        let [u, v] = self.logical;
        let [ax, ay] = self.anchor;
        if ax >= u || ay >= v {
            return Err(format!("{file} anchor {ax},{ay} lies outside {u}x{v}"));
        }
        for (i, frame) in self.frames.iter().enumerate() {
            let name = &frame.name;
            let [x, y, w, h] = frame.rect;
            // Bound extents first, so even malformed u32 coordinates cannot wrap.
            if w > self.cell
                || h > self.cell
                || x < pad
                || y < pad
                || x > width - w - pad
                || y > height - h - pad
            {
                return Err(format!("{name} lies outside {file} or its padded cell"));
            }
            if w < 4 || w != h || frame.rect.iter().any(|n| !n.is_multiple_of(2)) {
                return Err(format!(
                    "{name} needs an even square crop of at least 4px at even coordinates"
                ));
            }
            // Independent crops may be smaller than a cell and need no grid alignment.
            // Include the extruded pixels of both neighbours when checking overlap.
            let gap = 2 * pad;
            for other in &self.frames[..i] {
                let [a, b, c, d] = other.rect;
                if x < a + c + gap && a < x + w + gap && y < b + d + gap && b < y + h + gap {
                    return Err(format!(
                        "{name} overlaps {} including padding on {file}",
                        other.name
                    ));
                }
            }
        }
        Ok(())
    }
}

impl Atlas {
    fn panel_part_size(&self) -> Result<[u32; 2], String> {
        if self.viewport != [480, 270] || self.panel_logical != [960, 270] {
            return Err("Use a 480x270 viewport and 960x270 logical panels".into());
        }
        let [w, h] = self.target;
        if w == 0 || !w.is_multiple_of(480) || h != w / 480 * 270 {
            return Err("The target must be a whole multiple of 480x270".into());
        }
        check_texture("Panel", self.panel_size)?;
        let [width, height] = self.panel_size;
        if [width / 2, height] != self.target {
            return Err("Panel size must cover two side-by-side target viewports".into());
        }
        let columns = self.panel_columns;
        if columns == 0 || !width.is_multiple_of(columns) || !(width / columns).is_multiple_of(2) {
            return Err("Panel columns must divide the panel into equal even widths".into());
        }
        Ok([width / columns, height])
    }

    pub fn validate(&self, root: &Path) -> Result<Regions<'_>, String> {
        if self.version != 2 {
            return Err(format!("Unknown atlas version {}", self.version));
        }
        if self.tick_hz != 60 {
            return Err("The animation clock must use 60 ticks per second".into());
        }
        if self.scenes.is_empty() {
            return Err("Include at least one scene".into());
        }
        let part_size = self.panel_part_size()?;
        if !matches!(self.profiles.default.as_str(), "auto" | "full" | "lite")
            || self.profiles.full != 1
            || self.profiles.lite != 2
        {
            return Err("Use auto, full or lite profiles with divisors full=1 and lite=2".into());
        }
        let [x, y, w, h] = self.portrait;
        if !self.portrait.iter().all(|n| n.is_finite())
            || x < 0.0
            || y < 0.0
            || w <= 0.0
            || w != h
            || x + w > 48.0
            || y + h > 48.0
        {
            return Err(
                "The portrait must be a nonempty square inside the 48x48 player drawing".into(),
            );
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
            sheet.validate_layout()?;
            check_png(&root.join(file), sheet.size)?;
            for frame in &sheet.frames {
                let name = &frame.name;
                if !valid_id(name) || regions.insert(name, (page, frame.rect)).is_some() {
                    return Err(format!("Invalid or duplicate frame {name}"));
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
            let mut anchor = None;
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
                    && matches!(name.as_str(), "run" | "idle" | "cling" | "crouch" | "sneak")
                    && !clip.looping
                {
                    return Err(format!("{} {name} needs a loop", actor.id));
                }
                for key in &clip.frames {
                    let Some(&(page, _)) = regions.get(key.as_str()) else {
                        return Err(format!("Missing frame {key} in {} {name}", actor.id));
                    };
                    let sheet = &self.sheets[page];
                    if sheet.logical != [48, 48] {
                        return Err(format!("{key} needs a 48x48 logical drawing"));
                    }
                    if anchor
                        .replace(sheet.anchor)
                        .is_some_and(|a| a != sheet.anchor)
                    {
                        return Err(format!("Inconsistent anchor for {} at {key}", actor.id));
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
            let Some(&(page, _)) = regions.get(key.as_str()) else {
                return Err(format!("Missing prop {key}"));
            };
            if !used.insert(key.as_str()) {
                return Err(format!("Reused prop {key}"));
            }
            if self.sheets[page].logical != [64, 64] {
                return Err(format!("Prop {key} needs a 64x64 logical drawing"));
            }
        }
        // These surfaces are all part of one mesh with a shared material.
        let mut material = None;
        for key in [
            "floor", "books", "box", "cushion", "table", "shelf", "top", "side", "bookstep",
            "stitch", "handle",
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
                if !valid_id(panel) {
                    return Err(format!("Invalid scene panel {panel}"));
                }
                for column in 0..self.panel_columns {
                    let file = panel_file(panel, column);
                    if !files.insert(file.clone()) {
                        return Err(format!("Invalid scene panel {panel}: repeated file {file}"));
                    }
                    check_png(&root.join(file), part_size)?;
                }
            }
        }
        Ok(regions)
    }
}
