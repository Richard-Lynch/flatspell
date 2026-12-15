//! Room decorations observe the fixed simulation. They never change it.
//! One catalogue is shared by the desktop and WebAssembly builds.
use crate::{Game, GameEvent, PLAYER_WIDTH, PlatformKind, Room, SHOT_RADIUS};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Page,
    Duck,
    Sprout,
    Sprig,
    Leaf,
    Firefly,
}

impl Kind {
    fn airborne(self) -> bool {
        matches!(self, Self::Leaf | Self::Firefly)
    }

    pub fn responsive(self) -> bool {
        matches!(self, Self::Duck | Self::Page)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Style {
    size: f32,
    count: u8,
    spacing: f32,
    stagger: u16,
    #[serde(default)]
    period: u16,
    #[serde(default)]
    visible: u16,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    kind: Kind,
    x: f32,
    count: Option<u8>,
    support: Option<PlatformKind>,
    altitude: Option<f32>,
    #[serde(default)]
    start: u16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stage {
    roster: BTreeMap<Kind, Style>,
    rooms: BTreeMap<String, Vec<Group>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalogue {
    stages: BTreeMap<String, Stage>,
}

fn catalogue() -> &'static Catalogue {
    static DATA: OnceLock<Catalogue> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../visitors.json")).expect("Invalid visitors.json")
    })
}

pub const BOB_TICKS: u64 = 31;
pub const SCATTER_TICKS: u64 = 36;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pose {
    Rest,
    Bob { age: u64 },
    Scatter { age: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visitor {
    pub kind: Kind,
    pub x: f32,
    pub base: f32,
    pub size: f32,
    style: Style,
    arrival: u64,
    phase: u16,
    triggered: Option<u64>,
    touching: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    pub pose: Pose,
    pub alpha: f32,
    pub cycle: f32,
    pub clock: u64,
}

impl Visitor {
    pub fn at(&self, tick: u64) -> Option<Appearance> {
        let age = tick.checked_sub(self.arrival)?;
        let mut pose = Pose::Rest;
        if let Some(age) = self.triggered.and_then(|t| tick.checked_sub(t)) {
            match self.kind {
                Kind::Page if age >= SCATTER_TICKS => return None,
                Kind::Page => pose = Pose::Scatter { age },
                Kind::Duck if age < BOB_TICKS => pose = Pose::Bob { age },
                _ => (),
            }
        }
        let (alpha, cycle) = if self.style.period != 0 {
            let phase = age % u64::from(self.style.period);
            let visible = u64::from(self.style.visible);
            if phase >= visible {
                return None;
            }
            let ramp = phase.min(visible - phase) as f32 / 32.;
            (ramp.min(1.), phase as f32 / visible as f32)
        } else if self.arrival > 0 {
            ((age as f32 / 16.).min(1.), 0.)
        } else {
            (1., 0.)
        };
        Some(Appearance {
            pose,
            alpha,
            cycle,
            clock: age.wrapping_add(u64::from(self.phase)),
        })
    }

    fn react(&mut self, g: &Game) -> Option<GameEvent> {
        if !self.kind.responsive() || g.tick < self.arrival {
            return None;
        }
        let p = g.player;
        let (w, h) = (self.size * 0.38, self.size * 0.35);
        let near = |x: f32, y: f32, hw: f32, hh: f32| {
            (x - self.x).abs() < w + hw && (y - self.base - h).abs() < h + hh
        };
        let contact = (self.kind == Kind::Duck
            && near(
                p.x,
                p.y + p.height() * 0.5,
                PLAYER_WIDTH * 0.5,
                p.height() * 0.5,
            ))
            || p.strike_bounds()
                .is_some_and(|(x, y, a, b)| near(x, y, a, b))
            || g.projectiles
                .iter()
                .any(|q| near(q.x, q.y, SHOT_RADIUS, SHOT_RADIUS));
        // A lingering strike or standing on the duck is a single contact.
        let entered = contact && !self.touching;
        self.touching = contact;
        if !entered
            || !matches!(
                self.at(g.tick),
                Some(Appearance {
                    pose: Pose::Rest,
                    ..
                })
            )
        {
            return None;
        }
        self.triggered = Some(g.tick);
        Some(if self.kind == Kind::Duck {
            GameEvent::Squeak
        } else {
            GameEvent::Flutter
        })
    }
}

#[derive(Default, Debug, PartialEq, Clone)]
pub struct Visitors {
    pub actors: Vec<Visitor>,
}

impl Visitors {
    pub fn in_room(room: &Room) -> Self {
        let data = catalogue();
        let index = crate::ROOM_KEYS
            .iter()
            .position(|key| *key == room.name)
            .expect("Room absent from stages.json");
        let stage = &data.stages[crate::level::STAGE_IDS[crate::Location::at(index).stage]];
        stage
            .arrange(room)
            .unwrap_or_else(|e| panic!("visitors.json ({}): {e}", room.name))
    }

    pub fn advance(&mut self, game: &Game, mut emit: impl FnMut(GameEvent)) {
        for v in &mut self.actors {
            if let Some(cue) = v.react(game) {
                emit(cue);
            }
        }
    }
}

impl Stage {
    fn arrange(&self, room: &Room) -> Result<Visitors, String> {
        let groups = self.rooms.get(&room.name).ok_or("Missing room")?;
        let mut actors = Vec::new();
        for group in groups {
            let kind = group.kind;
            let style = *self
                .roster
                .get(&kind)
                .ok_or_else(|| format!("Missing {kind:?}"))?;
            let count = group.count.unwrap_or(style.count);
            if !(1..=3).contains(&count)
                || !(1..=3).contains(&style.count)
                || !(8.0..=26.).contains(&style.size)
                || style.spacing < style.size * 0.85
                || kind.airborne() != group.altitude.is_some()
                || group.altitude.is_some() && group.support.is_some()
                || if kind.airborne() {
                    style.visible < 64 || style.period < style.visible
                } else {
                    style.period != 0 || style.visible != 0
                }
            {
                return Err(format!("Invalid visitor group {group:?}"));
            }
            for i in 0..count {
                let x = group.x + style.spacing * f32::from(i);
                let half = style.size * 0.44;
                let base = if let Some(height) = group.altitude {
                    if !(116.0..=205.).contains(&height) {
                        return Err(format!("Outside playfield at {x}"));
                    }
                    height
                } else if let Some(surface) = group.support {
                    room.platforms
                        .iter()
                        .find(|p| {
                            p.kind == surface
                                && p.kind != PlatformKind::Spring
                                && x - half >= p.x
                                && x + half <= p.x + p.w
                        })
                        .ok_or_else(|| format!("Missing {surface:?} below {kind:?} at {x}"))?
                        .top()
                } else {
                    room.floor
                };
                if !(half..=room.width - half).contains(&x)
                    || room.platforms.iter().any(|p| {
                        !kind.airborne()
                            && p.top() > base
                            && p.y < base + style.size
                            && x + half > p.x
                            && x - half < p.x + p.w
                    })
                    || room.hazards.iter().any(|h| {
                        base < h.y + h.h
                            && base + style.size > h.y
                            && x + half + 6. > h.x
                            && x - half - 6. < h.x + h.w
                    })
                {
                    return Err(format!("Blocked {kind:?} at {x}"));
                }
                actors.push(Visitor {
                    kind,
                    x,
                    base,
                    size: style.size * [1., 0.85, 0.94][usize::from(i)],
                    style,
                    arrival: u64::from(group.start) + u64::from(i) * u64::from(style.stagger),
                    phase: (x as u16).wrapping_mul(17) % 293,
                    triggered: None,
                    touching: false,
                });
            }
        }
        Ok(Visitors { actors })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PickupKind, ROOMS_PER_STAGE};
    use std::collections::BTreeSet;

    #[test]
    fn all_stage_rosters_have_staggered_arrivals_and_clear_surfaces() {
        let data = catalogue();
        assert_eq!(data.stages.len(), crate::level::STAGE_IDS.len());
        for (s, id) in crate::level::STAGE_IDS.iter().enumerate() {
            let stage = &data.stages[*id];
            let mut sizes = BTreeSet::new();
            let mut used = BTreeSet::new();
            let mut combinations = BTreeSet::new();
            assert_eq!(stage.rooms.len(), ROOMS_PER_STAGE);
            for i in 0..ROOMS_PER_STAGE {
                let room = Room::load(s * ROOMS_PER_STAGE + i);
                let batch = stage.arrange(&room).unwrap();
                assert_eq!(batch, stage.arrange(&room).unwrap());
                let mut mix = BTreeSet::new();
                let mut rest = batch.actors.as_slice();
                for group in &stage.rooms[&room.name] {
                    let style = stage.roster[&group.kind];
                    let count = group.count.unwrap_or(style.count);
                    sizes.insert(count);
                    used.insert(group.kind);
                    mix.insert(group.kind);
                    let (cluster, next) = rest.split_at(usize::from(count));
                    rest = next;
                    for pair in cluster.windows(2) {
                        let [a, b] = pair else { unreachable!() };
                        assert!(a.arrival < b.arrival && b.at(a.arrival).is_none());
                        assert_eq!(b.arrival - a.arrival, u64::from(style.stagger));
                        assert_eq!(b.x - a.x, style.spacing);
                    }
                    for v in cluster {
                        assert_eq!(v.at(v.arrival + 32).unwrap().alpha, 1.);
                        if v.kind.airborne() {
                            assert!(v.at(v.arrival + u64::from(style.visible)).is_none());
                            assert_eq!(
                                v.at(v.arrival + u64::from(style.period) + 32)
                                    .unwrap()
                                    .alpha,
                                1.
                            );
                            continue;
                        }
                        // The sketch can flex. Its base must remain on the playable plane.
                        if let Some(kind) = group.support {
                            assert!(room.platforms.iter().any(|p| {
                                p.kind == kind
                                    && p.top() == v.base
                                    && v.x - v.size * 0.44 >= p.x
                                    && v.x + v.size * 0.44 <= p.x + p.w
                            }));
                        } else {
                            assert_eq!(v.base, room.floor);
                        }
                        assert!(
                            v.kind != Kind::Sprig || group.support.is_some(),
                            "Sprigs should be potted on furniture"
                        );
                    }
                }
                assert!(rest.is_empty());
                combinations.insert(mix);
                for v in batch.actors.iter().filter(|v| !v.kind.airborne()) {
                    let x = v.x;
                    assert!((x - room.spawn).abs() > 22. && (x - room.exit).abs() > 28.);
                    for enemy in &room.enemies {
                        assert!(
                            (x - enemy.x).abs() > enemy.range + 18.
                                || enemy.y > v.base + v.size
                                || enemy.y + 45. < v.base,
                            "{} {v:?} in patrol {enemy:?}",
                            room.name
                        );
                    }
                    for item in &room.pickups {
                        let gap = if item.kind == PickupKind::Nug {
                            12.
                        } else {
                            23.
                        };
                        assert!(
                            (item.x - x).abs() >= gap || (item.y - v.base - 9.).abs() >= 18.,
                            "{} {v:?} overlaps {item:?}",
                            room.name
                        );
                    }
                }
                let windows = (0..room.width as i32 - 480)
                    .step_by(32)
                    .map(|left| {
                        batch
                            .actors
                            .iter()
                            .filter(|v| (left as f32..left as f32 + 480.).contains(&v.x))
                            .count()
                    })
                    .collect::<Vec<_>>();
                assert!(windows.contains(&0), "{} has no quiet stretch", room.name);
                assert!(windows.iter().all(|&n| n <= 3), "{} too crowded", room.name);
            }
            assert_eq!(used, stage.roster.keys().copied().collect());
            assert_eq!(sizes, [1, 2, 3].into());
            assert_eq!(combinations.len(), ROOMS_PER_STAGE);
        }
    }

    #[test]
    fn reject_misspellings_unsafe_anchors_and_broken_timing() {
        let raw = include_str!("../visitors.json");
        assert!(
            serde_json::from_str::<Catalogue>(&raw.replacen("stagger", "staggger", 1)).is_err()
        );
        let mut data: Catalogue = serde_json::from_str(raw).unwrap();
        let stage = data.stages.get_mut(crate::level::STAGE_IDS[0]).unwrap();
        let room = Room::load(0);
        let group = stage.rooms.get_mut(&room.name).unwrap();
        group.truncate(1);
        let item = &mut group[0];
        item.x = room.hazards[0].x + 1.;
        assert!(stage.arrange(&room).is_err());
        let first = |s: &mut Stage, x, support, count, altitude, kind| {
            s.rooms.get_mut(&room.name).unwrap()[0] = Group {
                kind,
                x,
                support,
                count,
                altitude,
                start: 0,
            };
            assert!(s.arrange(&room).is_err());
        };
        first(stage, 3., None, None, None, Kind::Duck);
        first(
            stage,
            105.,
            Some(PlatformKind::Table),
            None,
            None,
            Kind::Page,
        );
        first(stage, 105., None, Some(4), None, Kind::Page);
        first(stage, 105., None, None, Some(120.), Kind::Page);
        first(stage, 105., None, None, None, Kind::Leaf);
        stage.roster.get_mut(&Kind::Leaf).unwrap().visible = 30;
        first(stage, 105., None, None, Some(120.), Kind::Leaf);
        stage.roster.remove(&Kind::Page);
        first(stage, 105., None, None, None, Kind::Page);
    }
}
