//! Validated, immutable room data. No JSON or string decoding on the hot path.
use super::{Leg, Limits, Point};
use crate::{ENEMY_HALF_WIDTH, EnemyKind, ROOM_COUNT, Room, navigation};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Action {
    Pursue,
    Pounce,
    Dodge,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Trigger {
    Approach,
    Projectile,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rule {
    pub trigger: Trigger,
    pub action: Action,
    pub priority: u8,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Profile {
    pub kind: EnemyKind,
    pub sight: f32,
    pub leash: f32,
    pub speed: f32,
    pub alert_ticks: u16,
    pub forget_ticks: u16,
    pub recover_ticks: u16,
    pub cooldown: u16,
    pub max_chase: u16,
    pub refresh: u16,
    pub budget: usize,
    pub rise: f32,
    pub span: f32,
    pub drop: f32,
    pub hop: f32,
    pub dodge: f32,
    pub rules: Vec<Rule>,
}

impl Profile {
    fn validate(&self) -> Result<(), String> {
        macro_rules! within {
            ($field:ident,$lo:expr,$hi:expr) => {
                if !($lo..=$hi).contains(&self.$field) {
                    return Err(format!(
                        "{} must be in {}..={}",
                        stringify!($field),
                        $lo,
                        $hi
                    ));
                }
            };
        }
        within!(sight, 24., 360.);
        within!(leash, 24., 480.);
        within!(speed, 12., 210.);
        within!(alert_ticks, 12, 120);
        within!(forget_ticks, 1, 240);
        within!(recover_ticks, 6, 240);
        within!(cooldown, 6, 600);
        within!(max_chase, 12, 600);
        within!(refresh, 4, 90);
        within!(budget, 1, 192);
        within!(rise, 0., 125.);
        within!(span, 0., 220.);
        within!(drop, 0., 160.);
        within!(hop, 4., 96.);
        within!(dodge, 8., 110.);
        let mut used = BTreeSet::new();
        for rule in &self.rules {
            if !used.insert(rule.priority) {
                return Err("rule priorities must be distinct".into());
            }
            match (rule.trigger, rule.action, self.kind) {
                (Trigger::Approach, Action::Pursue, _)
                | (Trigger::Approach, Action::Pounce, EnemyKind::Bunny)
                | (Trigger::Projectile, Action::Dodge, EnemyKind::Moth | EnemyKind::Wisp) => {}
                _ => {
                    return Err(format!(
                        "invalid {:?} response to {:?} for {:?}",
                        rule.action, rule.trigger, self.kind
                    ));
                }
            }
        }
        Ok(())
    }

    fn tuned(&self, tuning: BTreeMap<String, serde_json::Value>) -> Result<Self, String> {
        if tuning.is_empty() {
            return Ok(self.clone());
        }
        let mut values = serde_json::to_value(self).map_err(|e| e.to_string())?;
        for (key, value) in tuning {
            if key == "kind" || values.get(&key).is_none() {
                return Err(format!("invalid tuning key {key}"));
            }
            values[key] = value;
        }
        let profile: Self = serde_json::from_value(values).map_err(|e| e.to_string())?;
        profile.validate()?;
        Ok(profile)
    }
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(super) enum Traversal {
    Loop,
    Reverse,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Node {
    x: f32,
    y: f32,
    #[serde(default)]
    pub wait: u16,
}
impl Node {
    pub fn point(&self) -> Point {
        Point::new(self.x, self.y)
    }
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Path {
    pub mode: Traversal,
    pub speed: f32,
    pub points: Vec<Node>,
}

impl Path {
    pub fn next(&self, i: usize, back: bool) -> (usize, bool) {
        if self.mode == Traversal::Loop {
            return ((i + 1) % self.points.len(), false);
        }
        let back = i + 1 == self.points.len() || (i > 0 && back);
        (if back { i - 1 } else { i + 1 }, back)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    profiles: BTreeMap<String, Profile>,
    rooms: BTreeMap<String, RoomData>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoomData {
    paths: BTreeMap<String, Path>,
    actors: Vec<Assignment>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Assignment {
    spawn: usize,
    profile: String,
    path: String,
    #[serde(default)]
    tuning: BTreeMap<String, serde_json::Value>,
}

pub(super) struct Encounter {
    pub profile: Profile,
    pub path: Path,
    pub limits: Limits,
    name: String,
}

type Library = BTreeMap<String, BTreeMap<usize, Encounter>>;

pub(super) fn get(room: &Room, index: usize) -> Option<&'static Encounter> {
    static DATA: OnceLock<Library> = OnceLock::new();
    DATA.get_or_init(|| {
        compile(include_str!("../../encounters.json")).expect("validated encounter data")
    })
    .get(&room.name)?
    .get(&index)
}

fn compile(text: &str) -> Result<Library, String> {
    let book: Book = serde_json::from_str(text).map_err(|e| format!("encounters.json: {e}"))?;
    for (name, p) in &book.profiles {
        if name.trim().is_empty() {
            return Err("empty profile name".into());
        }
        p.validate().map_err(|e| format!("profile {name}: {e}"))?;
    }
    let rooms: Vec<_> = (0..ROOM_COUNT).map(Room::load).collect();
    let mut library = Library::new();
    for (name, data) in book.rooms {
        let room = rooms
            .iter()
            .find(|r| r.name == name)
            .ok_or_else(|| format!("unknown room {name}"))?;
        let mut spawns = BTreeMap::new();
        let mut unused: BTreeSet<_> = data.paths.keys().collect();
        for actor in data.actors {
            let index = actor.spawn;
            let id = format!("{name} spawn {index} path '{}'", actor.path);
            if spawns.contains_key(&index) {
                return Err(format!("{id}: repeated spawn"));
            }
            let spawn = room
                .enemies
                .get(index)
                .ok_or_else(|| format!("{id}: no such spawn"))?;
            let profile = book
                .profiles
                .get(&actor.profile)
                .ok_or_else(|| format!("{id}: unknown profile {}", actor.profile))?
                .tuned(actor.tuning)
                .map_err(|e| format!("{id} tuning: {e}"))?;
            if profile.kind != spawn.kind {
                return Err(format!("{id}: expected {:?}", spawn.kind));
            }
            let limits = Limits {
                left: (spawn.x - profile.leash).max(ENEMY_HALF_WIDTH),
                right: (spawn.x + profile.leash).min(room.width - ENEMY_HALF_WIDTH),
                rise: profile.rise,
                span: profile.span,
                drop: profile.drop,
                budget: profile.budget,
            };
            let path = data
                .paths
                .get(&actor.path)
                .ok_or_else(|| format!("{id}: missing path"))?
                .clone();
            if !unused.remove(&actor.path) || actor.path.trim().is_empty() {
                return Err(format!("{id}: repeated or blank path name"));
            }
            let route = Encounter {
                profile,
                limits,
                path,
                name: actor.path,
            };
            route
                .validate(room, Point::new(spawn.x, spawn.y))
                .map_err(|e| format!("{id}: {e}"))?;
            spawns.insert(index, route);
        }
        if let Some(path) = unused.first() {
            return Err(format!("{name}: unassigned path {path}"));
        }
        library.insert(name, spawns);
    }
    Ok(library)
}

impl Encounter {
    fn validate(&self, room: &Room, spawn: Point) -> Result<(), String> {
        let points = &self.path.points;
        if !(2..=32).contains(&points.len()) {
            return Err("expected 2 to 32 points".into());
        }
        if !(8.0..=144.0).contains(&self.path.speed) {
            return Err("speed must be in 8..=144".into());
        }
        if points[0].point() != spawn {
            return Err(format!(
                "point 1 must start at spawn ({}, {})",
                spawn.x, spawn.y
            ));
        }
        for (i, node) in points.iter().enumerate() {
            let at = node.point();
            if node.wait > 600 {
                return Err(format!("point {}: wait must be 0..=600 ticks", i + 1));
            }
            if !navigation::valid(room, self.profile.kind, self.limits, at) {
                return Err(format!(
                    "point {} ({}, {}) is outside the room/leash, unsupported, or obstructed",
                    i + 1,
                    at.x,
                    at.y
                ));
            }
        }
        self.walk(room, |_, _, _| {})
    }

    /// Includes the loop closure or all reverse legs. A drop need not be reversible.
    fn walk(
        &self,
        room: &Room,
        mut visit: impl FnMut(Point, u16, Option<Leg>),
    ) -> Result<(), String> {
        let mut index = 0;
        let mut reverse = false;
        loop {
            let node = &self.path.points[index];
            let mut at = node.point();
            visit(at, node.wait, None);
            let (next, back) = self.path.next(index, reverse);
            let goal = self.path.points[next].point();
            let label = || {
                format!(
                    "point {} to {} ({}, {})",
                    index + 1,
                    next + 1,
                    goal.x,
                    goal.y
                )
            };
            if at == goal {
                return Err(format!("{}: duplicate consecutive point", label()));
            }
            let mut visited = Vec::new();
            while at != goal {
                if visited.len() >= 128 || visited.contains(&at) {
                    return Err(format!("{}: route cycles", label()));
                }
                visited.push(at);
                let Some(leg) = navigation::plan(room, self.profile.kind, self.limits, at, goal)
                else {
                    return Err(format!(
                        "{}: unreachable with this jump, clearance and budget ({})",
                        label(),
                        self.limits.budget
                    ));
                };
                visit(at, leg.duration(self.path.speed), Some(leg));
                at = leg.to;
            }
            if next == 0 {
                break;
            }
            index = next;
            reverse = back;
        }
        Ok(())
    }
}

/// Check a candidate encounter file against the game's collision geometry.
pub fn validate(text: &str) -> Result<usize, String> {
    Ok(compile(text)?.values().map(BTreeMap::len).sum())
}

/// Bake one complete patrol cycle per assignment for the offline editor.
pub fn preview(text: &str) -> Result<String, String> {
    let book = compile(text)?;
    let mut all = BTreeMap::new();
    for room in (0..ROOM_COUNT).map(Room::load) {
        let Some(entries) = book.get(&room.name) else {
            continue;
        };
        let mut paths = BTreeMap::new();
        for e in entries.values() {
            let mut frames = Vec::new();
            e.walk(&room, |at, ticks, step| {
                if frames.is_empty() {
                    frames.push([at.x, at.y]);
                }
                for t in 1..=ticks {
                    let p = step.map_or(at, |leg| leg.at(f32::from(t) / f32::from(ticks)));
                    frames.push([p.x, p.y]);
                }
            })?;
            paths.insert(&e.name, frames);
        }
        all.insert(room.name, paths);
    }
    serde_json::to_string(&all).map_err(|e| e.to_string())
}
