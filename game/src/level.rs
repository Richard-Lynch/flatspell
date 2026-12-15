//! Level files are included at compile time, including in the browser build.

use serde::{Deserialize, Serialize};

use crate::{Hazard, PLAYER_HEIGHT, PLAYER_WIDTH};

include!(concat!(env!("OUT_DIR"), "/levels.rs"));

pub const ROOM_COUNT: usize = ROOMS.len();

/// Position in the campaign. A key identifies one layout, while the
/// physical room (for example, the Bedroom) recurs once in every stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Location {
    pub stage: usize,
    pub room: usize,
}
impl Location {
    pub const fn at(index: usize) -> Self {
        assert!(index < ROOM_COUNT);
        Self {
            stage: index / ROOMS_PER_STAGE,
            room: index % ROOMS_PER_STAGE,
        }
    }

    pub const fn physical(self) -> &'static str {
        ROOM_KEYS[self.room]
    }
    pub const fn theme(self) -> &'static str {
        STAGE_NAMES[self.stage]
    }
    pub fn label(self) -> String {
        format!("{}·{}  {}", self.stage + 1, self.room + 1, self.physical())
    }
}
pub const STARS_PER_ROOM: usize = 3;
pub const ENEMY_HALF_WIDTH: f32 = 9.0;
pub const PICKUP_RADIUS: f32 = 7.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Room {
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub routes: Vec<HighRoute>,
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

/// Room-space positions are measured at the centre of the player's feet.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
}

/// Bonus geometry is separate from the main route. This keeps the original
/// pickup order and makes it possible to validate saves from shorter rooms.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HighRoute {
    pub name: String,
    pub entry: Spot,
    pub checkpoint: Spot,
    pub landing: Spot,
    pub platforms: Vec<Platform>,
    pub rewards: Vec<Pickup>,
    #[serde(default)]
    pub trails: Vec<NugTrail>,
}

impl HighRoute {
    fn pickups(&self) -> impl Iterator<Item = Pickup> + '_ {
        self.rewards
            .iter()
            .copied()
            .chain(self.trails.iter().copied().flat_map(NugTrail::points))
    }

    fn validate(&self, room: &Room, base: &[Platform]) -> Result<(), String> {
        let Spot { x, y } = self.checkpoint;
        let stop = |at: Spot, ledges: &[Platform]| {
            ledges.iter().any(|p| {
                p.kind != PlatformKind::Spring
                    && p.swing() == 0.
                    && p.top() == at.y
                    && (p.x + PLAYER_WIDTH * 0.5..=p.x + p.w - PLAYER_WIDTH * 0.5).contains(&at.x)
            }) && !room.hazards.iter().any(|h| {
                at.x + PLAYER_WIDTH * 0.5 > h.x
                    && at.x - PLAYER_WIDTH * 0.5 < h.x + h.footprint()
                    && at.y < h.y + h.h
                    && at.y + PLAYER_HEIGHT > h.y
            })
        };
        if self.name.trim().is_empty()
            || self.name.chars().count() > 22
            || !(self.entry.x < x && x < self.landing.x)
            || !(self.entry.y < y && self.landing.y < y)
            || !stop(self.entry, base)
            || !stop(self.landing, base)
            || !stop(self.checkpoint, &self.platforms)
            || y + PLAYER_HEIGHT + 80. > room.height
        {
            return Err(format!("Invalid climb or unsafe stop on {}", self.name));
        }
        let chest = Pickup {
            kind: PickupKind::Chest,
            x,
            y: y + 12.,
        };
        if self.rewards.iter().filter(|r| **r == chest).count() != 1
            || self.rewards.iter().any(|r| {
                matches!(r.kind, PickupKind::Star) || (r.kind == PickupKind::Chest && *r != chest)
            })
            || room.pickups.iter().filter(|r| **r == chest).count() != 1
            || self
                .pickups()
                .any(|r| !(self.entry.x..self.landing.x).contains(&r.x))
        {
            return Err(format!(
                "Expected one checkpoint chest and optional, local rewards on {}",
                self.name
            ));
        }
        // Check gaps as well as rises. A full jump peaks 73 pixels above
        // takeoff. Leave a margin for a late press, and always show the next step.
        let mut right = self.entry.x;
        let mut top = self.entry.y;
        for p in &self.platforms {
            if p.solid
                || p.swing() != 0.
                || p.kind == PlatformKind::Spring
                || p.x < right
                || p.x - right > 78.
                || p.w < PLAYER_WIDTH * 2.
                || !(top - 90. ..=top + 65.).contains(&p.top())
                || p.top() > y
                || p.x + p.w >= self.landing.x
            {
                return Err(format!(
                    "Unreachable, overlapping or unsafe step on {}: {p:?}",
                    self.name
                ));
            }
            top = p.top();
            right = p.x + p.w;
        }
        if !(0. ..=90.).contains(&(top - self.landing.y)) || self.landing.x - right > 112. {
            return Err(format!("Blind drop on {}", self.name));
        }
        Ok(())
    }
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
    Bookstep,
    Stitch,
    Handle,
    Dish,
    Towel,
    Terracotta,
    Bamboo,
    Planter { swing: u16, ticks: u16, offset: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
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
    /// Authored X is the centre of the swing. Ease to a stop at each end.
    /// The tick is sufficient to resume motion on either game client.
    pub fn at(mut self, tick: u64) -> Self {
        if let PlatformKind::Planter {
            swing,
            ticks,
            offset,
        } = self.kind
        {
            let leg = u64::from(ticks);
            let period = leg * 2;
            let phase = (tick % period + u64::from(offset)) % period;
            let t = phase.min(period - phase) as f32 / leg as f32;
            let smooth = t * t * (3. - 2. * t);
            self.x += f32::from(swing) * (2. * smooth - 1.);
        }
        self
    }

    pub(crate) fn swing(&self) -> f32 {
        match self.kind {
            PlatformKind::Planter { swing, .. } => f32::from(swing),
            _ => 0.,
        }
    }

    /// A patroller must have clear passage for the whole swing.
    pub(crate) fn envelope(self) -> Self {
        let shift = self.swing();
        Self {
            x: self.x - shift,
            w: self.w + 2. * shift,
            ..self
        }
    }

    fn validate_motion(&self, room: &Room, index: usize) -> Result<(), String> {
        let PlatformKind::Planter {
            swing,
            ticks,
            offset,
        } = self.kind
        else {
            return Ok(());
        };
        let path = self.envelope();
        let left = path.x - PLAYER_WIDTH;
        let right = path.x + path.w + PLAYER_WIDTH;
        let fits = |p: &Platform| {
            let b = p.envelope();
            b.x >= right || b.x + b.w <= left || b.top() <= path.y || !b.solid && b.y >= path.top()
        };
        if self.solid
            || swing == 0
            || f32::from(swing) * 2. >= self.w
            || u32::from(ticks) < u32::from(swing) * 3
            || u32::from(offset) >= 2 * u32::from(ticks)
            || left < 0.
            || right > room.width
            || room
                .platforms
                .iter()
                .enumerate()
                .any(|(i, p)| i != index && !fits(p))
            || room.hazards.iter().any(|h| {
                h.x < right
                    && h.x + h.footprint() > left
                    && h.y < path.top() + PLAYER_HEIGHT
                    && h.y + h.h > path.top()
            })
        {
            return Err(format!(
                "Planters need an unobstructed swing, safe timing and a fixed landing zone: {self:?}"
            ));
        }
        Ok(())
    }

    pub fn top(&self) -> f32 {
        self.y + self.h
    }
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
    pub fn platforms_at(&self, tick: u64) -> impl Iterator<Item = Platform> + '_ {
        self.platforms.iter().map(move |p| p.at(tick))
    }

    /// Move riders before reading their input. Never move a jumping player
    /// or accumulate a second platform velocity into their running speed.
    pub(crate) fn carry(&self, x: f32, feet: f32, from: u64, to: u64) -> f32 {
        let half = PLAYER_WIDTH * 0.5;
        for p in &self.platforms {
            if p.top() != feet || p.swing() == 0. {
                continue;
            }
            let old = p.at(from);
            if x + half > old.x && x - half < old.x + p.w {
                return p.at(to).x + (x - old.x);
            }
        }
        x
    }

    pub fn load(index: usize) -> Self {
        let mut room: Self = serde_json::from_str(ROOMS[index])
            .unwrap_or_else(|e| panic!("Room {index} failed to parse: {e}"));
        for trail in &room.trails {
            room.pickups.extend(trail.points());
        }
        for route in &room.routes {
            room.platforms.extend_from_slice(&route.platforms);
            room.pickups.extend(route.pickups());
        }
        room.validate()
            .unwrap_or_else(|e| panic!("{}: {e}", room.name));
        room
    }

    pub(crate) fn without_routes(&self) -> Room {
        let mut previous = self.clone();
        previous.height = 270.;
        for route in previous.routes.drain(..) {
            previous
                .platforms
                .truncate(previous.platforms.len() - route.platforms.len());
            previous
                .pickups
                .truncate(previous.pickups.len() - route.pickups().count());
        }
        previous
    }

    fn validate_routes(&self) -> Result<(), String> {
        let base_count = self
            .platforms
            .len()
            .checked_sub(self.routes.iter().map(|r| r.platforms.len()).sum())
            .ok_or("Missing climb platforms")?;
        let base = &self.platforms[..base_count];
        if !self.platforms[base_count..]
            .iter()
            .eq(self.routes.iter().flat_map(|r| &r.platforms))
            || !self.pickups.ends_with(
                &self
                    .routes
                    .iter()
                    .flat_map(HighRoute::pickups)
                    .collect::<Vec<_>>(),
            )
        {
            return Err("Route data must match the in-game ledges and rewards".into());
        }
        let mut last = self.spawn;
        for (index, route) in self.routes.iter().enumerate() {
            if route.entry.x <= last
                || route.landing.x >= self.exit
                || self.routes[..index].iter().any(|r| r.name == route.name)
            {
                return Err("Order distinct climbs between the doors without overlap".into());
            }
            route.validate(self, base)?;
            last = route.landing.x;
        }
        Ok(())
    }

    /// Basic content checks. A real input replay tests reachability separately.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty()
            || !self.width.is_finite()
            || self.width < 480.0
            || !(270. ..=1024.).contains(&self.height)
            || !(0.0..210.0).contains(&self.floor)
        {
            return Err(
                "Expected a name, width >= 480, height in 270..1024 and floor in 0..210".into(),
            );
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
                && y + h <= self.height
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
        for (index, p) in self.platforms.iter().enumerate() {
            p.validate_motion(self, index)?;
            if !in_bounds(p.x, p.y, p.w, p.h)
                || p.top() + PLAYER_HEIGHT > self.height
                || (p.solid && (p.y != self.floor || blocks_door(p.x, p.x + p.w, p.y)))
            {
                return Err(format!(
                    "Invalid platform {p:?}. Solids must sit on the floor and clear both doors."
                ));
            }
        }
        for h in &self.hazards {
            let span = h.span()?;
            if h.w <= 0. || !in_bounds(h.x, h.y, span, h.h) || blocks_door(h.x, h.x + span, h.y) {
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
        for line in self
            .trails
            .iter()
            .chain(self.routes.iter().flat_map(|r| &r.trails))
        {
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
        self.validate_routes()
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
    fn route_stops_require_supported_feet_clearance_and_a_unique_chest() {
        for mutate in [
            (|r: &mut Room| r.height = 269.) as fn(&mut Room),
            |r| r.height = 390.,
            |r| r.routes[0].entry.x += 120.,
            |r| r.routes[0].landing.y += 9.,
            |r| r.routes[0].checkpoint.x += 1.,
            |r| r.routes[0].platforms[0].solid = true,
            |r| r.routes[0].rewards.clear(),
            |r| r.routes[0].trails[0].spacing = 0.,
            |r| r.routes.swap(0, 1),
            |r| r.routes[0].name = r.routes[1].name.clone(),
        ] {
            let mut r = Room::load(0);
            mutate(&mut r);
            assert!(r.validate().is_err());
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
