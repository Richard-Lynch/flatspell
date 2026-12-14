//! Level files are included at compile time, including in the browser build.

use serde::{Deserialize, Serialize};

use crate::{PLAYER_HEIGHT, PLAYER_WIDTH};

include!(concat!(env!("OUT_DIR"), "/levels.rs"));

pub const ROOM_COUNT: usize = ROOMS.len();
pub const STARS_PER_ROOM: usize = 3;
pub const ENEMY_HALF_WIDTH: f32 = 9.0;
pub const PICKUP_RADIUS: f32 = 7.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Room {
    pub name: String,
    pub width: f32,
    pub floor: f32,
    pub spawn: f32,
    pub exit: f32,
    pub buddy: Option<BuddySpawn>,
    pub platforms: Vec<Platform>,
    pub hazards: Vec<Hazard>,
    pub enemies: Vec<EnemySpawn>,
    pub pickups: Vec<Pickup>,
    #[serde(default)]
    pub trails: Vec<NugTrail>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuddySpawn {
    /// Centre of the resting spot at paw height.
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlatformKind {
    Books,
    Box,
    Cushion,
    Table,
    Shelf,
    Spring,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Platform {
    pub kind: PlatformKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// False means a one-way top. True adds sides for sliding and jumping.
    pub solid: bool,
}

impl Platform {
    pub fn top(&self) -> f32 {
        self.y + self.h
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HazardKind {
    Spill,
    Steam,
    Arc,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hazard {
    pub kind: HazardKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EnemyKind {
    Bunny,
    Moth,
    Wisp,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnemySpawn {
    pub kind: EnemyKind,
    /// Centre of the patrol and lowest height of the creature's feet.
    pub x: f32,
    pub y: f32,
    pub range: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PickupKind {
    Star,
    Heart,
    Nug,
    Chest,
    Magnet,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pickup {
    pub kind: PickupKind,
    pub x: f32,
    pub y: f32,
}

/// Evenly spaced x positions with an optional parabolic lift at the midpoint.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NugTrail {
    pub x: f32,
    pub y: f32,
    pub count: u8,
    pub spacing: f32,
    #[serde(default)]
    pub arc: f32,
    #[serde(default)]
    pub rise: f32,
}

impl NugTrail {
    fn points(self) -> impl Iterator<Item = Pickup> {
        (0..self.count).map(move |i| {
            let t = f32::from(i) / f32::from(self.count.saturating_sub(1).max(1));
            Pickup {
                kind: PickupKind::Nug,
                x: self.x + f32::from(i) * self.spacing,
                y: self.y + self.rise * t + self.arc * 4. * t * (1. - t),
            }
        })
    }
}

impl Room {
    pub fn load(index: usize) -> Self {
        let mut room: Self = serde_json::from_str(ROOMS[index])
            .unwrap_or_else(|e| panic!("Room {index} failed to parse: {e}"));
        for trail in &room.trails {
            room.pickups.extend(trail.points());
        }
        room.validate()
            .unwrap_or_else(|e| panic!("{}: {e}", room.name));
        room
    }

    /// Basic content checks. A real input replay tests reachability separately.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty()
            || !self.width.is_finite()
            || self.width < 480.0
            || !(0.0..210.0).contains(&self.floor)
        {
            return Err("Expected a name, width >= 480 and floor in 0..210".into());
        }
        if self.spawn >= self.exit {
            return Err("Place the exit to the right of the spawn".into());
        }
        for x in [self.spawn, self.exit] {
            if !(PLAYER_WIDTH * 0.5..=self.width - PLAYER_WIDTH * 0.5).contains(&x) {
                return Err("Spawn and exit must be inside the room".into());
            }
        }
        let in_bounds = |x: f32, y: f32, w: f32, h: f32| {
            w > 0.0
                && h > 0.0
                && x >= 0.0
                && x + w <= self.width
                && y >= self.floor
                && y + h <= 270.0
        };
        if let Some(buddy) = self.buddy
            && !in_bounds(buddy.x - 23., buddy.y, 46., 35.)
        {
            return Err(format!("Buddy would be outside the room: {buddy:?}"));
        }
        let blocks_door = |left: f32, right: f32, y: f32| {
            y < self.floor + PLAYER_HEIGHT
                && [self.spawn, self.exit]
                    .iter()
                    .any(|x| left < x + PLAYER_WIDTH * 0.5 && right > x - PLAYER_WIDTH * 0.5)
        };
        for p in &self.platforms {
            if !in_bounds(p.x, p.y, p.w, p.h)
                || p.top() + PLAYER_HEIGHT > 270.0
                || (p.solid && (p.y != self.floor || blocks_door(p.x, p.x + p.w, p.y)))
            {
                return Err(format!(
                    "Invalid platform {p:?}. Solids must sit on the floor and clear both doors."
                ));
            }
        }
        for h in &self.hazards {
            if !in_bounds(h.x, h.y, h.w, h.h) || blocks_door(h.x, h.x + h.w, h.y) {
                return Err(format!("Hazard out of bounds or at a door: {h:?}"));
            }
        }
        for e in &self.enemies {
            let extent = e.range + ENEMY_HALF_WIDTH;
            if e.range <= 0.0
                || !in_bounds(
                    e.x - extent,
                    e.y,
                    extent * 2.0,
                    if e.kind == EnemyKind::Wisp { 60. } else { 36. },
                )
                || blocks_door(e.x - extent, e.x + extent, e.y)
            {
                return Err(format!("Invalid enemy patrol: {e:?}"));
            }
        }
        for line in &self.trails {
            if line.count < 2 || line.spacing < 11. {
                return Err(format!("Invalid nug trail: {line:?}"));
            }
        }
        for item in &self.pickups {
            let r = PICKUP_RADIUS;
            if !in_bounds(item.x - r, item.y - r, 2.0 * r, 2.0 * r)
                || self
                    .platforms
                    .iter()
                    .any(|p| p.solid && item.x > p.x && item.x < p.x + p.w && item.y < p.top())
            {
                return Err(format!("Pickup out of bounds or inside a solid: {item:?}"));
            }
        }
        if self
            .pickups
            .iter()
            .filter(|p| p.kind == PickupKind::Star)
            .count()
            != STARS_PER_ROOM
        {
            return Err(format!("A room needs exactly {STARS_PER_ROOM} stars"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_shipped_rooms_validate() {
        for i in 0..ROOM_COUNT {
            Room::load(i);
        }
    }

    #[test]
    fn invalid_layouts_fail_before_play() {
        let room = Room::load(0);
        let mut missing_stars = room.clone();
        missing_stars.pickups.clear();
        assert!(missing_stars.validate().is_err());
        let mut bad_size = room.clone();
        bad_size.platforms[0].w = -10.0;
        assert!(bad_size.validate().is_err());
        let mut unsafe_spawn = room.clone();
        unsafe_spawn.hazards[0].x = room.spawn;
        assert!(unsafe_spawn.validate().is_err());
        let mut out_of_bounds = room.clone();
        out_of_bounds.enemies[0].range = room.width;
        assert!(out_of_bounds.validate().is_err());
        let mut bad_perch = room;
        bad_perch.buddy = Some(BuddySpawn { x: 5., y: 100. });
        assert!(bad_perch.validate().is_err());
    }

    #[test]
    fn misspelled_level_data_is_never_silently_ignored() {
        let typo = r#"{"kind":"bunny","x":240,"y":36,"range":30,"speed":99}"#;
        assert!(serde_json::from_str::<EnemySpawn>(typo).is_err());
        assert!(serde_json::from_str::<PlatformKind>(r#""shelves""#).is_err());
    }
}
