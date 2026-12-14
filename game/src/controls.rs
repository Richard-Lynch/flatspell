//! Sample the display-rate controls once. Consume each press once, even when
//! the display runs faster or slower than the fixed 60 Hz simulation.
use std::collections::VecDeque;

use crate::{
    NAMES, WIDTH,
    animation::{Animator, Buddy},
    route,
};
use bevy::prelude::*;
use flatspell::{Game, Input, Player, Status};

#[derive(Default)]
struct Buttons {
    held: Input,
    tapped_cast: bool,
    tapped_down: bool,
    tapped_upcast: bool,
}

impl Buttons {
    fn take(&mut self) -> Input {
        let mut action = self.held;
        self.held.jump = false;
        self.held.switch = false;
        action.attack |= std::mem::take(&mut self.tapped_cast);
        action.crouch |= std::mem::take(&mut self.tapped_down);
        action.upcast |= std::mem::take(&mut self.tapped_upcast);
        action
    }
}

#[derive(Clone, Copy)]
pub struct Burst {
    pub at: Vec2,
    pub age: u8,
    pub colour: Color,
}

#[derive(Resource)]
pub struct Session {
    pub game: Game,
    pub paused: bool,
    pub replay: bool,
    pub inspecting: bool,
    pub boxes: bool,
    pub single_step: bool,
    pub scroll: f32,
    /// Start the lock animation only once the party can actually see it.
    pub door_seen: Option<u64>,
    pub companion: Player,
    pub animation: [Animator; 2],
    pub buddy: Buddy,
    pub bursts: Vec<Burst>,
    pub started: bool,
    pub using_pad: bool,
    trail: VecDeque<Player>,
    buttons: Buttons,
}

impl Default for Session {
    fn default() -> Self {
        let game = Game::new();
        let mut session = Self {
            companion: game.player,
            animation: default(),
            buddy: default(),
            game,
            paused: false,
            replay: false,
            inspecting: false,
            boxes: false,
            single_step: false,
            scroll: 0.,
            door_seen: None,
            trail: default(),
            bursts: default(),
            buttons: default(),
            started: false,
            using_pad: false,
        };
        session.reset_view();
        session
    }
}

impl Session {
    fn reset_view(&mut self) {
        self.scroll = (self.game.player.x - 180.).clamp(0., self.game.room.width - WIDTH);
        self.animation = default();
        self.door_seen = None;
        self.buddy = Buddy::at_spawn(&self.game);
        self.trail.clear();
        self.bursts.clear();
        self.companion = self.game.player;
        self.companion.x = (self.game.player.x - 27.).max(9.);
        self.buttons = default();
        self.single_step = false;
        self.paused = false;
    }

    pub fn retry(&mut self) {
        if self.game.status == Status::Won {
            self.game.restart();
            self.started = false;
        } else {
            self.game.respawn();
        }
        self.replay = false;
        self.reset_view();
        info!("FLATSPELL room={}", self.game.room.name);
    }

    pub fn demo(&mut self) {
        // Replay the same authored jumps even after experimenting with gravity.
        self.game = Game::new();
        self.reset_view();
        self.started = true;
        self.replay = true;
        info!("FLATSPELL replay");
        info!("FLATSPELL room={}", self.game.room.name);
    }

    pub fn pause(&mut self) {
        self.paused = !self.paused;
        self.single_step = false;
        self.buttons = default();
        info!("FLATSPELL paused={}", self.paused);
    }

    fn step(&mut self) {
        if self.game.status != Status::Playing || (self.paused && !self.single_step) {
            return;
        }
        self.single_step = false;
        let action = if self.replay {
            route::input(&self.game)
        } else {
            self.buttons.take()
        };
        self.started |= action.axis != 0.
            || action.jump
            || action.attack
            || action.switch
            || action.crouch
            || action.upcast;
        let old = self.game.player;
        let buddy = self.game.buddy;
        let stars = self.game.stars;
        let room_index = self.game.room_index;
        self.game.step(action);
        if room_index != self.game.room_index {
            info!("FLATSPELL room={}", self.game.room.name);
            self.reset_view();
            return;
        }
        if self.game.status != Status::Playing {
            info!(
                "FLATSPELL {}",
                if self.game.status == Status::Won {
                    "won"
                } else {
                    "dead"
                }
            );
            self.paused = false;
            self.replay = false;
        }
        let p = self.game.player;
        if action.switch {
            info!("FLATSPELL active={}", NAMES[self.game.active]);
        }
        self.bursts.retain_mut(|burst| {
            burst.age += 1;
            burst.age < 26
        });
        let mut burst = |x, y, colour| {
            self.bursts.push(Burst {
                at: vec2(x, y),
                age: 0,
                colour,
            })
        };
        if action.switch {
            burst(p.x, p.y + 13., Color::srgb_u8(119, 255, 231));
        }
        if self.game.stars > stars {
            burst(p.x, p.y + 21., Color::srgb_u8(255, 218, 95));
        }
        if p.hp != old.hp {
            burst(p.x, p.y + 12., Color::srgb_u8(255, 93, 130));
        }
        if p.grounded && !old.grounded && old.vy < -100. {
            burst(p.x, p.y + 1., Color::srgba(1., 0.85, 0.64, 0.5));
        }
        follow(&mut self.trail, &mut self.companion, &self.game);
        let star = self.game.stars > stars;
        if self.game.buddy && !buddy {
            info!("FLATSPELL buddy=joined");
            burst(
                self.buddy.centre.x,
                self.buddy.centre.y,
                Color::srgb_u8(119, 255, 231),
            );
        }
        self.buddy.tick(&self.game, star);
        self.animation[0].tick(p, self.game.active, true, star, action.switch);
        self.animation[1].tick(
            self.companion,
            self.game.active ^ 1,
            false,
            star,
            action.switch,
        );
        let goal = (p.x - 192.).clamp(0., self.game.room.width - WIDTH);
        self.scroll = self.scroll.lerp(goal, 0.14);
        if self.game.unlocked() && self.game.room.exit - self.scroll < WIDTH - 17. {
            self.door_seen.get_or_insert(self.game.tick);
        }
    }
}

/// Keep the delayed vertical arc, but measure spacing even while in the air.
/// If the lead hasn't travelled far enough to make a gap, the companion
/// jumps from their own feet. Never pull them through a wall or snap on a turn.
fn follow(trail: &mut VecDeque<Player>, companion: &mut Player, game: &Game) {
    let lead = game.player;
    trail.push_back(lead);
    if trail.len() <= 12 {
        return;
    }
    let mut delayed = trail.pop_front().unwrap();
    let room = &game.room;
    let fits = |x: f32| {
        (7.0..=room.width - 7.).contains(&x)
            && !room
                .platforms
                .iter()
                .any(|b| b.solid && b.top() > delayed.y && x > b.x - 7. && x < b.x + b.w + 7.)
    };
    let gap = delayed.x - lead.x;
    let mut target = delayed.x;
    if gap.abs() < 26. {
        let side = if gap.abs() > 4. {
            gap.signum()
        } else if (companion.x - lead.x).abs() > 1. {
            (companion.x - lead.x).signum()
        } else {
            -lead.facing
        };
        // At the edge of a shelf, prefer the side on the same landing.
        let candidates = [lead.x + side * 26., lead.x - side * 26.];
        let supported = |x: f32| {
            !delayed.grounded
                || delayed.y == room.floor
                || room
                    .platforms
                    .iter()
                    .any(|b| b.top() == delayed.y && x >= b.x - 4. && x <= b.x + b.w + 4.)
        };
        if let Some(&x) = candidates.iter().find(|&&x| fits(x) && supported(x)) {
            target = x;
        }
    }
    let step = (target - companion.x).clamp(-4., 4.);
    delayed.x = companion.x + step;
    delayed.vx = step * 60.;
    if delayed.grounded {
        delayed.y = room
            .platforms
            .iter()
            .filter(|b| {
                b.top() <= delayed.y && b.x <= delayed.x + 5. && b.x + b.w >= delayed.x - 5.
            })
            .fold(room.floor, |y, b| y.max(b.top()));
    }
    *companion = delayed;
}

pub fn sample(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut session: ResMut<Session>,
) {
    use GamepadButton as Pad;
    use KeyCode::*;
    let pad = pads.iter().next();
    let held = |b| pad.is_some_and(|p| p.pressed(b));
    let tap = |b| pad.is_some_and(|p| p.just_pressed(b));
    let stick = pad.map_or(0., |p| p.left_stick().x);
    if keys.get_just_pressed().next().is_some() {
        session.using_pad = false;
    } else if stick.abs() > 0.18 || pad.is_some_and(|p| p.get_just_pressed().next().is_some()) {
        session.using_pad = true;
    }

    if keys.just_pressed(F3) {
        session.inspecting = !session.inspecting;
    }
    if keys.just_pressed(F4) {
        session.boxes = !session.boxes;
    }
    if keys.just_pressed(F8) {
        if session.replay {
            session.replay = false;
            session.buttons = default();
        } else {
            session.demo();
        }
        return;
    }
    let ended = session.game.status != Status::Playing;
    if keys.just_pressed(KeyR) || (ended && (keys.just_pressed(Enter) || tap(Pad::South))) {
        session.retry();
        return;
    }
    if ended {
        return;
    }
    if keys.any_just_pressed([Escape, KeyP]) || tap(Pad::Start) {
        session.pause();
    }
    if session.paused {
        session.single_step |= keys.just_pressed(Period);
        if !session.single_step {
            return;
        }
    }
    if session.replay {
        return;
    }
    let right = keys.any_pressed([KeyD, ArrowRight]) || held(Pad::DPadRight);
    let left = keys.any_pressed([KeyA, ArrowLeft]) || held(Pad::DPadLeft);
    let jump = [ArrowUp, KeyW];
    let down = [KeyS, ArrowDown];
    let duck = keys.any_pressed(down)
        || held(Pad::DPadDown)
        || pad.is_some_and(|p| p.left_stick().y < -0.6);
    let buttons = &mut session.buttons;
    buttons.held.axis = if left || right {
        f32::from(u8::from(right)) - f32::from(u8::from(left))
    } else if stick.abs() > 0.18 {
        stick
    } else {
        0.
    };
    buttons.held.jump_held = keys.any_pressed(jump) || held(Pad::South);
    buttons.held.attack = keys.pressed(Space) || held(Pad::West);
    buttons.held.switch |= keys.just_pressed(KeyJ) || tap(Pad::North);
    buttons.held.crouch = duck;
    buttons.held.upcast = keys.pressed(KeyE) || held(Pad::East);
    if keys.any_just_pressed(down) || tap(Pad::DPadDown) {
        info!("FLATSPELL crouch");
        buttons.tapped_down = true;
    }
    if keys.just_pressed(KeyE) || tap(Pad::East) {
        info!("FLATSPELL upcast");
        buttons.tapped_upcast = true;
    }
    if keys.any_just_pressed([KeyD, ArrowRight, KeyA, ArrowLeft]) {
        info!("FLATSPELL move");
    }
    if keys.any_just_pressed(jump) || tap(Pad::South) {
        info!("FLATSPELL jump");
        buttons.held.jump = true;
    }
    if keys.just_pressed(Space) || tap(Pad::West) {
        info!("FLATSPELL attack");
        buttons.tapped_cast = true;
    }
}

pub fn advance(mut session: ResMut<Session>) {
    session.step();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_standing_jump_keeps_both_takeoff_points_and_the_delayed_arc() {
        let mut s = Session::default();
        for _ in 0..30 {
            s.step();
        }
        let x = s.companion.x;
        let mut heights = Vec::new();
        s.buttons.held.jump = true;
        s.buttons.held.jump_held = true;
        for i in 0..90 {
            s.step();
            heights.push(s.game.player.y);
            assert!((x - s.companion.x).abs() < 0.1, "tick {i}");
            if i >= 12 {
                assert_eq!(s.companion.y, heights[i - 12]);
            }
        }
        assert!(heights[25] > 100.);
    }

    #[test]
    fn running_takeoff_does_not_teleport_the_follower() {
        let mut s = Session::default();
        s.buttons.held.axis = 1.;
        s.buttons.held.jump_held = true;
        for i in 0..82 {
            s.buttons.held.jump = i == 23;
            let x = s.companion.x;
            s.step();
            assert!((s.companion.x - x).abs() < 4.01);
            if i > 17 {
                assert!((s.companion.x - s.game.player.x).abs() >= 22.);
            }
        }
        assert_eq!(s.companion.y, s.game.room.platforms[0].top());
    }

    #[test]
    fn keyboard_mapping_and_short_special_taps_are_preserved() {
        use KeyCode::*;
        let mut app = App::new();
        app.init_resource::<Session>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, sample);
        for key in [KeyW, KeyA, KeyS, KeyJ, KeyE, Space] {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
        }
        app.update();
        let mut s = app.world_mut().resource_mut::<Session>();
        let action = s.buttons.take();
        assert_eq!(action.axis, -1.);
        assert!(
            action.jump
                && action.jump_held
                && action.attack
                && action.switch
                && action.upcast
                && action.crouch
        );
        assert!(!s.buttons.take().switch);
        s.buttons.tapped_down = true;
        s.buttons.tapped_upcast = true;
        s.buttons.held = default();
        let tap = s.buttons.take();
        assert!(tap.crouch && tap.upcast);
        assert!(!s.buttons.take().crouch && !s.buttons.take().upcast);
    }

    #[test]
    fn controller_drives_the_same_actions_including_pause_and_retry() {
        use GamepadButton as Pad;
        let mut app = App::new();
        app.init_resource::<Session>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, (sample, advance).chain());
        let mut device = Gamepad::default();
        device.analog_mut().set(GamepadAxis::LeftStickX, 0.12);
        let id = app.world_mut().spawn(device).id();
        app.update();
        {
            let s = app.world().resource::<Session>();
            assert_eq!(s.game.player.vx, 0.);
            assert!(!s.using_pad);
        }
        {
            let mut pad = app.world_mut().get_mut::<Gamepad>(id).unwrap();
            pad.analog_mut().set(GamepadAxis::LeftStickX, 0.65);
            for button in [Pad::South, Pad::North, Pad::West] {
                pad.digital_mut().press(button);
            }
        }
        app.update();
        {
            let s = app.world().resource::<Session>();
            assert!(s.using_pad);
            assert_eq!(s.game.active, 1);
            assert!(s.game.player.vx > 0. && s.game.player.vy > 0. && s.game.player.attack > 0);
        }
        {
            let mut pad = app.world_mut().get_mut::<Gamepad>(id).unwrap();
            pad.digital_mut().reset_all();
            pad.digital_mut().press(Pad::Start);
        }
        app.update();
        let stopped = app.world().resource::<Session>();
        assert!(stopped.paused);
        assert_eq!(stopped.game.tick, 2);
        {
            let mut pad = app.world_mut().get_mut::<Gamepad>(id).unwrap();
            pad.digital_mut().reset_all();
            pad.digital_mut().press(Pad::Start);
            pad.digital_mut().press(Pad::DPadLeft);
        }
        app.update();
        let resumed = app.world().resource::<Session>();
        assert!(!resumed.paused);
        assert_eq!(resumed.buttons.held.axis, -1.);
        assert_eq!(resumed.game.active, 1);
        app.world_mut().resource_mut::<Session>().game.status = Status::Dead;
        {
            let mut pad = app.world_mut().get_mut::<Gamepad>(id).unwrap();
            pad.digital_mut().reset_all();
            pad.digital_mut().press(Pad::South);
        }
        app.update();
        let s = app.world().resource::<Session>();
        assert_eq!(s.game.status, Status::Playing);
        assert!(s.game.player.grounded);
    }

    #[test]
    fn a_tap_survives_a_frame_without_a_tick_and_only_switches_once() {
        let mut s = Session::default();
        s.buttons.held.switch = true;
        s.buttons.held.jump = true;
        s.buttons.tapped_cast = true;
        s.step();
        assert_eq!(s.game.active, 1);
        assert!(s.game.player.vy > 0. && s.game.player.attack > 0);
        s.step();
        assert_eq!(s.game.active, 1);
        assert!(!s.buttons.take().jump);
    }

    #[test]
    fn pause_and_single_step_freeze_game_and_effects() {
        let mut s = Session::default();
        s.pause();
        s.step();
        assert_eq!(s.game.tick, 0);
        s.single_step = true;
        s.step();
        s.step();
        assert_eq!(s.game.tick, 1);
        let frame = s.animation[0].frame(0);
        for _ in 0..100 {
            s.step();
        }
        assert_eq!(frame, s.animation[0].frame(0));
        s.pause();
        s.step();
        assert_eq!(s.game.tick, 2);
    }

    #[test]
    fn replay_resets_tuning_and_reaches_the_final_door() {
        let mut s = Session::default();
        s.game.tuning.gravity = 200.;
        s.demo();
        for _ in 0..7400 {
            s.step();
            assert!((0.0..=s.game.room.width - WIDTH).contains(&s.scroll));
        }
        assert_eq!(s.game.status, Status::Won);
        s.retry();
        assert_eq!(s.game.room_index, 0);
        assert_eq!(s.game.status, Status::Playing);
    }
}
