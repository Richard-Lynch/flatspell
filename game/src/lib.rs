//! Flatspell's fixed-tick game rules. This library has no window, asset server or clock.
//! The Bevy client and the scripted tests both supply one input per simulation tick.

pub use level::{ENEMY_HALF_WIDTH, PICKUP_RADIUS};
mod level;
mod movement;
mod sim;

pub use level::{
    BuddySpawn, EnemyKind, EnemySpawn, Hazard, HazardKind, Pickup, PickupKind, Platform,
    PlatformKind, ROOM_COUNT, Room, STARS_PER_ROOM,
};
pub use movement::{CAST_TICKS, IMMUNITY_TICKS, PLAYER_HEIGHT, PLAYER_WIDTH, Player, Tuning};
pub use sim::{Enemy, Game, Input, Status};

pub const TICKS_PER_SECOND: u32 = 60;
const DT: f32 = 1.0 / TICKS_PER_SECOND as f32;
