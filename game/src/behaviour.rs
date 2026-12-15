//! Fixed-tick decisions. Only explicitly assigned spawns have a brain.
//! The same simulation runs on desktop, in the browser and in the save validator.

mod catalog;
mod memory;
pub(crate) use memory::restore;
#[cfg(test)]
mod tests;

use crate::{Enemy, EnemyKind, GameEvent, Player, Projectile, Room, TICKS_PER_SECOND, navigation};
use catalog::{Action, Encounter, Trigger};
pub use catalog::{preview, validate};
use serde::{Deserialize, Serialize};

/// World coordinates at the actor's feet, with +Y upwards.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn distance(self, other: Self) -> f32 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Leg {
    pub from: Point,
    pub to: Point,
    pub lift: f32,
}

impl Leg {
    pub fn at(self, t: f32) -> Point {
        if t >= 1. {
            return self.to;
        }
        Point::new(
            self.from.x + (self.to.x - self.from.x) * t,
            self.from.y + (self.to.y - self.from.y) * t + 4. * t * (1. - t) * self.lift,
        )
    }

    fn duration(self, speed: f32) -> u16 {
        let distance = self.from.distance(self.to).max(self.lift * 1.4);
        (distance * TICKS_PER_SECOND as f32 / speed).ceil().max(1.) as u16
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Limits {
    pub left: f32,
    pub right: f32,
    pub rise: f32,
    pub span: f32,
    pub drop: f32,
    pub budget: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Patrol,
    Warning,
    Pursuit,
    Dodge,
    Recover,
    Return,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    leg: Leg,
    elapsed: u16,
    duration: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(crate) struct Brain {
    pub(crate) spawn: usize,
    mode: Mode,
    next: usize,
    reverse: bool,
    wait: u16,
    cooldown: u16,
    action: Option<Action>,
    ticks: u16,
    duration: u16,
    unseen: u16,
    refresh: u16,
    target: Option<Point>,
    step: Option<Step>,
}

impl Enemy {
    pub(crate) fn authored(room: &Room, spawn: usize) -> Self {
        let mut e = Self::spawn(room.enemies[spawn]);
        if let Some(route) = catalog::get(room, spawn) {
            let (next, reverse) = route.path.next(0, false);
            e.brain = Some(Brain {
                spawn,
                next,
                reverse,
                wait: route.path.points[0].wait,
                target: Some(route.path.points[next].point()),
                ..Default::default()
            });
        }
        e
    }

    pub fn has_brain(&self) -> bool {
        self.brain.is_some()
    }
    pub fn mode(&self) -> Mode {
        self.brain.map_or(Mode::Patrol, |b| b.mode)
    }
    pub fn progress(&self) -> f32 {
        self.brain.map_or(0., |b| {
            (f32::from(b.ticks) / f32::from(b.duration.max(1))).min(1.)
        })
    }
    pub fn target(&self) -> Option<Point> {
        self.brain.and_then(|b| b.target)
    }
    /// Samples the remaining leg, so debug arcs use the same curve as collisions.
    pub fn intent(&self, t: f32) -> Option<Point> {
        let step = self.brain?.step?;
        let done = f32::from(step.elapsed) / f32::from(step.duration);
        Some(step.leg.at(done + (1. - done) * t.clamp(0., 1.)))
    }

    pub fn route<'a>(&self, room: &'a Room) -> impl Iterator<Item = Point> + 'a {
        self.brain
            .and_then(|b| catalog::get(room, b.spawn))
            .into_iter()
            .flat_map(|e| e.path.points.iter().map(catalog::Node::point))
    }

    fn at(&self) -> Point {
        Point::new(self.x, self.y)
    }
    fn face(&mut self, to: Point) {
        if (to.x - self.x).abs() > 0.01 {
            self.facing = (to.x - self.x).signum();
        }
    }

    pub(crate) fn think(
        &mut self,
        room: &Room,
        tick: u64,
        player: Player,
        shots: &[Projectile],
        emit: &mut impl FnMut(GameEvent),
    ) {
        let Some(mut b) = self.brain else {
            self.advance(tick);
            return;
        };
        let encounter = catalog::get(room, b.spawn).expect("validated spawn");
        let was = b.mode;
        b.update(self, room, encounter, player, shots);
        if b.mode == Mode::Warning && was != Mode::Warning {
            emit(GameEvent::Alert(self.kind));
        }
        self.brain = Some(b);
    }
}

impl Brain {
    fn phase(&mut self, mode: Mode, duration: u16) {
        self.mode = mode;
        self.ticks = 0;
        self.duration = duration;
        self.wait = 0;
        self.unseen = 0;
        self.refresh = 0;
        self.step = None;
    }

    fn recover(&mut self, enc: &Encounter) {
        self.phase(Mode::Recover, enc.profile.recover_ticks);
        self.action = None;
        self.target = None;
        self.cooldown = enc.profile.cooldown;
    }

    fn update(
        &mut self,
        e: &mut Enemy,
        room: &Room,
        enc: &Encounter,
        player: Player,
        shots: &[Projectile],
    ) {
        let profile = &enc.profile;
        self.refresh = self.refresh.saturating_sub(1);
        self.ticks = (self.ticks + 1).min(self.duration);
        let in_air = self.step.is_some_and(|s| s.leg.lift > 0.);
        match self.mode {
            Mode::Patrol => {
                self.cooldown = self.cooldown.saturating_sub(1);
                if self.cooldown == 0
                    && !in_air
                    && let Some((action, target)) = enc.notice(e, room, player, shots)
                {
                    self.phase(Mode::Warning, profile.alert_ticks);
                    self.target = Some(target);
                    self.action = Some(action);
                    e.face(target);
                    return;
                }
                self.patrol(e, room, enc);
            }
            Mode::Warning => {
                if self.ticks < self.duration {
                    return;
                }
                if self.action == Some(Action::Dodge) {
                    let leg = Leg {
                        from: e.at(),
                        to: self.target.unwrap(),
                        lift: 0.,
                    };
                    if !navigation::clear(room, e.kind, enc.limits, leg) {
                        self.recover(enc);
                        return;
                    }
                    self.phase(Mode::Dodge, leg.duration(profile.speed));
                    self.start(e, leg, profile.speed);
                } else {
                    self.phase(Mode::Pursuit, profile.max_chase);
                    self.pursue(e, room, enc, player);
                }
            }
            Mode::Pursuit => self.pursue(e, room, enc, player),
            Mode::Dodge => {}
            Mode::Recover => {
                if self.ticks < self.duration {
                    return;
                }
                self.phase(Mode::Return, 0);
                self.target = Some(enc.path.points[self.next].point());
                self.patrol(e, room, enc);
            }
            Mode::Return => self.patrol(e, room, enc),
        }
        if let Some(mut step) = self.step {
            // Geometry may have changed after planning. Never snap across a new
            // obstacle. A committed airborne hop waits for its corridor to reopen.
            if !navigation::clear(room, e.kind, enc.limits, step.leg) {
                if step.leg.lift == 0. {
                    self.step = None;
                    if matches!(self.mode, Mode::Dodge | Mode::Pursuit) {
                        self.recover(enc);
                    } else {
                        self.refresh = profile.refresh;
                    }
                }
                return;
            }
            step.elapsed += 1;
            let at = step
                .leg
                .at(f32::from(step.elapsed) / f32::from(step.duration));
            e.x = at.x;
            e.y = at.y;
            self.step = (step.elapsed < step.duration).then_some(step);
            if self.step.is_some() {
                return;
            }
            match self.mode {
                Mode::Dodge => self.recover(enc),
                Mode::Pursuit if self.action == Some(Action::Pounce) => self.recover(enc),
                Mode::Patrol | Mode::Return if Some(at) == self.target => self.arrive(enc),
                _ => {}
            }
        }
    }

    fn start(&mut self, e: &mut Enemy, leg: Leg, speed: f32) {
        e.face(leg.to);
        self.step = Some(Step {
            leg,
            elapsed: 0,
            duration: leg.duration(speed),
        });
    }

    fn arrive(&mut self, enc: &Encounter) {
        self.phase(Mode::Patrol, 0);
        self.wait = enc.path.points[self.next].wait;
        (self.next, self.reverse) = enc.path.next(self.next, self.reverse);
        self.target = Some(enc.path.points[self.next].point());
    }

    fn patrol(&mut self, e: &mut Enemy, room: &Room, enc: &Encounter) {
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        if self.step.is_some() || self.refresh > 0 {
            return;
        }
        let goal = enc.path.points[self.next].point();
        if e.at() == goal {
            self.arrive(enc);
            return;
        }
        if let Some(leg) = navigation::plan(room, e.kind, enc.limits, e.at(), goal) {
            self.start(e, leg, enc.path.speed);
        } else {
            // A temporary obstruction gets another bounded search, never a warp.
            self.refresh = enc.profile.refresh;
            if self.mode == Mode::Return && self.next != 0 {
                self.next = 0;
                self.reverse = false;
                self.target = Some(enc.path.points[0].point());
            }
        }
    }

    fn pursue(&mut self, e: &mut Enemy, room: &Room, enc: &Encounter, player: Player) {
        let p = &enc.profile;
        let hop = self.action == Some(Action::Pounce);
        // Do not turn in mid-hop, even if the player changes leader or leaves.
        if self.step.is_some_and(|s| s.leg.lift > 0.) {
            return;
        }
        if self.ticks >= p.max_chase || self.unseen >= p.forget_ticks {
            self.recover(enc);
            return;
        }
        if !hop {
            if let Some(goal) = enc.leader(e, room, player) {
                self.unseen = 0;
                if self.refresh == 0 && self.target != Some(goal) {
                    self.target = Some(goal);
                    self.step = None;
                }
            } else {
                self.unseen += 1;
            }
        }
        if self.step.is_some() || self.refresh != 0 {
            return;
        }
        let goal = self.target.unwrap();
        self.refresh = p.refresh;
        let Some(mut leg) = navigation::plan(room, e.kind, enc.limits, e.at(), goal) else {
            if hop {
                self.recover(enc);
            }
            return;
        };
        if hop && leg.lift == 0. {
            leg.lift = p.hop;
            if !navigation::clear(room, e.kind, enc.limits, leg) {
                self.recover(enc);
                return;
            }
        }
        self.start(e, leg, p.speed);
    }
}

impl Encounter {
    fn leader(&self, e: &Enemy, room: &Room, player: Player) -> Option<Point> {
        let feet = Point::new(player.x, player.y);
        if e.at().distance(feet) > self.profile.sight
            || !(self.limits.left..=self.limits.right).contains(&feet.x)
        {
            return None;
        }
        let eye = Point::new(e.x, e.y + e.height() * 0.6);
        let centre = Point::new(player.x, player.y + player.height() * 0.5);
        if !line_of_sight(room, eye, centre) {
            return None;
        }
        let goal = if e.kind == EnemyKind::Bunny {
            feet
        } else {
            Point::new(feet.x, (centre.y - e.height() / 2.).max(room.floor))
        };
        navigation::landing(room, e.kind, self.limits, goal)
    }

    fn notice(
        &self,
        e: &Enemy,
        room: &Room,
        player: Player,
        shots: &[Projectile],
    ) -> Option<(Action, Point)> {
        self.profile
            .rules
            .iter()
            .filter_map(|rule| {
                let target = match rule.trigger {
                    Trigger::Approach => self.leader(e, room, player),
                    Trigger::Projectile => shots.iter().find_map(|shot| self.evade(e, room, shot)),
                }?;
                Some((rule.priority, rule.action, target))
            })
            .max_by_key(|r| r.0)
            .map(|(_, a, t)| (a, t))
    }

    fn evade(&self, e: &Enemy, room: &Room, shot: &Projectile) -> Option<Point> {
        let here = e.at();
        let centre = Point::new(e.x, e.y + e.height() * 0.5);
        let source = Point::new(shot.x, shot.y);
        if centre.distance(source) > self.profile.sight || !line_of_sight(room, centre, source) {
            return None;
        }
        // Predict only the live projectile's first pass, including die gravity.
        let mut pos = source;
        let mut vy = shot.vy;
        for _ in shot.age..57 {
            if shot.spell == crate::Spell::Die {
                vy -= 675. * crate::DT;
            }
            pos.x += shot.vx * crate::DT;
            pos.y += vy * crate::DT;
            if pos.y < room.floor || pos.y > room.height + 30. {
                break;
            }
            if (pos.x - centre.x).abs() < crate::ENEMY_HALF_WIDTH + crate::SHOT_RADIUS
                && (pos.y - centre.y).abs() < e.height() * 0.5 + crate::SHOT_RADIUS
            {
                let d = self.profile.dodge;
                let (dx, dy) = if shot.vx == 0. { (d, 0.) } else { (0., d) };
                return [1., -1.]
                    .into_iter()
                    .map(|s| Point::new(here.x + dx * s, here.y + dy * s))
                    .find(|&to| {
                        navigation::clear(
                            room,
                            e.kind,
                            self.limits,
                            Leg {
                                from: here,
                                to,
                                lift: 0.,
                            },
                        )
                    });
            }
        }
        None
    }
}

/// Segment vs. solid platforms. One-way shelf tops do not obscure the player.
fn line_of_sight(room: &Room, from: Point, to: Point) -> bool {
    !room.platforms.iter().filter(|b| b.solid).any(|b| {
        let mut near = 0f32;
        let mut far = 1f32;
        for (a, z, lo, hi) in [(from.x, to.x, b.x, b.x + b.w), (from.y, to.y, b.y, b.top())] {
            if a == z {
                if a <= lo || a >= hi {
                    return false;
                }
            } else {
                let left = (lo - a) / (z - a);
                let right = (hi - a) / (z - a);
                near = near.max(left.min(right));
                far = far.min(left.max(right));
            }
        }
        near < far
    })
}
