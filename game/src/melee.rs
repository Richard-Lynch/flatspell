//! A press starts a new arc immediately, independent of spell windup and recharge.
use crate::{ENEMY_HALF_WIDTH, Effect, Game, Impact, Player};
use serde::{Deserialize, Serialize};

pub const SWING_TICKS: u8 = 12;
pub const STRIKE_TICKS: u8 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Forward,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Swing {
    pub direction: Direction,
    /// Captured on press so turning mid-swing never flips the hitbox.
    pub facing: f32,
    pub age: u8,
}

impl Swing {
    fn center(self, p: &Player) -> (f32, f32) {
        match self.direction {
            Direction::Forward => (p.x + self.facing * 20., p.y + p.height() * 0.5),
            Direction::Up => (p.x, p.y + 33.),
            Direction::Down => (p.x, p.y - 10.),
        }
    }
}

impl Player {
    /// The arc follows the player's feet, including during its harmless follow-through.
    pub fn strike_center(&self) -> Option<(f32, f32)> {
        self.swing.map(|s| s.center(self))
    }

    /// Active hitbox in world units, as (centre x, centre y, half width, half height).
    pub fn strike_bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let swing = self.swing.filter(|s| s.age < STRIKE_TICKS)?;
        let (x, y) = swing.center(self);
        let (half_w, half_h) = match swing.direction {
            Direction::Forward => (15., 13.),
            Direction::Up | Direction::Down => (13., 15.),
        };
        Some((x, y, half_w, half_h))
    }

    pub(crate) fn advance_swing(&mut self, press: Option<Direction>) {
        if let Some(direction) = press {
            let direction = match direction {
                Direction::Down if self.grounded => Direction::Forward,
                other => other,
            };
            self.swing = Some(Swing {
                direction,
                facing: self.facing,
                age: 0,
            });
        } else if let Some(s) = &mut self.swing {
            s.age += 1;
            if s.age >= SWING_TICKS || s.direction == Direction::Down && self.grounded {
                self.swing = None;
            }
        }
    }
}

impl Game {
    /// Give each defeated enemy a spark, with one recoil and cue per contact tick.
    /// Defeated enemies leave the live list immediately, so a follow-through
    /// cannot hit the same patrol again.
    pub(crate) fn strike(&mut self) -> bool {
        let Some((x, y, half_w, half_h)) = self.player.strike_bounds() else {
            return false;
        };
        let before = self.enemies.len();
        self.enemies.retain(|enemy| {
            if (enemy.x - x).abs() >= half_w + ENEMY_HALF_WIDTH
                || enemy.y >= y + half_h
                || enemy.y + enemy.height() <= y - half_h
            {
                return true;
            }
            self.impacts.push(Impact::at(
                Effect::Strike,
                enemy.x,
                enemy.y + enemy.height() * 0.5,
                16.,
            ));
            false
        });
        let hit = self.enemies.len() != before;
        if hit && let Some(swing) = self.player.swing {
            self.player.recoil(swing);
        }
        hit
    }
}
