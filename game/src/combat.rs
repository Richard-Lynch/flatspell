//! Fixed-step spell trajectories and contact resolution. A projectile keeps
//! its own spell and power after the party swaps or a chest buff expires.
use crate::{CAST_TICKS, DT, ENEMY_HALF_WIDTH, Enemy, Game, GameEvent, Player, Room};
use serde::{Deserialize, Serialize};

/// The fourth drawing of the cast is where the hand opens.
pub const RELEASE_TICK: u16 = CAST_TICKS - 6;
pub const SLAM_RADIUS: f32 = 58.;
pub const SHOT_RADIUS: f32 = 5.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spell {
    Die,
    Missile,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Projectile {
    pub spell: Spell,
    pub powered: bool,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: u16,
    pub bounces: u8,
    pub trail: [(f32, f32); 7],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Ember,
    Strike,
    Bloom,
    Slam,
    Bounce,
    Spring,
    Treasure,
    Pickup,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Impact {
    pub kind: Effect,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub age: u16,
}

impl Impact {
    pub(crate) fn valid_for_save(&self, room: &Room) -> bool {
        // A spell can expire one step beyond a room edge.
        self.age < 24
            && (-8.0..=room.width + 8.).contains(&self.x)
            && (room.floor - 8.0..=4160.).contains(&self.y)
            && (1.0..=210.).contains(&self.radius)
    }

    pub fn at(kind: Effect, x: f32, y: f32, radius: f32) -> Self {
        Self {
            kind,
            x,
            y,
            radius,
            age: 0,
        }
    }
}

impl Enemy {
    fn near(&self, x: f32, y: f32, radius: f32) -> bool {
        let dx = ((self.x - x).abs() - ENEMY_HALF_WIDTH).max(0.);
        let dy = y - y.clamp(self.y, self.y + self.height());
        dx * dx + dy * dy <= radius * radius
    }
}

impl Projectile {
    pub(crate) fn valid_for_save(&self, room: &Room) -> bool {
        let inside =
            |x, y| (0.0..=room.width).contains(&x) && (room.floor..=room.height + 30.).contains(&y);
        (1..=57).contains(&self.age)
            && inside(self.x, self.y)
            && self.trail.iter().all(|&(x, y)| inside(x, y))
            && match self.spell {
                Spell::Die => {
                    self.vx.abs() <= 215.
                        && self.vy.abs() <= 675.
                        && self.bounces <= 1 + u8::from(self.powered)
                }
                Spell::Missile => {
                    self.bounces == 0
                        && ((self.vx.abs() == 345. && self.vy == 0.)
                            || (self.vx == 0. && self.vy == 345.))
                }
            }
    }

    fn cast(p: Player, active: usize, powered: bool) -> Self {
        let (spell, vx, vy) = match (active, p.upcast) {
            (0, _) => (Spell::Die, 215. * p.facing, 171.),
            (_, true) => (Spell::Missile, 0., 345.),
            _ => (Spell::Missile, 345. * p.facing, 0.),
        };
        let x = if vx == 0. { p.x } else { p.x + p.facing * 6. };
        let y = p.y
            + if vx == 0. {
                p.height() + 2.
            } else {
                p.height() * 0.61
            };
        Self {
            spell,
            x,
            y,
            vx,
            vy,
            powered,
            age: 0,
            bounces: 0,
            trail: [(x, y); 7],
        }
    }

    /// A die can land on a shelf from above. Missiles fly through one-way tops.
    /// Return false at a wall, range limit or the end of a bounce.
    fn travel(&mut self, room: &Room, tick: u64, impacts: &mut Vec<Impact>) -> bool {
        self.trail.rotate_right(1);
        self.trail[0] = (self.x, self.y);
        self.age += 1;
        let r = SHOT_RADIUS;
        let feet = self.y - r;
        if self.spell == Spell::Die {
            self.vy -= 675. * DT;
        }
        self.x += self.vx * DT;
        self.y += self.vy * DT;
        if self.x < r || self.x > room.width - r || self.y > room.height + 30. || self.age > 57 {
            return false;
        }
        let mut floor = room.floor;
        for b in room.platforms_at(tick) {
            if self.x + r <= b.x || self.x - r >= b.x + b.w {
                continue;
            }
            if feet >= b.top() {
                floor = floor.max(b.top());
            } else if b.solid {
                return false;
            }
        }
        if self.spell == Spell::Die && self.y - r <= floor {
            self.y = floor + r;
            if self.bounces > u8::from(self.powered) {
                return false;
            }
            self.bounces += 1;
            self.vy = 104.;
            self.vx *= 0.81;
            impacts.push(Impact::at(Effect::Bounce, self.x, floor + 2., 13.));
        }
        true
    }
}

impl Game {
    pub(crate) fn fight(&mut self, mut emit: impl FnMut(GameEvent)) {
        let p = self.player;
        if p.bounced {
            self.impacts.push(Impact::at(Effect::Spring, p.x, p.y, 20.));
        }
        if p.attack == RELEASE_TICK {
            let shot = Projectile::cast(p, self.active, p.charged(self.power_ticks > 0));
            emit(GameEvent::Cast(shot.spell));
            self.projectiles.push(shot);
        }
        let before = self.enemies.len();
        for e in &mut self.enemies {
            e.think(&self.room, self.tick, p, &self.projectiles, &mut emit);
        }
        if self.strike() {
            emit(GameEvent::Strike);
        }
        let enemies = &mut self.enemies;
        if p.slammed {
            self.impacts
                .push(Impact::at(Effect::Slam, p.x, p.y, SLAM_RADIUS));
            enemies.retain(|e| !e.near(p.x, p.y, SLAM_RADIUS));
        } else if p.slamming {
            enemies.retain(|e| !e.near(p.x, p.y + 6., 13.));
        }
        self.projectiles.retain_mut(|shot| {
            let flying = shot.travel(&self.room, self.tick, &mut self.impacts);
            let x = shot.x;
            let y = shot.y;
            let contact = |e: &Enemy| e.near(x, y, SHOT_RADIUS);
            match shot.spell {
                Spell::Die => {
                    if flying && !enemies.iter().any(contact) {
                        return true;
                    }
                    let radius = self.tuning.blast_radius * if shot.powered { 1.5 } else { 1. };
                    self.impacts.push(Impact::at(Effect::Ember, x, y, radius));
                    enemies.retain(|e| !e.near(x, y, radius));
                    false
                }
                Spell::Missile => {
                    if !flying {
                        self.impacts.push(Impact::at(Effect::Bloom, x, y, 13.));
                        return false;
                    }
                    if let Some(i) = enemies.iter().position(contact) {
                        self.impacts.push(Impact::at(Effect::Bloom, x, y, 22.));
                        if !shot.powered {
                            enemies.remove(i);
                            return false;
                        }
                        enemies.retain(|e| !contact(e));
                    }
                    true
                }
            }
        });
        self.hits += (before - enemies.len()) as u32;
    }
}
