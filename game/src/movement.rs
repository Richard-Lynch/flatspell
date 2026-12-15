//! Positions are measured from the centre of the player's feet. Positive Y points up.
//! Speeds use pixels per second, gravity uses pixels per second squared.

use crate::{DT, Direction, GameEvent, Input, Room, SWING_TICKS, Swing};
use serde::{Deserialize, Serialize};

pub const PLAYER_WIDTH: f32 = 14.0;
pub const PLAYER_HEIGHT: f32 = 24.0;
pub const CAST_TICKS: u16 = 11;
pub const SPELL_TICKS: u16 = 54;
pub const CHARGED_TICKS: u16 = 32;
const LEGACY_SPELL_TICKS: u16 = 26;
pub const IMMUNITY_TICKS: u16 = 80;
pub const CROUCH_HEIGHT: f32 = 13.;
pub const SLIDE_TICKS: u8 = 31;
const HALF: f32 = PLAYER_WIDTH / 2.0;
const COYOTE_TICKS: u8 = 6;
const BUFFER_TICKS: u8 = 8;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "inspector", derive(bevy::prelude::Reflect))]
pub struct Tuning {
    pub gravity: f32,
    pub run_speed: f32,
    pub jump_speed: f32,
    pub blast_radius: f32,
    pub max_hp: u8,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            gravity: 760.0,
            run_speed: 145.0,
            jump_speed: 340.0,
            blast_radius: 36.0,
            max_hp: 5,
        }
    }
}

impl Tuning {
    /// Match the desktop inspector's editing limits on every target.
    pub(crate) fn valid_for_save(self) -> bool {
        (120.0..=2200.).contains(&self.gravity)
            && (35.0..=450.).contains(&self.run_speed)
            && (80.0..=650.).contains(&self.jump_speed)
            && (12.0..=135.).contains(&self.blast_radius)
            && (1..=9).contains(&self.max_hp)
    }
}

fn zero(ticks: &u16) -> bool {
    *ticks == 0
}

fn valid_timer(ticks: u16, total: u16) -> bool {
    match total {
        0 => ticks == 0,
        SPELL_TICKS | CHARGED_TICKS | LEGACY_SPELL_TICKS => (1..=total).contains(&ticks),
        _ => false,
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Player {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub grounded: bool,
    /// Side in contact with a wall. -1 means left, +1 means right.
    pub wall: i8,
    pub hp: u8,
    pub hurt: u16,
    pub attack: u16,
    /// Remaining and initial ticks for the leader and their partner.
    pub cooldown: u16,
    // Omit new, empty fields so old typed-JSON checksums still match.
    #[serde(default, skip_serializing_if = "zero")]
    pub cooldown_total: u16,
    #[serde(default, skip_serializing_if = "zero")]
    pub reserve_cooldown: u16,
    #[serde(default, skip_serializing_if = "zero")]
    pub reserve_cooldown_total: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swing: Option<Swing>,
    pub crouching: bool,
    pub slide_ticks: u8,
    pub slamming: bool,
    pub slammed: bool,
    pub bounced: bool,
    pub upcast: bool,
    down_held: bool,
    coyote: u8,
    jump_buffer: u8,
    steering_lock: u8,
    can_cut_jump: bool,
}

impl Player {
    pub(crate) fn valid_for_save(self) -> bool {
        self.hp <= 9
            && self.facing.abs() == 1.
            && (-1..=1).contains(&self.wall)
            && self.vx.abs() <= 700.
            && (-5000.0..=900.).contains(&self.vy)
            && (!self.grounded || self.vy == 0.)
            && (!self.slamming || !self.grounded)
            && (!self.crouching || self.grounded)
            && (self.slide_ticks == 0 || self.crouching)
            && self.slide_ticks <= SLIDE_TICKS
            && self.attack <= CAST_TICKS
            && valid_timer(self.cooldown, self.cooldown_total)
            && valid_timer(self.reserve_cooldown, self.reserve_cooldown_total)
            && (self.attack == 0
                || self.cooldown > 0
                    && self.cooldown_total - self.cooldown == CAST_TICKS - self.attack)
            && self.swing.is_none_or(|s| {
                s.age < SWING_TICKS
                    && s.facing.abs() == 1.
                    && !self.slamming
                    && (s.direction != Direction::Down || !self.grounded)
            })
            && self.hurt <= IMMUNITY_TICKS
            && self.coyote <= COYOTE_TICKS
            && self.jump_buffer <= BUFFER_TICKS
            && self.steering_lock <= 9
    }

    pub(crate) fn spawn(room: &Room, tuning: Tuning) -> Self {
        Self {
            x: room.spawn,
            y: room.floor,
            vx: 0.0,
            vy: 0.0,
            facing: 1.0,
            grounded: true,
            wall: 0,
            hp: tuning.max_hp,
            hurt: 0,
            attack: 0,
            cooldown: 0,
            cooldown_total: 0,
            reserve_cooldown: 0,
            reserve_cooldown_total: 0,
            swing: None,
            crouching: false,
            slide_ticks: 0,
            slamming: false,
            slammed: false,
            bounced: false,
            upcast: false,
            down_held: false,
            coyote: 0,
            jump_buffer: 0,
            steering_lock: 0,
            can_cut_jump: false,
        }
    }

    /// Older saves stored a single shared counter. Finish it on the old leader.
    pub(crate) fn restore_legacy_timer(&mut self) {
        if self.cooldown > 0
            && self.cooldown_total == 0
            && self.reserve_cooldown == 0
            && self.swing.is_none()
        {
            self.cooldown_total = LEGACY_SPELL_TICKS;
        }
    }

    pub(crate) fn switch_leader(&mut self) {
        std::mem::swap(&mut self.cooldown, &mut self.reserve_cooldown);
        std::mem::swap(&mut self.cooldown_total, &mut self.reserve_cooldown_total);
        self.attack = 0;
        self.upcast = false;
        self.swing = None;
        self.slamming = false;
    }

    pub(crate) fn recharge(&mut self, active: usize, mut emit: impl FnMut(GameEvent)) {
        for (hero, left, total) in [
            (active, &mut self.cooldown, &mut self.cooldown_total),
            (
                active ^ 1,
                &mut self.reserve_cooldown,
                &mut self.reserve_cooldown_total,
            ),
        ] {
            if *left > 0 {
                *left -= 1;
                if *left == 0 {
                    *total = 0;
                    emit(GameEvent::Ready(hero));
                }
            }
        }
    }

    pub(crate) fn begin_recharge(&mut self, powered: bool) {
        self.cooldown_total = if powered { CHARGED_TICKS } else { SPELL_TICKS };
        self.cooldown = self.cooldown_total;
    }

    pub(crate) fn charged(&self, power_now: bool) -> bool {
        // Preserve the old release-time rule for a pre-upgrade windup.
        self.cooldown_total == CHARGED_TICKS
            || self.cooldown_total == LEGACY_SPELL_TICKS && power_now
    }

    /// Handing control to a conversation cancels an unconsumed landing jump.
    pub fn cancel_buffered_jump(&mut self) {
        self.jump_buffer = 0;
    }

    /// Rebase a recorded position onto the same support at another tick.
    /// Both players use this, including the companion's delayed samples.
    pub fn carried_x(&self, room: &Room, from: u64, to: u64) -> f32 {
        if self.grounded && self.y != room.floor {
            room.carry(self.x, self.y, from, to)
        } else {
            self.x
        }
    }

    pub fn height(&self) -> f32 {
        if self.crouching || self.slamming {
            CROUCH_HEIGHT
        } else {
            PLAYER_HEIGHT
        }
    }

    /// Return true only on takeoff, including a buffered jump or wall kick.
    pub(crate) fn advance(
        &mut self,
        input: Input,
        room: &Room,
        tuning: Tuning,
        active: usize,
        tick: u64,
    ) -> bool {
        self.x = self.carried_x(room, tick.saturating_sub(1), tick);
        self.hurt = self.hurt.saturating_sub(1);
        self.attack = self.attack.saturating_sub(1);
        self.slammed = false;
        self.bounced = false;
        self.slide_ticks = self.slide_ticks.saturating_sub(1);
        let down = input.crouch && !self.down_held;
        self.down_held = input.crouch;
        // A fresh melee press can redirect a dive. S alone still starts one.
        if input.melee.is_some() {
            self.slamming = false;
        }
        if down && self.steering_lock == 0 && !self.slamming {
            if !self.grounded && active == 0 && input.melee.is_none() {
                self.slamming = true;
                self.swing = None;
                self.attack = 0;
                self.slide_ticks = 0;
                self.vx *= 0.38;
                self.vy = -465.;
                self.coyote = 0;
                self.jump_buffer = 0;
                self.can_cut_jump = false;
            } else if self.grounded
                && self.vx.abs() >= tuning.run_speed * 0.55
                && self.slide_ticks == 0
            {
                self.facing = self.vx.signum();
                self.slide_ticks = SLIDE_TICKS;
            }
        }
        self.crouching = self.grounded && (input.crouch || self.slide_ticks > 0);
        if (input.attack || (active == 1 && input.upcast)) && self.cooldown == 0 && !self.slamming {
            self.attack = CAST_TICKS;
            self.upcast = active == 1 && input.upcast;
        }
        self.hp = self.hp.min(tuning.max_hp);

        if self.steering_lock > 0 {
            self.steering_lock -= 1;
        } else if self.slide_ticks > 0 {
            let speed = 0.48 + f32::from(self.slide_ticks) / f32::from(SLIDE_TICKS);
            self.vx = self.facing * tuning.run_speed * speed;
        } else if !self.slamming {
            let axis = input.axis.clamp(-1.0, 1.0);
            if axis != 0.0 {
                self.facing = axis.signum();
            }
            let acceleration = if self.grounded { 1650.0 } else { 1100.0 };
            let change = acceleration * DT;
            let speed = if self.crouching { 0.28 } else { 1. };
            self.vx += (axis * tuning.run_speed * speed - self.vx).clamp(-change, change);
        }

        // Coyote time remembers a recent ledge. The buffer remembers an early press.
        if self.grounded {
            self.coyote = COYOTE_TICKS;
        }
        if input.jump {
            self.jump_buffer = BUFFER_TICKS;
        }
        let jumped = self.jump_buffer > 0 && !self.slamming && (self.coyote > 0 || self.wall != 0);
        if jumped {
            self.slide_ticks = 0;
            self.crouching = false;
            if self.coyote == 0 {
                self.facing = -f32::from(self.wall);
                self.vx = self.facing * tuning.run_speed;
                self.steering_lock = 9;
            }
            self.vy = tuning.jump_speed;
            self.can_cut_jump = true;
            self.jump_buffer = 0;
            self.coyote = 0;
        } else if self.can_cut_jump && !input.jump_held {
            self.vy = self.vy.min(tuning.jump_speed * 0.45);
            self.can_cut_jump = false;
        }
        self.jump_buffer = self.jump_buffer.saturating_sub(1);
        if !self.grounded {
            self.coyote = self.coyote.saturating_sub(1);
        }
        self.move_horizontally(room);
        let landed_from_above = self.y;
        self.move_vertically(room, tuning.gravity, tick);
        if self.grounded
            && landed_from_above > self.y
            && !input.crouch
            && !self.slamming
            && room.platforms.iter().any(|p| {
                p.kind == crate::PlatformKind::Spring
                    && p.top() == self.y
                    && self.x + HALF > p.x
                    && self.x - HALF < p.x + p.w
            })
        {
            self.bounced = true;
            self.grounded = false;
            self.vy = tuning.jump_speed * 1.36;
            self.coyote = 0;
            self.jump_buffer = 0;
        }
        if self.wall != 0 || !self.grounded {
            self.slide_ticks = 0;
        }
        self.crouching = self.grounded && (input.crouch || self.slide_ticks > 0);
        if self.slamming && self.grounded {
            self.slamming = false;
            self.slammed = true;
        }
        self.advance_swing(input.melee);
        jumped
    }

    pub(crate) fn recoil(&mut self, swing: Swing) {
        match swing.direction {
            Direction::Down => {
                // Carry an existing ascent through the rebound.
                self.vy = self.vy.max(205.);
                self.can_cut_jump = false;
                self.coyote = 0;
                self.jump_buffer = 0;
            }
            Direction::Up if !self.grounded => self.vy -= 85.,
            Direction::Forward | Direction::Up => {
                // Normal acceleration absorbs the kick. Keep steering responsive
                // for a turn, a fresh swing or an immediate S press.
                self.vx = -swing.facing * 76.;
            }
        }
    }

    fn move_horizontally(&mut self, room: &Room) {
        let mut next_x = (self.x + self.vx * DT).clamp(HALF, room.width - HALF);
        self.wall = 0;
        for p in &room.platforms {
            if !p.solid || self.y >= p.top() {
                continue;
            }
            let left = p.x - HALF;
            let right = p.x + p.w + HALF;
            if self.x <= left && next_x >= left {
                next_x = left;
                self.wall = 1;
            } else if self.x >= right && next_x <= right {
                next_x = right;
                self.wall = -1;
            }
        }
        if self.wall != 0 || next_x == HALF || next_x == room.width - HALF {
            self.vx = 0.0;
        }
        self.x = next_x;
    }

    fn move_vertically(&mut self, room: &Room, gravity: f32, tick: u64) {
        self.vy -= gravity * DT;
        if self.wall != 0 && !self.slamming {
            self.vy = self.vy.max(-72.0);
        }
        // Only tops below our previous feet can catch us. Jump freely through shelves.
        let mut landing = room.floor;
        for p in room.platforms_at(tick) {
            if self.x + HALF > p.x && self.x - HALF < p.x + p.w && self.y >= p.top() {
                landing = landing.max(p.top());
            }
        }
        self.y += self.vy * DT;
        self.grounded = self.y <= landing;
        if self.grounded {
            self.y = landing;
            self.vy = 0.0;
        }
        if self.vy <= 0.0 {
            self.can_cut_jump = false;
        }
    }

    pub(crate) fn touches(&self, x: f32, y: f32, width: f32, height: f32) -> bool {
        self.x + HALF > x
            && self.x - HALF < x + width
            && self.y + self.height() > y
            && self.y < y + height
    }

    pub(crate) fn hurt_by(&mut self, source_x: f32) {
        if self.hurt > 0 {
            return;
        }
        self.hp = self.hp.saturating_sub(1);
        self.hurt = IMMUNITY_TICKS;
        self.attack = 0;
        self.crouching = false;
        self.slide_ticks = 0;
        self.slamming = false;
        self.vx = if self.x < source_x { -115.0 } else { 115.0 };
        self.vy = 140.0;
        self.steering_lock = 6;
        self.grounded = false;
        self.can_cut_jump = false;
        self.coyote = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Game;

    fn jump() -> Input {
        Input {
            jump: true,
            jump_held: true,
            ..Input::default()
        }
    }

    #[test]
    fn duck_changes_collision_and_a_slide_requires_running_and_a_fresh_press() {
        let mut g = Game::new();
        let duck = Input {
            crouch: true,
            ..Input::default()
        };
        let (x, y) = (g.player.x, g.player.y + 15.);
        assert!(g.player.touches(x, y, 5., 3.));
        g.step(duck);
        assert!(g.player.crouching && !g.player.touches(x, y, 5., 3.));
        assert_eq!(g.player.slide_ticks, 0);
        g.step(Input::default());
        assert_eq!(g.player.height(), PLAYER_HEIGHT);
        g.player.vx = g.tuning.run_speed;
        g.step(duck);
        assert_eq!(g.player.slide_ticks, SLIDE_TICKS);
        assert!(g.player.vx > g.tuning.run_speed);
        for _ in 0..SLIDE_TICKS + 2 {
            g.step(duck);
        }
        assert_eq!(g.player.slide_ticks, 0);
        assert!(g.player.crouching && g.player.x > x + 44.);
        g.step(jump());
        assert!(!g.player.crouching && !g.player.grounded);
    }

    #[test]
    fn only_richie_can_slam_and_the_landing_fires_once() {
        for active in 0..=1 {
            let mut g = Game::new();
            g.active = active;
            g.step(jump());
            for _ in 0..10 {
                g.step(Input {
                    jump_held: true,
                    ..Input::default()
                });
            }
            let down = Input {
                crouch: true,
                ..Input::default()
            };
            g.step(down);
            assert_eq!(g.player.slamming, active == 0);
            assert_eq!(g.player.vy < -400., active == 0);
            let mut hits = 0;
            for _ in 0..60 {
                g.step(down);
                hits += usize::from(g.player.slammed);
            }
            assert_eq!(hits, 1 - active);
            assert!(!g.player.slamming && g.player.grounded);
        }
    }

    #[test]
    fn crouching_before_takeoff_cannot_trigger_a_dive() {
        let mut g = Game::new();
        g.step(Input {
            crouch: true,
            ..jump()
        });
        for _ in 0..6 {
            g.step(Input {
                crouch: true,
                jump_held: true,
                ..Input::default()
            });
            assert!(!g.player.slamming && g.player.vy > 0.);
        }
    }

    #[test]
    fn jump_height_responds_to_release() {
        let peak = |held: bool| {
            let mut game = Game::new();
            game.step(jump());
            while game.player.vy > 0.0 {
                game.step(Input {
                    jump_held: held,
                    ..Input::default()
                });
            }
            game.player.y - game.room.floor
        };
        assert!((15.0..25.0).contains(&peak(false)));
        assert!((70.0..80.0).contains(&peak(true)));
    }

    #[test]
    fn a_shelf_allows_ascent_and_catches_the_descent() {
        let mut game = Game::new();
        game.room.platforms[0].solid = false;
        let p = game.room.platforms[0];
        game.player.x = p.x + p.w * 0.5;
        game.step(jump());
        for _ in 0..60 {
            game.step(Input {
                jump_held: true,
                ..Input::default()
            });
        }
        assert!(game.player.grounded);
        assert_eq!(game.player.y, p.top());
    }

    #[test]
    fn the_ledge_grace_period_expires_and_cannot_give_a_double_jump() {
        let walk_off = |ticks| {
            let mut game = Game::new();
            let p = game.room.platforms[0];
            game.player.x = p.x + p.w + HALF - 1.0;
            game.player.y = p.top();
            game.player.vx = game.tuning.run_speed;
            for _ in 0..ticks {
                game.step(Input {
                    axis: 1.0,
                    ..Input::default()
                });
            }
            assert!(!game.player.grounded);
            game.step(jump());
            game
        };

        let mut early = walk_off(COYOTE_TICKS);
        let takeoff = early.player.vy;
        assert!(takeoff > 0.0);
        early.step(jump());
        assert!(early.player.vy < takeoff);
        assert!(walk_off(COYOTE_TICKS + 1).player.vy < 0.0);
    }

    #[test]
    fn pressing_jump_before_landing_launches_on_the_next_tick() {
        let mut game = Game::new();
        game.player.y += 2.0;
        game.player.grounded = false;
        game.player.vy = -120.0;
        game.step(jump());
        assert!(game.player.grounded);
        game.step(Input::default());
        assert!(game.player.vy > 0.0);
    }

    #[test]
    fn both_sides_of_a_box_slow_falls_and_push_jumps_outwards() {
        for direction in [-1.0, 1.0] {
            let mut game = Game::new();
            let p = game.room.platforms[0];
            game.player.x = if direction > 0.0 {
                p.x - HALF
            } else {
                p.x + p.w + HALF
            };
            game.player.y = p.top() - 5.0;
            game.player.grounded = false;
            game.player.vy = -200.0;
            game.step(Input {
                axis: direction,
                ..Input::default()
            });
            assert_eq!(f32::from(game.player.wall), direction);
            assert_eq!(game.player.vy, -72.0);
            game.step(jump());
            assert!(game.player.vy > 0.0 && game.player.vx * direction < 0.0);
            assert_eq!(game.player.wall, 0);
        }
    }
}
