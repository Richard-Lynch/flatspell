//! A checkpoint and normal held keys shared by both client smoke tests.
//! The bookcase is behind us and the first Bedroom arc is just ahead.
use flatspell::{Game, HazardKind};

pub fn checkpoint() -> Game {
    let mut g = Game::new();
    let arc = g
        .room
        .hazards
        .iter()
        .find(|h| h.kind == HazardKind::Arc)
        .unwrap();
    g.player.x = arc.x - 110.;
    g
}

// Number of fixed ticks, keys held during them, capture at the end.
// Stay low, plant both feet, swap, then run into a slide and never let go.
pub const STEPS: &[(u32, &str, &str)] = &[
    (16, "S", "still"),
    (8, "SD", "reach"),
    (12, "SD", "step"),
    (16, "S", "stop"),
    (8, "QD", "run"),
    (12, "SD", "slide"),
    (32, "SD", "low"),
    (32, "SD", "under"),
    (56, "SD", "clear"),
];
