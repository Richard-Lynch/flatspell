//! A nug is a recoverable score pickup. Hearts still decide survival.
use crate::{DT, Effect, Game, Impact, PICKUP_RADIUS, PickupKind, Player, Room};
use serde::{Deserialize, Serialize};

pub const POWER_TICKS: u16 = 720;
pub const MAGNET_TICKS: u16 = 480;
pub const DROP_TICKS: u16 = 390;
pub const LOCKOUT_TICKS: u16 = 32;

const DROP_GRAVITY: f32 = 545.;
const REBOUND: f32 = 0.47;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chest {
    pub x: f32,
    pub y: f32,
    pub opened_at: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropNug {
    pub x: f32,
    pub y: f32,
    pub value: u32,
    pub age: u16,
    vx: f32,
    vy: f32,
}

fn pull(player: Player, x: &mut f32, y: &mut f32) {
    let dx = player.x - *x;
    let dy = player.y + player.height() * 0.5 - *y;
    let distance = (dx * dx + dy * dy).sqrt();
    if distance < 96. {
        let gain = (6. / distance.max(1.)).min(1.);
        *x += dx * gain;
        *y += dy * gain;
    }
}

impl DropNug {
    pub(crate) fn valid_for_save(&self, room: &Room) -> bool {
        // A long fall from an upper route can exceed 700 units/s. Every
        // scatter starts upwards and a bounce always resets the fall.
        // Allow one tick of rounding slack for repeated f32 subtraction.
        let fall = DROP_GRAVITY * DT * (f32::from(self.age) + 1.);
        let rise = 275_f32.max(fall * REBOUND);
        self.age < DROP_TICKS
            && self.value > 0
            && (0.0..=room.width).contains(&self.x)
            && (room.floor..=4096.).contains(&self.y)
            && self.vx.abs() <= 200.
            && (-fall..=rise).contains(&self.vy)
    }

    fn bounce(&mut self, room: &Room, tick: u64) {
        let radius = 4.;
        let mut floor = room.floor;
        let mut x = self.x + self.vx * DT;
        if x < radius || x > room.width - radius {
            self.vx *= -0.66;
            x = x.clamp(radius, room.width - radius);
        }
        for b in room.platforms_at(tick) {
            if x < b.x - radius || x > b.x + b.w + radius {
                continue;
            }
            if self.y - radius >= b.top() {
                floor = floor.max(b.top());
            } else if b.solid {
                x = self.x;
                self.vx *= -0.66;
            }
        }
        self.x = x;
        self.vy -= DROP_GRAVITY * DT;
        self.y += self.vy * DT;
        if self.y <= floor + radius {
            self.y = floor + radius;
            self.vy = if self.vy < -45. {
                self.vy * -REBOUND
            } else {
                0.
            };
            self.vx *= 0.75;
        }
    }
}

impl Game {
    /// Group very large hauls so a late hit never spawns hundreds of sprites.
    /// Every lost nug can be recovered, even when several share a sprite.
    pub(crate) fn scatter(&mut self) {
        let total = std::mem::take(&mut self.nugs);
        let count = total.min(24);
        for i in 0..count {
            let dir = if i % 2 == 0 { -1. } else { 1. };
            let speed = 48. + (i / 2 % 6) as f32 * 24.;
            self.drops.push(DropNug {
                x: self.player.x,
                y: self.player.y + 12.,
                vx: dir * speed,
                vy: 210. - speed * 0.42 + if i >= 12 { 65. } else { 0. },
                age: 0,
                value: total / count + u32::from(i < total % count),
            });
        }
    }

    pub(crate) fn collect(&mut self, mut picked: impl FnMut(PickupKind)) {
        let r = PICKUP_RADIUS;
        self.pickups.retain_mut(|item| {
            if self.magnet_ticks > 0 && item.kind == PickupKind::Nug {
                pull(self.player, &mut item.x, &mut item.y);
            }
            if !self.player.touches(item.x - r, item.y - r, 2. * r, 2. * r) {
                return true;
            }
            match item.kind {
                PickupKind::Star => {
                    self.stars += 1;
                    if self.buddy && self.player.hp < self.tuning.max_hp {
                        self.player.hp += 1;
                    }
                }
                PickupKind::Heart if self.player.hp < self.tuning.max_hp => self.player.hp += 1,
                PickupKind::Heart => return true,
                PickupKind::Nug => self.nugs += 1,
                PickupKind::Magnet => self.magnet_ticks = MAGNET_TICKS,
                PickupKind::Chest => {
                    self.power_ticks = POWER_TICKS;
                    self.opened.push(Chest {
                        x: item.x,
                        y: item.y,
                        opened_at: self.tick,
                    });
                }
            }
            picked(item.kind);
            let (kind, size) = match item.kind {
                PickupKind::Nug => (Effect::Pickup, 10.),
                PickupKind::Chest | PickupKind::Magnet => (Effect::Treasure, 28.),
                _ => (Effect::Pickup, 18.),
            };
            self.impacts.push(Impact::at(kind, item.x, item.y, size));
            false
        });
        self.drops.retain_mut(|n| {
            n.age += 1;
            if n.age >= DROP_TICKS {
                return false;
            }
            n.bounce(&self.room, self.tick);
            if n.age < LOCKOUT_TICKS {
                return true;
            }
            if self.magnet_ticks > 0 {
                pull(self.player, &mut n.x, &mut n.y);
            }
            if self.player.touches(n.x - r, n.y - r, 2. * r, 2. * r) {
                picked(PickupKind::Nug);
                self.nugs += n.value;
                self.impacts.push(Impact::at(Effect::Pickup, n.x, n.y, 11.));
                return false;
            }
            true
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_magnet_delayed_fall_in_vinyl_can_be_saved_through_impact() {
        let mut game = Game::practice(crate::ROOMS_PER_STAGE + 1).unwrap();
        assert_eq!(game.room.name, "Vinyl");
        let index = game
            .pickups
            .iter()
            .position(|p| p.kind == PickupKind::Nug)
            .unwrap();
        game.pickups.remove(index);
        // Sample from Vinyl as the nug escapes the magnet. Pulling it
        // upward delayed contact without resetting the vertical speed.
        let mut drop = DropNug {
            x: 3076.625,
            y: 235.9594,
            vx: -144.,
            vy: -649.8133,
            age: 88,
            value: 1,
        };
        assert!(!DropNug { age: 1, ..drop }.valid_for_save(&game.room));
        let mut fast = false;
        for age in drop.age + 1..=120 {
            drop.age = age;
            drop.bounce(&game.room, 1283 + u64::from(age));
            fast |= drop.vy < -700.;
            game.drops = vec![drop];
            let bytes = game.save_json().unwrap();
            let loaded = Game::from_save(&bytes).unwrap();
            assert_eq!(loaded.save_json().unwrap(), bytes);
            if fast && drop.vy > 0. {
                return;
            }
        }
        panic!("expected a long fall and rebound");
    }
}
