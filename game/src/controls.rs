//! Sample the display-rate controls once. Consume each press once, even when
//! the display runs faster or slower than the fixed 60 Hz simulation.
use std::collections::VecDeque;

use crate::{
    HEIGHT, NAMES, WIDTH,
    animation::{Animator, Buddy},
    menu::{Menu, Page},
    route,
};
use bevy::prelude::*;
use flatspell::{Direction, Game, Input, Player, Status, Swing};

const FAST_FORWARD: [KeyCode; 2] = [KeyCode::ShiftLeft, KeyCode::ShiftRight];
const REPLAY_SPEED: u8 = 4;

#[derive(Default)]
struct Buttons {
    held: Input,
    guard: Guard,
    swings: VecDeque<Direction>,
    tapped_cast: bool,
    tapped_down: bool,
    tapped_upcast: bool,
}

/// Only the controls carried out of a menu wait for release. Walking and
/// fresh presses still work while another button is held.
#[derive(Default)]
struct Guard {
    jump: bool,
    cast: bool,
    crouch: bool,
    upcast: bool,
}

impl Buttons {
    fn take(&mut self) -> Input {
        let mut action = self.held;
        action.melee = self.swings.pop_front();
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
    pub visitors: flatspell::visitors::Visitors,
    pub menu: Menu,
    pub audio: crate::audio::Preferences,
    /// All fixed ticks since the last render, cleared once in PreUpdate.
    pub events: Vec<flatspell::GameEvent>,
    new_swing: Option<Swing>,
    frame_start: u64,
    pub replay: bool,
    pub inspecting: bool,
    pub boxes: bool,
    pub single_step: bool,
    pub scroll: f32,
    pub lift: f32,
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
            visitors: default(),
            animation: default(),
            buddy: default(),
            game,
            menu: default(),
            audio: default(),
            events: default(),
            new_swing: None,
            frame_start: 0,
            replay: false,
            inspecting: false,
            boxes: false,
            single_step: false,
            scroll: 0.,
            lift: 0.,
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
    fn begin_frame(&mut self) {
        self.events.clear();
        self.new_swing = None;
        self.frame_start = self.game.tick;
    }

    /// On slow displays a whole swing can start and finish between two
    /// pictures. Show the extended arm once, without extending contact.
    pub(crate) fn leader_for_display(&self) -> Player {
        let mut p = self.game.player;
        if let Some(s) = self.new_swing
            && p.swing.is_none_or(|s| s.age >= flatspell::STRIKE_TICKS)
        {
            p.swing = Some(Swing { age: 3, ..s });
        }
        p
    }

    pub(crate) fn flash_age(&self, age: u16) -> u64 {
        let age = u64::from(age);
        if age < self.game.tick.saturating_sub(self.frame_start) {
            age.min(3)
        } else {
            age
        }
    }

    /// The ground path fits the original view. Blend in above a normal hop
    /// and look below the leader during a descent, ahead of the next step.
    fn view_goal(&self) -> f32 {
        let p = self.game.player;
        let rise = ((p.y - 166.) / 56.).clamp(0., 1.);
        let ease = rise * rise * (3. - 2. * rise);
        let fall = (-p.vy / 480.).clamp(0., 1.);
        ((p.y - 111. - 24. * fall) * ease).clamp(0., self.game.room.height - HEIGHT)
    }

    fn track_height(&mut self) {
        let feet = self.game.player.y;
        let goal = self.view_goal();
        let mut next = self.lift.lerp(goal, 0.145);
        // The partner follows twelve ticks behind. Reserve space for both
        // on a long fall, without letting the leader drop under the controls.
        let mut top = (feet - 178.).max(self.companion.y - 192.);
        if self.game.buddy {
            top = top.max(self.buddy.centre.y - 207.);
        }
        next = next.max(top).min(feet - 38.);
        self.lift = if next < 0.25 {
            0.
        } else {
            next.min(self.game.room.height - HEIGHT)
        };
    }

    pub(crate) fn reset_view(&mut self) {
        self.frame_start = self.game.tick;
        self.new_swing = None;
        self.menu.intro.arrival = 0;
        self.lift = self.view_goal();
        self.scroll = (self.game.player.x - 180.).clamp(0., self.game.room.width - WIDTH);
        self.door_seen = None;
        self.buddy = Buddy::at_spawn(&self.game);
        self.visitors = flatspell::visitors::Visitors::in_room(&self.game.room);
        self.trail.clear();
        self.bursts.clear();
        self.companion = self.game.player;
        self.companion.x = (self.game.player.x - 27.).max(9.);
        self.animation = [
            Animator::at_x(self.game.player.x),
            Animator::at_x(self.companion.x),
        ];
        self.buttons = default();
        self.single_step = false;
        self.menu.close();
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
        self.remember();
        info!("FLATSPELL room={}", self.game.room.name);
    }

    pub fn demo(&mut self) {
        // Replay the same authored jumps even after experimenting with gravity.
        self.remember();
        self.menu.practice = true;
        self.game = Game::new();
        self.reset_view();
        self.started = true;
        self.replay = true;
        info!("FLATSPELL replay");
        info!("FLATSPELL room={}", self.game.room.name);
    }

    pub fn conversation(&self) -> &'static [crate::dialogue::Line] {
        crate::dialogue::lines(&self.game.room.name, self.game.buddy)
    }

    fn report_line(&self) {
        let lines = self.conversation();
        let n = self.menu.talk_line;
        info!(
            "FLATSPELL talk={} line={}/{} speaker={} tick={}",
            self.game.room.name,
            n + 1,
            lines.len(),
            lines[n].speaker,
            self.game.tick
        );
    }

    fn end_talk(&mut self) {
        self.menu.close();
        info!("FLATSPELL talk=closed");
    }

    fn talk(&mut self) {
        self.buttons = default();
        self.single_step = false;
        self.game.player.cancel_buffered_jump();
        self.menu.talk_line = 0;
        self.menu.line_started = self.menu.clock;
        self.menu.open(Page::Talk);
        self.report_line();
    }

    pub(crate) fn advance_talk(&mut self, skip: bool) {
        if skip || self.menu.talk_line + 1 == self.conversation().len() {
            self.end_talk();
        } else {
            self.menu.talk_line += 1;
            self.menu.line_started = self.menu.clock;
            self.report_line();
        }
    }

    pub fn pause(&mut self) {
        match self.menu.page {
            None => {
                self.remember();
                self.menu.open(Page::Pause);
            }
            Some(Page::Pause) => self.menu.close(),
            _ => return,
        }
        self.single_step = false;
        self.buttons = default();
        info!("FLATSPELL paused={}", self.paused());
    }

    /// Choose sustained moments in the input-only demo for both GPU checks.
    pub fn obstacle(&self) -> Option<&'static str> {
        use flatspell::{HazardFrame, HazardKind};
        let g = &self.game;
        g.room.hazards.iter().find_map(|h| {
            let centre = h.x + h.w * 0.5;
            if !(36.0..WIDTH - 36.).contains(&(centre - self.scroll)) {
                return None;
            }
            let dx = centre - g.player.x;
            match (h.kind, h.frame(g.tick)) {
                (HazardKind::Rail { .. }, HazardFrame::Active(b))
                    if g.player.slide_ticks > 0 && (g.player.x - b.x - b.w * 0.5).abs() < 20. =>
                {
                    Some("rail")
                }
                (HazardKind::Tap { .. }, HazardFrame::Drip(t)) if t > 0.36 => Some("tap-warning"),
                (HazardKind::Tap { .. }, HazardFrame::Active(b)) if b.h == h.h => Some("tap-flow"),
                (HazardKind::Tap { .. }, HazardFrame::Dry) if dx.abs() < 18. => Some("tap-safe"),
                _ => None,
            }
        })
    }

    fn step(&mut self) {
        if self.menu.page == Some(Page::Intro) {
            let scene = &mut self.menu.intro;
            if !scene.paused {
                scene.elapsed = scene.elapsed.wrapping_add(1);
            }
            return;
        }
        if self.paused() {
            self.menu.clock = self.menu.clock.wrapping_add(1);
        }
        if self.game.status != Status::Playing || (self.paused() && !self.single_step) {
            return;
        }
        self.single_step = false;
        self.menu.intro.arrival = self.menu.intro.arrival.saturating_sub(1);
        let previous = if self.replay { self.obstacle() } else { None };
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
            || action.upcast
            || action.melee.is_some();
        let old = self.game.player;
        let buddy = self.game.buddy;
        let stars = self.game.stars;
        let opened = self.game.opened.len();
        let room_index = self.game.room_index;
        self.game
            .step_with_events(action, |event| self.events.push(event));
        if self.replay
            && let Some(signal) = self.game.replay_signal()
        {
            info!("FLATSPELL enemies={signal}");
        }
        if room_index != self.game.room_index
            || self.game.status != Status::Playing
            || (self.started && self.game.tick.is_multiple_of(120))
            || self.game.buddy != buddy
            || self.game.stars != stars
            || self.game.opened.len() != opened
        {
            self.remember();
        }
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
            self.inspecting = false;
            self.menu.open(if self.game.status == Status::Won {
                Page::Won
            } else {
                Page::Dead
            });
            self.replay = false;
        }
        let g = &self.game;
        self.visitors.advance(g, |event| {
            let action = match event {
                flatspell::GameEvent::Flutter => "page event=scatter",
                flatspell::GameEvent::Squeak => "duck event=bob",
                _ => unreachable!("Only visitors emit these cues"),
            };
            info!("FLATSPELL visitor={action} tick={}", g.tick);
            self.events.push(event);
        });
        let p = self.game.player;
        if action.switch || p.slamming || p.slammed {
            self.new_swing = None;
        }
        if let Some(swing) = p.swing.filter(|s| s.age == 0) {
            self.new_swing = Some(swing);
            info!(
                "FLATSPELL melee={} direction={:?} recharge={} reserve={} tick={}",
                NAMES[self.game.active],
                swing.direction,
                p.cooldown,
                p.reserve_cooldown,
                self.game.tick
            );
        }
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
        self.animation[0].ride(old, g);
        self.animation[1].ride(self.companion, g);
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
        self.buddy.tick(&self.game, star, action.switch);
        let walking_low = self.animation[0].sneaking();
        self.animation[0].tick(p, self.game.active, true, star, action.switch);
        if walking_low != self.animation[0].sneaking() {
            info!(
                "FLATSPELL sneak={} lead={} x={:.2} hp={}",
                self.animation[0].sneaking(),
                g.active,
                p.x,
                p.hp
            );
        }
        self.animation[1].tick(
            self.companion,
            self.game.active ^ 1,
            false,
            star,
            action.switch,
        );
        let goal = (p.x - 192.).clamp(0., self.game.room.width - WIDTH);
        self.scroll = self.scroll.lerp(goal, 0.14);
        self.track_height();
        if self.replay
            && let Some(label) = self.obstacle()
            && Some(label) != previous
        {
            info!("FLATSPELL obstacle={label}");
        }
        if self.game.unlocked() && self.game.room.exit - self.scroll < WIDTH - 17. {
            self.door_seen.get_or_insert(self.game.tick);
        }
    }
}

/// Keep the delayed vertical arc, but measure spacing even while in the air.
/// If the lead hasn't travelled far enough to make a gap, the companion
/// jumps from their own feet. Never pull them through a wall or snap on a turn.
fn follow(trail: &mut VecDeque<Player>, companion: &mut Player, game: &Game) {
    const LAG: usize = 12;
    let lead = game.player;
    let room = &game.room;
    let carried = companion.carried_x(room, game.tick.saturating_sub(1), game.tick);
    trail.push_back(lead);
    if trail.len() <= LAG {
        companion.x = carried;
        return;
    }
    let mut delayed = trail.pop_front().unwrap();
    // Compare the gap at the current basket position. Otherwise every change
    // of direction looks like the follower should walk to the other side.
    delayed.x = delayed.carried_x(room, game.tick.saturating_sub(LAG as u64), game.tick);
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
                || room.platforms_at(game.tick).any(|b| {
                    b.top() == delayed.y
                        && x > b.x - flatspell::PLAYER_WIDTH * 0.5
                        && x < b.x + b.w + flatspell::PLAYER_WIDTH * 0.5
                })
        };
        if let Some(&x) = candidates.iter().find(|&&x| fits(x) && supported(x)) {
            target = x;
        }
    }
    let step = (target - companion.x).clamp(-4., 4.);
    delayed.x = companion.x + step;
    delayed.vx = (delayed.x - carried) * 60.;
    // Follow the actual recorded contact height. Re-sampling at the
    // smoothed x could teleport the partner to the floor for a single
    // tick at the edge of a one-way ledge.
    *companion = delayed;
}

pub fn sample(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    windows: Query<&Window>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    touches: Option<Res<Touches>>,
    mut session: ResMut<Session>,
) {
    use GamepadButton as Pad;
    use KeyCode::*;
    session.begin_frame();
    let pad = pads.iter().next();
    let held = |b| pad.is_some_and(|p| p.pressed(b));
    let tap = |b| pad.is_some_and(|p| p.just_pressed(b));
    let stick = pad.map_or(0., |p| p.left_stick().x);
    if !session.paused() {
        // Entering a menu with the stick held must leave its first action focused.
        session.menu.tilted = pad.is_some_and(|p| p.left_stick().abs().max_element() > 0.28);
    }
    #[cfg(target_arch = "wasm32")]
    if session.menu.page == Some(Page::Files) && crate::web_save::server_open() {
        return;
    }
    if keys.get_just_pressed().next().is_some() {
        session.using_pad = false;
    } else if pad.is_some_and(|p| {
        p.left_stick().abs().max_element() > 0.18 || p.get_just_pressed().next().is_some()
    }) {
        session.using_pad = true;
    }

    if keys.just_pressed(KeyM) {
        session.audio.toggle(true);
    }
    if keys.just_pressed(KeyN) {
        session.audio.toggle(false);
    }
    let talking = session.menu.page == Some(Page::Talk);
    let pause = keys.just_pressed(KeyP) || tap(Pad::Start);
    if talking && pause {
        session.end_talk();
        session.pause();
        return;
    }
    if keys.just_pressed(F3) && matches!(session.menu.page, None | Some(Page::Pause)) {
        session.inspecting = !session.inspecting;
    }
    if !talking && session.menu.page != Some(Page::Intro) && keys.just_pressed(F4) {
        session.boxes = !session.boxes;
        info!("FLATSPELL boxes={}", session.boxes);
    }
    if !talking
        && keys.just_pressed(F8)
        && !matches!(
            session.menu.page,
            Some(Page::Confirm(_) | Page::Notes | Page::Intro)
        )
    {
        if session.replay {
            session.replay = false;
            session.buttons = default();
        } else {
            session.demo();
        }
        return;
    }
    if keys.just_pressed(KeyR) && matches!(session.menu.page, None | Some(Page::Pause | Page::Dead))
    {
        session.retry();
        return;
    }
    if session.menu.page == Some(Page::Pause) && (pause || keys.just_pressed(Escape)) {
        session.pause();
    } else if session.paused() {
        if session.menu.page == Some(Page::Pause) && keys.just_pressed(Period) {
            session.single_step = true;
        }
        let touch = touches
            .as_ref()
            .and_then(|t| t.iter_just_pressed().next())
            .map(|input| input.position());
        let click = touch.is_some() || mouse.is_some_and(|m| m.just_pressed(MouseButton::Left));
        let point = windows.iter().next().and_then(|window| {
            touch
                .or_else(|| window.cursor_position())
                .and_then(|pos| crate::menu::pointer(window, pos))
        });
        if !session.inspecting {
            session.menu_input(&keys, pad, point, click);
        }
        return;
    } else if pause || keys.just_pressed(Escape) {
        session.pause();
        return;
    }
    if session.replay {
        if keys.any_just_pressed(FAST_FORWARD) {
            info!("FLATSPELL fast_forward={REPLAY_SPEED}");
        }
        return;
    }
    if !session.inspecting && (keys.just_pressed(KeyT) || tap(Pad::LeftTrigger)) {
        session.talk();
        return;
    }
    let right = keys.any_pressed([KeyD, ArrowRight]) || held(Pad::DPadRight);
    let left = keys.any_pressed([KeyA, ArrowLeft]) || held(Pad::DPadLeft);
    let jump = [ArrowUp, KeyW];
    let down = [KeyS, ArrowDown];
    let duck = keys.any_pressed(down)
        || held(Pad::DPadDown)
        || pad.is_some_and(|p| p.left_stick().y < -0.6);
    let leaving_menu = std::mem::take(&mut session.menu.guard);
    let buttons = &mut session.buttons;
    let allow = |blocked: &mut bool, pressed: bool, tapped: bool| {
        *blocked = (leaving_menu || *blocked) && pressed && !tapped;
        pressed && !*blocked
    };
    let jump_pressed = keys.any_just_pressed(jump) || tap(Pad::South);
    let cast_pressed = keys.just_pressed(Space) || tap(Pad::West);
    let down_pressed = keys.any_just_pressed(down) || tap(Pad::DPadDown);
    let upcast_pressed = keys.just_pressed(KeyE) || tap(Pad::East);
    buttons.held.axis = if left || right {
        f32::from(u8::from(right)) - f32::from(u8::from(left))
    } else if stick.abs() > 0.18 {
        stick
    } else {
        0.
    };
    buttons.held.jump_held = allow(
        &mut buttons.guard.jump,
        keys.any_pressed(jump) || held(Pad::South),
        jump_pressed,
    );
    buttons.held.attack = allow(
        &mut buttons.guard.cast,
        keys.pressed(Space) || held(Pad::West),
        cast_pressed,
    );
    buttons.held.switch |= keys.just_pressed(KeyQ) || tap(Pad::North);
    // Aim at press time. More than one tap can arrive between fixed ticks.
    for (key, direction) in [
        (KeyJ, Direction::Forward),
        (KeyI, Direction::Up),
        (KeyK, Direction::Down),
    ] {
        if keys.just_pressed(key) {
            buttons.swings.push_back(direction);
        }
    }
    if tap(Pad::RightTrigger) {
        let aim = pad.map_or(0., |p| p.right_stick().y);
        buttons.swings.push_back(if aim > 0.55 {
            Direction::Up
        } else if aim < -0.55 {
            Direction::Down
        } else {
            Direction::Forward
        });
    }
    buttons.held.crouch = allow(&mut buttons.guard.crouch, duck, down_pressed);
    buttons.held.upcast = allow(
        &mut buttons.guard.upcast,
        keys.pressed(KeyE) || held(Pad::East),
        upcast_pressed,
    );
    if down_pressed {
        info!("FLATSPELL crouch");
        buttons.tapped_down = true;
    }
    if upcast_pressed {
        info!("FLATSPELL upcast");
        buttons.tapped_upcast = true;
    }
    if keys.any_just_pressed([KeyD, ArrowRight, KeyA, ArrowLeft]) {
        info!("FLATSPELL move");
    }
    if jump_pressed {
        info!("FLATSPELL jump");
        buttons.held.jump = true;
    }
    if cast_pressed {
        info!("FLATSPELL attack");
        buttons.tapped_cast = true;
    }
}

pub fn advance(mut session: ResMut<Session>, keys: Res<ButtonInput<KeyCode>>) {
    // Hold Shift to skim the demo. Sample the route anew on each normal
    // 60 Hz tick, retaining every cue and contact for this display frame.
    let steps = if session.replay && !session.paused() && keys.any_pressed(FAST_FORWARD) {
        REPLAY_SPEED
    } else {
        1
    };
    for _ in 0..steps {
        session.step();
        if !session.replay || session.paused() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title() -> Session {
        let mut s = Session::default();
        s.menu.open(Page::Title);
        s
    }

    #[test]
    fn title_and_pause_capture_inputs_until_confirm_is_released() {
        use KeyCode::*;
        let mut app = App::new();
        app.insert_resource(title())
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, (sample, advance).chain());
        let key = |app: &mut App, key| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();
        };
        key(&mut app, KeyS);
        key(&mut app, Enter);
        assert_eq!(
            app.world().resource::<Session>().menu.page,
            Some(Page::Rooms)
        );
        assert_eq!(app.world().resource::<Session>().game.tick, 0);
        key(&mut app, Escape);
        key(&mut app, KeyW);
        key(&mut app, Space);
        assert_eq!(
            app.world().resource::<Session>().menu.page,
            Some(Page::Intro)
        );
        for _ in &crate::opening::script().beats {
            key(&mut app, Space);
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        for _ in 0..35 {
            app.update();
        }
        let s = app.world().resource::<Session>();
        assert!(!s.paused());
        assert!(
            s.game.projectiles.is_empty() && s.game.player.attack == 0 && s.game.player.grounded
        );
        let x = s.game.player.x;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyD);
        app.update();
        let s = app.world().resource::<Session>();
        assert!(s.game.player.x > x && s.game.player.attack == 0);
        key(&mut app, KeyP);
        let tick = app.world().resource::<Session>().game.tick;
        key(&mut app, KeyS);
        key(&mut app, KeyS);
        key(&mut app, Enter);
        assert_eq!(
            app.world().resource::<Session>().menu.page,
            Some(Page::Rooms)
        );
        key(&mut app, Escape);
        let s = app.world().resource::<Session>();
        assert_eq!(s.menu.page, Some(Page::Pause));
        assert_eq!(s.game.tick, tick);
        assert_eq!(s.menu.focus, 2);
    }

    #[test]
    fn confirming_a_defeated_campaign_respawns_without_casting() {
        let mut s = title();
        let mut defeated = Game::new();
        defeated.status = Status::Dead;
        defeated.player.hp = 0;
        s.menu.slot.current = Some(defeated);
        let mut app = App::new();
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::Space);
        app.insert_resource(s)
            .insert_resource(keys)
            .add_systems(Update, (sample, advance).chain());
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        for _ in 0..30 {
            app.update();
            let s = app.world().resource::<Session>();
            assert!(!s.paused() && s.game.status == Status::Playing);
            assert!(s.game.player.attack == 0 && s.game.projectiles.is_empty());
        }
    }

    #[test]
    fn held_cast_does_not_block_movement_or_jumping_through_a_door() {
        use KeyCode::*;
        let mut s = Session::default();
        s.game.stars = flatspell::STARS_PER_ROOM;
        s.game.player.x = s.game.room.exit;
        let mut app = App::new();
        let mut keys = ButtonInput::default();
        keys.press(KeyD);
        keys.press(Space);
        app.insert_resource(s)
            .insert_resource(keys)
            .add_systems(Update, (sample, advance).chain());
        app.update();
        let s = app.world().resource::<Session>();
        assert_eq!(s.game.room_index, 1);
        let x = s.game.player.x;
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.clear();
        keys.press(KeyW);
        app.update();
        let s = app.world().resource::<Session>();
        assert!(s.game.player.x > x && !s.game.player.grounded);
        assert!(s.game.player.attack > 0);
    }

    #[test]
    fn controller_stick_needs_a_fresh_tilt_and_south_selects_only_once() {
        let mut s = title();
        let mut device = Gamepad::default();
        device.analog_mut().set(GamepadAxis::LeftStickY, -0.65);
        let input = ButtonInput::default();
        for _ in 0..14 {
            s.menu_input(&input, Some(&device), None, false);
        }
        assert_eq!(s.menu.focus, 1);
        device.digital_mut().press(GamepadButton::South);
        s.menu_input(&input, Some(&device), None, false);
        assert_eq!(s.menu.page, Some(Page::Rooms));
        device.digital_mut().reset_all();
        device.analog_mut().set(GamepadAxis::LeftStickY, 0.);
        s.menu_input(&input, Some(&device), None, false);
        device.digital_mut().press(GamepadButton::DPadRight);
        s.menu_input(&input, Some(&device), None, false);
        device.digital_mut().reset_all();
        device.digital_mut().press(GamepadButton::South);
        s.menu_input(&input, Some(&device), None, false);
        assert!(s.menu.practice && !s.paused());
        assert_eq!(s.game.room_index, 1);
        assert_eq!(s.game.player.attack, 0);
    }

    #[test]
    fn practice_replay_and_takeover_never_replace_the_campaign() {
        use crate::menu::Action::*;
        let mut s = title();
        s.choose(Start);
        s.choose(Back);
        s.buttons.held.switch = true;
        s.buttons.held.axis = 1.;
        for _ in 0..16 {
            s.step();
        }
        s.pause();
        let saved = s.game.save_json().unwrap();
        for index in 0..flatspell::ROOM_COUNT {
            s.choose(Rooms);
            s.choose(Practice(index));
            assert_eq!(s.game.room_index, index);
            assert_eq!(s.scroll, 0.);
            assert!(s.buttons.held.axis == 0. && s.trail.is_empty() && s.bursts.is_empty());
            assert!(s.companion.x < s.game.player.x);
            for _ in 0..155 {
                s.step();
            }
            s.pause();
        }
        s.demo();
        for _ in 0..160 {
            s.step();
        }
        s.replay = false;
        for _ in 0..130 {
            s.step();
        }
        s.pause();
        s.choose(Title);
        assert_eq!(
            s.menu.slot.current.as_ref().unwrap().save_json().unwrap(),
            saved
        );
        s.choose(Continue);
        assert!(!s.menu.practice);
        assert_eq!(s.game.save_json().unwrap(), saved);
    }

    #[test]
    fn destructive_choices_default_to_cancel_and_backup_is_restorable() {
        use crate::menu::Action::*;
        let mut s = title();
        s.choose(Start);
        s.choose(Back);
        s.buttons.held.switch = true;
        s.step();
        s.pause();
        s.choose(Title);
        s.choose(Start);
        assert_eq!(s.menu.page, Some(Page::Confirm(Start)));
        assert_eq!(s.menu.buttons()[s.menu.focus].action, Back);
        s.choose(Back);
        assert_eq!(s.menu.slot.current.as_ref().unwrap().active, 1);
        s.choose(Start);
        s.choose(Confirm);
        assert_eq!(s.menu.page, Some(Page::Intro));
        assert!(!s.menu.intro.preview);
        assert_eq!(s.menu.slot.current.as_ref().unwrap().active, 0);
        assert_eq!(s.menu.slot.backup.as_ref().unwrap().active, 1);
        s.choose(Back);
        assert_eq!(s.game.active, 0);
        s.pause();
        s.choose(Title);
        s.choose(Files);
        s.choose(Restore);
        s.choose(Confirm);
        assert_eq!(s.game.active, 1);
        assert_eq!(s.menu.slot.backup.as_ref().unwrap().active, 0);
    }

    #[test]
    fn mouse_hit_tests_exclude_letterbox_bars() {
        let mut window = Window::default();
        window.resolution.set(900., 900.);
        assert_eq!(
            crate::menu::pointer(&window, vec2(450., 450.)),
            Some(vec2(240., 135.))
        );
        assert_eq!(crate::menu::pointer(&window, vec2(450., 150.)), None);
        let mut s = title();
        let input = ButtonInput::default();
        s.menu_input(&input, None, Some(vec2(365., 171.)), true);
        assert_eq!(s.menu.page, Some(Page::Rooms));
        s.menu_input(&input, None, Some(vec2(240., 134.)), true);
        assert_eq!(s.game.room_index, 1);
        assert!(s.menu.practice && !s.paused());
    }

    #[test]
    fn crouching_riders_keep_their_feet_planted_until_they_walk() {
        let mut s = title();
        s.choose(crate::menu::Action::Practice(4));
        let pot = s
            .game
            .room
            .platforms
            .iter()
            .find(|p| matches!(p.kind, flatspell::PlatformKind::Planter { .. }))
            .copied()
            .unwrap();
        s.game.player.x = pot.at(0).x + pot.w / 2.;
        s.game.player.y = pot.top();
        s.reset_view();
        s.buttons.held.crouch = true;
        for tick in 1..=350 {
            s.step();
            assert!(s.game.player.grounded && s.game.player.crouching);
            assert_eq!(s.game.player.y, pot.top());
            if tick > 14 {
                assert!((s.game.player.x - s.companion.x - 26.).abs() < 0.001);
                assert!(s.companion.crouching && s.companion.vx.abs() < 0.06);
                assert!(s.animation.iter().all(|a| !a.sneaking()));
            }
        }
        s.buttons.held.axis = 1.;
        s.step();
        assert!(s.animation[0].sneaking());
    }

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
        for key in [KeyW, KeyA, KeyS, KeyQ, KeyE, Space] {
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
    fn slow_frames_show_each_strike_once_without_extending_its_hit_window() {
        for ticks in [1, 4, 6, 12, 15] {
            let mut s = Session::default();
            s.begin_frame();
            s.buttons.swings.push_back(Direction::Up);
            for _ in 0..ticks {
                s.step();
            }
            let visible = s.leader_for_display().swing.unwrap();
            assert_eq!(visible.direction, Direction::Up);
            assert!(visible.age < flatspell::STRIKE_TICKS);
            assert_eq!(s.game.player.strike_bounds().is_some(), ticks <= 5);
            assert_eq!(s.game.player.swing.is_some(), ticks <= 12);
            assert!(s.flash_age(ticks - 1) <= 3);
            s.begin_frame();
            assert_eq!(s.leader_for_display().swing, s.game.player.swing);
            assert_eq!(s.flash_age(ticks - 1), u64::from(ticks - 1));
        }
    }

    #[test]
    fn every_tap_is_consumed_even_between_ticks_and_pause_drops_pending_attacks() {
        use KeyCode::*;
        let mut app = talk_app(Session::default());
        for key in [KeyJ, KeyI, KeyJ] {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.world_mut().run_schedule(PreUpdate);
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        for direction in [Direction::Forward, Direction::Up, Direction::Forward] {
            app.update();
            let s = app.world().resource::<Session>();
            let swing = s.game.player.swing.unwrap();
            assert_eq!((swing.direction, swing.age), (direction, 0));
            assert!(s.started);
        }
        app.update();
        assert_eq!(
            app.world()
                .resource::<Session>()
                .game
                .player
                .swing
                .unwrap()
                .age,
            1
        );
        talk_press(&mut app, &[KeyP], &[]);
        let frozen = app.world().resource::<Session>().game.save_json().unwrap();
        talk_press(&mut app, &[KeyI], &[]);
        for _ in 0..60 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<Session>().game.save_json().unwrap(),
            frozen
        );
        talk_press(&mut app, &[KeyP], &[]);
        let p = app.world().resource::<Session>().game.player;
        assert_eq!(p.swing.unwrap().age, 2);
        assert_eq!(p.cooldown, 0);
        talk_press(&mut app, &[KeyW, KeyK], &[]);
        assert_eq!(
            app.world()
                .resource::<Session>()
                .game
                .player
                .swing
                .unwrap()
                .direction,
            Direction::Down
        );
    }

    #[test]
    fn right_bumper_aims_independently_of_movement_and_slam() {
        use GamepadButton::*;
        let mut app = talk_app(Session::default());
        talk_press(&mut app, &[], &[South, West]);
        for (y, expected) in [
            (0.25, Direction::Forward),
            (0.9, Direction::Up),
            (-0.9, Direction::Down),
        ] {
            let mut pads = app.world_mut().query::<&mut Gamepad>();
            pads.single_mut(app.world_mut())
                .unwrap()
                .analog_mut()
                .set(GamepadAxis::RightStickY, y);
            talk_press(&mut app, &[], &[DPadLeft, RightTrigger]);
            let s = app.world().resource::<Session>();
            let p = s.game.player;
            assert_eq!(p.swing.unwrap().direction, expected);
            assert!(p.cooldown > 0 && p.vx < 0. && p.vy > 0. && s.using_pad);
            app.update();
            assert_eq!(
                app.world()
                    .resource::<Session>()
                    .game
                    .player
                    .swing
                    .unwrap()
                    .age,
                1
            );
        }
    }

    #[test]
    fn q_switches_once_while_held_or_tapped_even_in_midair() {
        use KeyCode::*;
        let mut app = App::new();
        app.insert_resource(title())
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, (sample, advance).chain());
        let frame = |app: &mut App, down: &[KeyCode], up: &[KeyCode]| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.clear();
            for &key in down {
                keys.press(key);
            }
            for &key in up {
                keys.release(key);
            }
            app.update();
        };
        frame(&mut app, &[Enter], &[Enter]);
        frame(&mut app, &[Escape], &[Escape]);
        frame(&mut app, &[KeyJ, KeyD, KeyW, Space], &[KeyJ]);
        let first = &app.world().resource::<Session>().game;
        assert_eq!(first.active, 0);
        assert!(!first.player.grounded && first.player.cooldown > 0);
        let mut expected = first.clone();
        for i in 0..8 {
            frame(&mut app, if i == 0 { &[KeyQ] } else { &[] }, &[]);
            expected.step(Input {
                switch: i == 0,
                axis: 1.,
                jump_held: true,
                attack: true,
                ..default()
            });
            let actual = &app.world().resource::<Session>().game;
            assert_eq!(actual.active, 1);
            assert_eq!(actual.save_json().unwrap(), expected.save_json().unwrap());
        }
        frame(&mut app, &[KeyP], &[KeyQ, KeyP, KeyD, KeyW, Space]);
        assert!(app.world().resource::<Session>().paused());
        frame(&mut app, &[KeyQ], &[]);
        frame(&mut app, &[Enter], &[Enter]);
        frame(&mut app, &[], &[KeyQ]);
        assert_eq!(app.world().resource::<Session>().game.active, 1);
        frame(&mut app, &[KeyQ], &[KeyQ]);
        frame(&mut app, &[], &[]);
        assert_eq!(app.world().resource::<Session>().game.active, 0);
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
        assert!(stopped.paused());
        assert_eq!(stopped.game.tick, 2);
        {
            let mut pad = app.world_mut().get_mut::<Gamepad>(id).unwrap();
            pad.digital_mut().reset_all();
            pad.digital_mut().press(Pad::Start);
            pad.digital_mut().press(Pad::DPadLeft);
        }
        app.update();
        let resumed = app.world().resource::<Session>();
        assert!(!resumed.paused());
        assert_eq!(resumed.buttons.held.axis, -1.);
        assert_eq!(resumed.game.active, 1);
        let mut ended = app.world_mut().resource_mut::<Session>();
        ended.game.status = Status::Dead;
        ended.menu.open(Page::Dead);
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
    fn visitor_pause_preserves_scatter_without_repeating_sound_and_retry_restores_paper() {
        use flatspell::{GameEvent::Flutter, visitors::Pose};
        let mut s = Session::default();
        s.buttons.swings.push_back(Direction::Forward);
        for _ in 0..8 {
            s.step();
        }
        let frame = s.visitors.actors[0].at(s.game.tick).unwrap();
        assert_eq!(frame.pose, Pose::Scatter { age: 7 });
        assert_eq!(s.events.iter().filter(|&&e| e == Flutter).count(), 1);
        s.begin_frame();
        s.pause();
        for _ in 0..160 {
            s.step();
        }
        assert_eq!(s.visitors.actors[0].at(s.game.tick), Some(frame));
        assert!(s.events.is_empty());
        s.pause();
        for _ in 0..60 {
            s.step();
        }
        assert!(s.visitors.actors[0].at(s.game.tick).is_none());
        assert!(!s.events.contains(&Flutter));
        s.retry();
        assert_eq!(
            s.visitors.actors[0].at(s.game.tick).unwrap().pose,
            Pose::Rest
        );
    }

    #[test]
    fn pause_holds_the_rail_and_water_at_their_current_contact_bounds() {
        use flatspell::HazardKind;
        for index in [1, 2] {
            let mut s = Session {
                game: Game::practice(index).unwrap(),
                ..Session::default()
            };
            let h = *s
                .game
                .room
                .hazards
                .iter()
                .find(|h| matches!(h.kind, HazardKind::Rail { .. } | HazardKind::Tap { .. }))
                .unwrap();
            s.game.tick = 43;
            let frame = h.frame(43);
            assert!(frame.contact().is_some());
            s.pause();
            for _ in 0..180 {
                s.step();
                assert_eq!(h.frame(s.game.tick), frame);
            }
            s.single_step = true;
            s.step();
            assert_eq!(h.frame(s.game.tick), h.frame(44));
            assert_ne!(h.frame(s.game.tick), frame);
            s.pause();
            s.step();
            assert_eq!(s.game.tick, 45);
        }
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
    fn the_party_stays_in_view_during_swaps_reversals_and_long_falls() {
        let mut s = Session::default();
        s.demo();
        let mut highest = 0f32;
        for _ in 0..flatspell::ROOM_COUNT * 2700 {
            let old = s.lift;
            let previous = s.game.room_index;
            s.step();
            if previous == s.game.room_index {
                assert!(
                    (s.lift - old).abs() < 17.,
                    "Camera jump {} to {} at {:?}",
                    old,
                    s.lift,
                    s.game.player
                );
            } else {
                assert_eq!(s.lift, 0.);
            }
            assert!((0. ..=s.game.room.height - HEIGHT).contains(&s.lift));
            highest = highest.max(s.lift);
            for p in [s.game.player, s.companion] {
                assert!(
                    (21. ..=193.).contains(&(p.y - s.lift)),
                    "Lost hero at ({}, {}), camera {}",
                    p.x,
                    p.y,
                    s.lift
                );
            }
            if s.game.buddy {
                assert!(
                    (30. ..=218.).contains(&(s.buddy.centre.y - s.lift)),
                    "Lost Buddy at {} from {}",
                    s.buddy.centre.y,
                    s.lift
                );
            }
            if s.game.status == Status::Won {
                break;
            }
        }
        assert!(highest > 210.);
    }

    #[test]
    fn an_open_flag_saves_immediately_and_frames_the_same_ledge_on_retry() {
        let mut s = Session::default();
        s.reset_view();
        let at = s.game.room.routes[0].checkpoint;
        s.game.player.x = at.x;
        s.game.player.y = at.y;
        s.game.tick = 24;
        s.game.buddy = true;
        s.reset_view();
        let lift = s.lift;
        assert!(lift > 120.);
        s.step();
        assert_eq!(s.menu.slot.current.as_ref().unwrap().checkpoint(), Some(at));
        s.pause();
        for _ in 0..30 {
            s.step();
        }
        assert_eq!(s.lift, lift);
        s.pause();
        for tick in 0..100 {
            s.buttons.held = Input {
                axis: if tick < 35 { -1. } else { 1. },
                jump: tick == 0,
                jump_held: tick < 32,
                switch: tick == 20,
                ..default()
            };
            s.step();
            assert!((24. ..=185.).contains(&(s.game.player.y - s.lift)));
        }
        assert_eq!(s.game.active, 1);
        s.retry();
        assert_eq!(s.lift, lift);
        assert_eq!(s.game.player.y, at.y);
        assert_eq!(s.companion.y, at.y);
    }

    #[test]
    fn replay_resets_tuning_and_reaches_the_final_door() {
        let mut s = Session::default();
        s.game.tuning.gravity = 200.;
        s.demo();
        for _ in 0..flatspell::ROOM_COUNT * 2700 {
            s.step();
            assert!((0.0..=s.game.room.width - WIDTH).contains(&s.scroll));
        }
        assert_eq!(s.game.status, Status::Won);
        s.retry();
        assert_eq!(s.game.room_index, 0);
        assert_eq!(s.game.status, Status::Playing);
    }

    fn talk_app(session: Session) -> App {
        let mut app = App::new();
        app.insert_resource(session)
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(PreUpdate, sample)
            .add_systems(Update, advance);
        app.world_mut().spawn(Gamepad::default());
        app
    }

    // Each call makes a fresh press. Further app.update() calls keep it held.
    fn talk_press(app: &mut App, keys: &[KeyCode], buttons: &[GamepadButton]) {
        let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keyboard.reset_all();
        for &key in keys {
            keyboard.press(key);
        }
        let mut pads = app.world_mut().query::<&mut Gamepad>();
        let mut pad = pads.single_mut(app.world_mut()).unwrap();
        pad.digital_mut().reset_all();
        for &button in buttons {
            pad.digital_mut().press(button);
        }
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        pads.single_mut(app.world_mut())
            .unwrap()
            .digital_mut()
            .clear();
    }

    #[test]
    fn holding_shift_batches_only_live_demo_ticks_without_losing_events() {
        use KeyCode::*;
        let mut app = talk_app(Session::default());
        let tick = |app: &App| app.world().resource::<Session>().game.tick;
        talk_press(&mut app, &[F8], &[]);
        assert_eq!(tick(&app), 1);

        let mut ordinary = Session::default();
        ordinary.demo();
        ordinary.step();
        // Include the demo's first casts and hero swap.
        for frame in 0..40 {
            ordinary.begin_frame();
            for _ in 0..4 {
                ordinary.step();
            }
            if frame == 0 {
                talk_press(&mut app, &[ShiftLeft], &[]);
            } else {
                app.update();
            }
            let fast = app.world().resource::<Session>();
            assert_eq!(fast.events, ordinary.events);
            assert_eq!(fast.game.tick, ordinary.game.tick);
        }
        let fast = app.world().resource::<Session>();
        assert_eq!(
            fast.game.save_json().unwrap(),
            ordinary.game.save_json().unwrap()
        );

        let at = tick(&app);
        talk_press(&mut app, &[], &[]);
        assert_eq!(tick(&app), at + 1);
        talk_press(&mut app, &[ShiftRight, KeyP], &[]);
        assert_eq!(tick(&app), at + 1);
        talk_press(&mut app, &[ShiftRight, Period], &[]);
        assert_eq!(tick(&app), at + 2);
        talk_press(&mut app, &[ShiftRight, KeyP], &[]);
        assert_eq!(tick(&app), at + 6);
        talk_press(&mut app, &[ShiftRight, F8], &[]);
        assert!(!app.world().resource::<Session>().replay);
        assert_eq!(tick(&app), at + 7);
    }

    #[test]
    fn opening_wipe_follows_only_a_completed_animated_new_game() {
        use crate::menu::Action::*;
        for (still, finish) in [(false, NextLine), (true, NextLine), (false, Back)] {
            let mut s = title();
            s.menu.intro.still = still;
            s.choose(Start);
            while !s.menu.intro.finished() {
                s.choose(NextLine);
            }
            s.choose(finish);
            assert_eq!(s.game.tick, 0);
            let intro = &s.menu.intro;
            if still || finish == Back {
                assert_eq!(intro.curtain(), 0.);
                continue;
            }
            assert_eq!(intro.curtain(), 1.);
            let length = intro.arrival;
            s.menu.open(Page::Pause);
            s.step();
            assert_eq!(s.menu.intro.curtain(), 1.);
            s.menu.close();
            for _ in 0..length {
                s.step();
            }
            assert_eq!(s.menu.intro.curtain(), 0.);
            assert_eq!(s.game.tick, u64::from(length));
        }
    }

    #[test]
    fn intro_waits_for_input_and_consumes_each_press_once() {
        use GamepadButton as Pad;
        use KeyCode::*;
        let mut app = talk_app(title());
        talk_press(&mut app, &[], &[Pad::South]);
        for beat in 0..crate::opening::script().beats.len() {
            for _ in 0..12 {
                app.update();
            }
            let s = app.world().resource::<Session>();
            assert_eq!(s.menu.page, Some(Page::Intro));
            assert!(s.menu.title_scene() && !s.menu.intro.preview);
            assert_eq!(s.menu.intro.beat, beat);
            assert_eq!(s.game.tick, 0);
            assert!(s.events.is_empty());
            // Two controls in one display frame still mean one turn.
            talk_press(&mut app, &[Space], &[Pad::South]);
        }
        for _ in 0..35 {
            let s = app.world().resource::<Session>();
            assert!(!s.paused() && s.game.player.grounded && s.events.is_empty());
            assert!(s.game.player.attack == 0 && s.game.projectiles.is_empty());
            app.update();
        }
        talk_press(&mut app, &[], &[]);
        talk_press(&mut app, &[Space], &[Pad::South]);
        let p = app.world().resource::<Session>().game.player;
        assert!(!p.grounded && p.attack > 0);
    }

    #[test]
    fn intro_pause_freezes_the_scene_and_resume_does_not_skip_a_beat() {
        use GamepadButton as Pad;
        use KeyCode::*;
        let mut app = talk_app(title());
        talk_press(&mut app, &[Enter], &[]);
        let mut s = app.world_mut().resource_mut::<Session>();
        for _ in 0..1200 {
            s.step();
        }
        assert_eq!(s.menu.page, Some(Page::Intro));
        assert_eq!(s.menu.intro.beat, 0);
        assert!(s.menu.intro.elapsed > 0);
        let still = s.menu.intro.still;
        talk_press(&mut app, &[KeyR], &[]);
        assert_ne!(app.world().resource::<Session>().menu.intro.still, still);
        talk_press(&mut app, &[], &[Pad::West]);
        assert_eq!(app.world().resource::<Session>().menu.intro.still, still);
        talk_press(&mut app, &[KeyP], &[]);
        let at = app.world().resource::<Session>().menu.intro.elapsed;
        talk_press(&mut app, &[F3, F4, F8, Period, KeyT], &[]);
        for _ in 0..20 {
            app.update();
        }
        let s = app.world().resource::<Session>();
        assert!(s.menu.intro.paused && !s.inspecting && !s.boxes && !s.replay);
        assert_eq!((s.menu.intro.elapsed, s.game.tick), (at, 0));
        talk_press(&mut app, &[Enter], &[]);
        let s = app.world().resource::<Session>();
        assert!(!s.menu.intro.paused && s.menu.intro.beat == 0);
        talk_press(&mut app, &[], &[Pad::Start]);
        assert!(app.world().resource::<Session>().menu.intro.paused);
        talk_press(&mut app, &[], &[Pad::East]);
        assert!(!app.world().resource::<Session>().paused());
    }

    #[test]
    fn watching_or_skipping_the_last_intro_beat_returns_to_title_with_both_runs() {
        use crate::menu::Action::*;
        let mut s = title();
        s.menu.slot.current = Game::practice(1);
        s.menu.slot.backup = Game::practice(2);
        let saves = |s: &Session| {
            [&s.menu.slot.current, &s.menu.slot.backup]
                .map(|g| g.as_ref().unwrap().save_json().unwrap())
        };
        let original = saves(&s);
        for finish in [NextLine, Back] {
            s.choose(WatchIntro);
            assert!(s.menu.intro.preview && s.menu.title_scene());
            let last = crate::opening::script().beats.len() - 1;
            for beat in 0..last {
                assert_eq!(s.menu.intro.beat, beat);
                s.choose(NextLine);
            }
            assert_eq!((s.menu.page, s.menu.intro.beat), (Some(Page::Intro), last));
            assert_eq!(saves(&s), original);
            s.choose(finish);
            assert_eq!(s.menu.page, Some(Page::Title));
            assert_eq!(saves(&s), original);
        }
        s.choose(Continue);
        assert!(!s.paused() && s.game.room_index == 1);
    }

    #[test]
    fn talk_freezes_each_room_and_advances_once_per_press() {
        use KeyCode::*;
        for (room, buddy) in
            (0..flatspell::ROOM_COUNT).flat_map(|room| [(room, false), (room, true)])
        {
            let mut s = title();
            s.choose(crate::menu::Action::Practice(room));
            s.game.buddy = buddy;
            let lines = s.conversation().len();
            assert!(lines > 0);
            let frozen = s.game.save_json().unwrap();
            let mut app = talk_app(s);
            talk_press(&mut app, &[KeyT], &[]);
            for line in 0..lines {
                let menu = &app.world().resource::<Session>().menu;
                assert_eq!(menu.clock.wrapping_sub(menu.line_started), 1);
                let duration = crate::atlas::actor::SPEAK
                    .iter()
                    .map(|clip| clip.duration)
                    .max()
                    .unwrap();
                for _ in 0..duration {
                    app.update();
                }
                let s = app.world().resource::<Session>();
                assert_eq!(s.menu.page, Some(Page::Talk));
                assert!(!s.menu.title_scene() && s.events.is_empty());
                assert_eq!(s.menu.talk_line, line);
                assert_eq!(s.menu.clock.wrapping_sub(s.menu.line_started), duration + 1);
                assert_eq!(s.game.save_json().unwrap(), frozen);
                if line + 1 < lines {
                    talk_press(&mut app, &[Enter], &[]);
                } else if buddy {
                    talk_press(&mut app, &[], &[GamepadButton::South]);
                } else {
                    talk_press(&mut app, &[Space], &[]);
                }
            }
            for _ in 0..32 {
                app.update();
                let s = app.world().resource::<Session>();
                assert!(!s.paused() && s.game.player.grounded);
                assert!(s.game.player.attack == 0 && s.game.projectiles.is_empty());
            }
            talk_press(&mut app, &[KeyP], &[]);
            assert_eq!(
                app.world().resource::<Session>().menu.page,
                Some(Page::Pause)
            );
        }
    }

    #[test]
    fn skipping_talk_discards_pending_and_held_gameplay_inputs() {
        use KeyCode::*;
        let mut app = talk_app(Session::default());
        app.world_mut().resource_mut::<Session>().game.active = 1;
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        for key in [KeyW, Space, KeyE, KeyS, KeyQ, KeyI] {
            keys.press(key);
        }
        // Sample the taps on a display frame with no simulation tick.
        app.world_mut().run_schedule(PreUpdate);
        talk_press(&mut app, &[KeyT], &[]);
        assert_eq!(
            app.world().resource::<Session>().menu.page,
            Some(Page::Talk)
        );
        talk_press(
            &mut app,
            &[Escape, KeyW, Space, KeyE, KeyS, KeyQ, KeyK],
            &[],
        );
        for _ in 0..35 {
            let s = app.world().resource::<Session>();
            let p = s.game.player;
            assert!(!s.paused() && s.events.is_empty() && s.game.active == 1);
            assert!(p.grounded && !p.crouching && p.attack == 0 && p.cooldown == 0);
            app.update();
        }
        talk_press(&mut app, &[], &[]);
        talk_press(&mut app, &[KeyW, KeyQ, Space], &[]);
        let g = &app.world().resource::<Session>().game;
        assert!(g.active == 0 && !g.player.grounded && g.player.attack > 0);
    }

    #[test]
    fn a_jump_buffered_before_talk_does_not_fire_on_landing() {
        use KeyCode::*;
        let mut s = Session::default();
        s.game.player.y += 3.;
        s.game.player.vy = -90.;
        s.game.player.grounded = false;
        let mut app = talk_app(s);
        talk_press(&mut app, &[KeyW], &[]);
        let mut uninterrupted = app.world().resource::<Session>().game.clone();
        for _ in 0..3 {
            uninterrupted.step(Input::default());
        }
        assert!(
            uninterrupted.player.vy > 0.,
            "fixture must buffer a real jump"
        );
        talk_press(&mut app, &[KeyT], &[]);
        talk_press(&mut app, &[Escape], &[]);
        for _ in 0..8 {
            app.update();
        }
        let s = app.world().resource::<Session>();
        assert!(!s.paused() && s.game.player.grounded);
    }

    #[test]
    fn bumper_opens_talk_and_start_enters_normal_pause() {
        use GamepadButton::*;
        let mut app = talk_app(Session::default());
        app.world_mut().resource_mut::<Session>().game.active = 1;
        talk_press(&mut app, &[], &[LeftTrigger]);
        talk_press(&mut app, &[], &[South]);
        app.update();
        let s = app.world().resource::<Session>();
        assert_eq!((s.menu.page, s.menu.talk_line), (Some(Page::Talk), 1));
        talk_press(&mut app, &[], &[East]);
        app.update();
        let s = app.world().resource::<Session>();
        assert!(!s.paused() && s.game.player.attack == 0);
        talk_press(&mut app, &[], &[LeftTrigger]);
        assert_eq!(app.world().resource::<Session>().menu.talk_line, 0);
        talk_press(&mut app, &[], &[Start]);
        assert_eq!(
            app.world().resource::<Session>().menu.page,
            Some(Page::Pause)
        );
        talk_press(&mut app, &[], &[Start]);
        assert!(!app.world().resource::<Session>().paused());
        talk_press(&mut app, &[KeyCode::KeyT], &[]);
        talk_press(&mut app, &[KeyCode::KeyP], &[]);
        assert_eq!(
            app.world().resource::<Session>().menu.page,
            Some(Page::Pause)
        );
    }

    #[test]
    fn talk_does_not_interrupt_replay_or_inspection() {
        let mut app = talk_app(Session::default());
        app.world_mut().resource_mut::<Session>().inspecting = true;
        talk_press(&mut app, &[KeyCode::KeyT], &[]);
        assert!(!app.world().resource::<Session>().paused());
        let mut s = app.world_mut().resource_mut::<Session>();
        s.inspecting = false;
        s.demo();
        talk_press(&mut app, &[], &[GamepadButton::LeftTrigger]);
        let s = app.world().resource::<Session>();
        assert!(s.replay && !s.paused());
    }

    #[test]
    fn pausing_during_a_tell_freezes_positions_timers_and_cues() {
        let mut s = title();
        s.choose(crate::menu::Action::Practice(0));
        s.game.player.x = 422.;
        s.step();
        assert_eq!(
            s.game.enemies[0].mode(),
            flatspell::behaviour::Mode::Warning
        );
        s.pause();
        let snapshot = s.game.save_json().unwrap();
        s.events.clear();
        for _ in 0..60 {
            s.step();
        }
        assert_eq!(s.game.save_json().unwrap(), snapshot);
        s.pause();
        s.step();
        assert!(s.game.enemies[0].progress() > 0.);
        assert!(
            !s.events
                .iter()
                .any(|e| matches!(e, flatspell::GameEvent::Alert(_)))
        );
        s.retry();
        assert_eq!(s.game.tick, 0);
        assert!(
            s.game
                .enemies
                .iter()
                .all(|e| e.mode() == flatspell::behaviour::Mode::Patrol)
        );
    }
}
