//! Flatspell's fixed-tick game rules. This library has no window, asset server or clock.
//! The Bevy client and the scripted tests both supply one input per simulation tick.

pub use level::{ENEMY_HALF_WIDTH, PICKUP_RADIUS};
pub mod behaviour;
mod combat;
mod navigation;
pub use combat::{Effect, Impact, Projectile, RELEASE_TICK, SHOT_RADIUS, SLAM_RADIUS, Spell};
mod hazard;
pub use hazard::{Danger, Hazard, HazardFrame, HazardKind};
mod level;
mod loot;
pub use loot::{Chest, DROP_TICKS, DropNug, LOCKOUT_TICKS, MAGNET_TICKS, POWER_TICKS};
mod melee;
pub use melee::{Direction, STRIKE_TICKS, SWING_TICKS, Swing};
mod movement;
pub mod music;
mod save;
mod sim;
pub mod sound;
pub mod visitors;
pub use save::MAX_SAVE_BYTES;

pub use level::{
    BuddySpawn, EnemyKind, EnemySpawn, HighRoute, Location, NugTrail, Pickup, PickupKind, Platform,
    PlatformKind, ROOM_COUNT, ROOM_KEYS, ROOMS_PER_STAGE, Room, STAGE_NAMES, STARS_PER_ROOM, Spot,
};
pub use movement::{
    CAST_TICKS, CHARGED_TICKS, CROUCH_HEIGHT, IMMUNITY_TICKS, PLAYER_HEIGHT, PLAYER_WIDTH, Player,
    SLIDE_TICKS, SPELL_TICKS, Tuning,
};
pub use sim::{Enemy, Game, GameEvent, Input, Status};

pub const TICKS_PER_SECOND: u32 = 60;
const DT: f32 = 1.0 / TICKS_PER_SECOND as f32;
