//! Animation advances with the simulation, even when a display frame spans
//! several ticks. Sneak samples its clip by distance so planted feet stay put.
use crate::atlas::{Clip, Region, actor, brush_buddy};
use bevy::prelude::*;
use flatspell::{CAST_TICKS, Game, IMMUNITY_TICKS, Player};

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum Pose {
    #[default]
    Idle,
    Run,
    Rise,
    Fall,
    Cling,
    Hurt,
    Cast,
    Land,
    Wave,
    Cheer,
    Look,
    Crouch,
    Sneak,
    Slide,
    Special,
}

impl Pose {
    fn clip(self, id: usize) -> Clip {
        match self {
            Self::Idle => actor::IDLE[id],
            Self::Run => actor::RUN[id],
            Self::Rise => actor::RISE[id],
            Self::Fall => actor::FALL[id],
            Self::Cling => actor::CLING[id],
            Self::Hurt => actor::HURT[id],
            Self::Cast => actor::CAST[id],
            Self::Land => actor::LAND[id],
            Self::Wave => actor::WAVE[id],
            Self::Cheer => actor::CHEER[id],
            Self::Look => actor::LOOK[id],
            Self::Crouch => actor::CROUCH[id],
            Self::Sneak => actor::SNEAK[id],
            Self::Slide => actor::SLIDE[id],
            Self::Special => actor::SPECIAL[id],
        }
    }
}

/// Full standing size of a 48-unit actor drawing in the game world.
pub(crate) const fn actor_size(leader: bool) -> f32 {
    if leader { 42. } else { 39. }
}

// Gather the body as well as lowering it. The last slide drawing is
// already narrower in the art, so use this width only after the slide.
pub(crate) const fn low_width(leader: bool) -> f32 {
    actor_size(leader) * 6. / 7.
}

#[derive(Default, Clone, Copy)]
pub struct Animator {
    pose: Pose,
    age: u64,
    idle_count: u8,
    airborne: bool,
    previous_x: Option<f32>,
    sneak_distance: f32,
    sneak_left: bool,
    // A star is usually picked up in the air. Wait for a safe moment to
    // celebrate instead of showing a planted pose on a moving character.
    pending: Option<(Pose, u8)>,
}

impl Animator {
    pub(crate) fn at_x(x: f32) -> Self {
        Self {
            previous_x: Some(x),
            ..default()
        }
    }

    /// Advance the reference point with the basket before measuring steps.
    pub(crate) fn ride(&mut self, previous: Player, g: &Game) {
        self.previous_x = Some(previous.carried_x(&g.room, g.tick.saturating_sub(1), g.tick));
    }

    pub(crate) fn sneaking(self) -> bool {
        self.pose == Pose::Sneak
    }

    pub fn frame(self, id: usize) -> Region {
        self.pose.clip(id).frame(self.age)
    }

    pub fn facing_left(self, p: Player) -> bool {
        match self.pose {
            Pose::Cling => p.wall < 0,
            Pose::Sneak => self.sneak_left,
            _ => p.facing < 0.,
        }
    }

    pub fn tick(&mut self, p: Player, id: usize, leader: bool, star: bool, swapped: bool) {
        use Pose::*;
        // Track each role through every pose. The follower can be catching
        // up or turning while the delayed player sample faces the other way.
        let dx = p.x - self.previous_x.replace(p.x).unwrap_or(p.x);
        // A difference of one float rounding step can remain when the
        // companion's target and the lead are offset on the same support.
        let dx = if dx.abs() < 0.001 { 0. } else { dx };
        self.age += 1;
        let landing = self.airborne && p.grounded;
        self.airborne = !p.grounded;
        let playing = self.age < self.pose.clip(id).duration;
        self.pending = if star {
            Some((Cheer, 60))
        } else if swapped {
            Some((Wave, 45))
        } else {
            self.pending
                .and_then(|(pose, ttl)| ttl.checked_sub(1).map(|n| (pose, n)))
        };
        let next = if leader && p.hurt == IMMUNITY_TICKS {
            Hurt
        } else if leader && p.slamming {
            Special
        } else if p.slide_ticks > 0 {
            Slide
        } else if leader && p.attack == CAST_TICKS {
            if p.upcast { Special } else { Cast }
        } else if leader
            && !swapped
            && playing
            && (matches!(self.pose, Hurt | Cast) || (self.pose == Special && id == 1))
        {
            self.pose
        } else if p.crouching {
            if dx == 0. { Crouch } else { Sneak }
        } else if !p.grounded && p.wall != 0 && p.vy < 0. {
            Cling
        } else if !p.grounded {
            if p.vy > 0. { Rise } else { Fall }
        } else if p.vx.abs() > 4. {
            Run
        } else if landing || (self.pose == Land && playing) {
            Land
        } else if let Some((reaction, _)) = self.pending.take() {
            reaction
        } else if matches!(self.pose, Cheer | Wave | Look) && playing {
            self.pose
        } else if self.pose == Idle && !playing {
            self.idle_count = self.idle_count.wrapping_add(1);
            if self.idle_count.is_multiple_of(3) {
                Wave
            } else {
                Look
            }
        } else {
            Idle
        };
        let restart = leader
            && ((matches!(next, Cast | Special) && p.attack == CAST_TICKS)
                || p.hurt == IMMUNITY_TICKS);
        if next != self.pose || restart || swapped {
            self.pose = next;
            self.age = 0;
        }
        // One cycle covers 28 art units. Keep fractional progress through
        // stops, casts and hero swaps, but never charge a slide to this walk.
        if p.crouching && p.slide_ticks == 0 {
            let stride = low_width(leader) * 28. / 48.;
            self.sneak_distance = (self.sneak_distance + dx.abs()) % stride;
            if next == Sneak {
                self.sneak_left = dx < 0.;
                self.age = (self.sneak_distance * next.clip(id).duration as f32 / stride) as u64;
            }
        } else {
            self.sneak_distance = 0.;
        }
    }
}

/// Use the line clock so switching speakers always starts a new phrase.
pub(crate) fn speaker_frame(id: usize, age: u64, still: bool) -> Region {
    let phrase = actor::SPEAK[id];
    if still {
        actor::IDLE[id].frame(0)
    } else if age < phrase.duration {
        phrase.frame(age)
    } else {
        actor::IDLE[id].frame(age - phrase.duration)
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
enum Mood {
    #[default]
    Sleep,
    Peek,
    Hop,
    Float,
    Cheer,
    Sweep,
    Circle,
    Zoom,
    Puff,
}
impl Mood {
    fn clip(self) -> Clip {
        match self {
            Self::Sleep => brush_buddy::SLEEP,
            Self::Peek => brush_buddy::PEEK,
            Self::Hop => brush_buddy::HOP,
            Self::Float => brush_buddy::FLOAT,
            Self::Cheer => brush_buddy::CHEER,
            Self::Sweep => brush_buddy::SWEEP,
            Self::Circle => brush_buddy::CIRCLE,
            Self::Zoom => brush_buddy::ZOOM,
            Self::Puff => brush_buddy::PUFF,
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Buddy {
    mood: Mood,
    age: u64,
    pub centre: Vec2,
    pub size: f32,
}

impl Buddy {
    pub fn at_spawn(game: &Game) -> Self {
        if game.buddy {
            Self {
                mood: Mood::Float,
                centre: Self::target(game),
                size: 39.,
                age: 0,
            }
        } else if let Some(spot) = game.room.buddy {
            Self {
                centre: vec2(spot.x, spot.y + 23.),
                size: 58.,
                ..default()
            }
        } else {
            Self::default()
        }
    }

    fn target(game: &Game) -> Vec2 {
        let p = game.player;
        vec2(
            (p.x - p.facing * 50.).clamp(21., game.room.width - 21.),
            (p.y + 58.).min(game.room.height - 61.),
        )
    }

    pub fn perched(self) -> bool {
        matches!(self.mood, Mood::Sleep | Mood::Peek)
    }

    pub fn frame(self) -> Region {
        self.mood.clip().frame(self.age)
    }

    pub fn tick(&mut self, game: &Game, star: bool, swap: bool) {
        use Mood::*;
        self.age += 1;
        if !game.buddy {
            return;
        }
        let finished = self.age >= self.mood.clip().duration;
        let next = match self.mood {
            Sleep => Peek,
            Peek if finished => Hop,
            Peek => Peek,
            Hop if !finished => Hop,
            _ if game.player.hurt == IMMUNITY_TICKS => Puff,
            Puff if !finished => Puff,
            _ if star => Cheer,
            Cheer if !finished => Cheer,
            _ if swap => Circle,
            _ if game.player.attack == CAST_TICKS => Sweep,
            _ if game.player.slide_ticks == flatspell::SLIDE_TICKS => Zoom,
            _ if finished => Float,
            other => other,
        };
        if self.mood != next || (swap && next == Circle) {
            self.age = 0;
            self.mood = next;
        }
        if !self.perched() {
            let target = Self::target(game);
            self.centre = self.centre.lerp(target, 0.13);
            self.size = self.size.lerp(39., 0.12);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flatspell::Input;

    #[test]
    fn sneak_covers_one_stride_at_normal_and_quarter_speed_in_both_roles() {
        let mut p = Game::new().player;
        p.crouching = true;
        for (id, clip) in actor::SNEAK.into_iter().enumerate() {
            assert!(clip.looping);
            assert_eq!(clip.frames.len(), 16);
            assert_eq!(clip.ticks, &[2; 16]);
            assert_eq!(clip.duration, 32);
            for (leader, stride) in [(true, 21.), (false, 19.5)] {
                for (direction, ticks) in [(1., 32_u64), (-1., 128)] {
                    let mut anim = Animator::at_x(p.x);
                    for t in 1..=2 * ticks {
                        // Delayed facing and velocity may disagree with actual travel.
                        p.x += direction * stride / ticks as f32;
                        anim.tick(p, id, leader, false, false);
                        assert!(anim.sneaking());
                        assert_eq!(anim.facing_left(p), direction < 0.);
                        assert_eq!(anim.frame(id), clip.frame(t * 32 / ticks));
                    }
                }
            }
        }
    }

    fn step(game: &mut Game, anim: &mut Animator, input: Input) -> Pose {
        game.step(input);
        anim.tick(game.player, game.active, true, false, input.switch);
        anim.pose
    }

    #[test]
    fn stops_and_walls_plant_the_feet_and_turns_count_actual_distance() {
        let mut g = Game::new();
        let mut a = Animator::at_x(g.player.x);
        let mut input = Input {
            crouch: true,
            ..default()
        };
        assert_eq!(step(&mut g, &mut a, input), Pose::Crouch);
        let mut travel = 0.;
        for axis in [0.25, 0.25, 0., 1., 1., 1., -1., -1., -1.] {
            input.axis = axis;
            let start = g.player.x;
            let pose = step(&mut g, &mut a, input);
            let dx = g.player.x - start;
            if dx == 0. {
                assert_eq!(pose, Pose::Crouch);
            } else {
                travel += dx.abs();
                assert_eq!(pose, Pose::Sneak);
                assert_eq!(a.facing_left(g.player), dx < 0.);
                assert_eq!(
                    a.frame(0),
                    actor::SNEAK[0].frame((travel * 32. / 21.) as u64)
                );
            }
        }
        // Keep holding down and left into the room boundary.
        for _ in 0..100 {
            step(&mut g, &mut a, input);
        }
        for _ in 0..8 {
            assert_eq!(step(&mut g, &mut a, input), Pose::Crouch);
            assert_eq!(g.player.vx, 0.);
        }
        input.axis = 1.;
        assert_eq!(step(&mut g, &mut a, input), Pose::Sneak);
        input.crouch = false;
        assert_eq!(step(&mut g, &mut a, input), Pose::Run);
    }

    #[test]
    fn fast_down_keeps_the_full_slide_then_walks_low_until_takeoff() {
        let mut g = Game::new();
        g.room.platforms.clear();
        let mut a = Animator::at_x(g.player.x);
        let mut input = Input {
            axis: 1.,
            ..default()
        };
        for _ in 0..6 {
            assert_eq!(step(&mut g, &mut a, input), Pose::Run);
        }
        input.crouch = true;
        for _ in 0..flatspell::SLIDE_TICKS {
            assert_eq!(step(&mut g, &mut a, input), Pose::Slide);
        }
        assert_eq!(step(&mut g, &mut a, input), Pose::Sneak);
        assert_eq!(a.frame(0), actor::SNEAK[0].frame(0));
        input.jump = true;
        assert_eq!(step(&mut g, &mut a, input), Pose::Rise);
    }

    #[test]
    fn a_moving_cast_finishes_then_steps_resume_in_phase() {
        for (id, pose) in [(0, Pose::Cast), (1, Pose::Special)] {
            let mut g = Game::new();
            g.active = id;
            let start = g.player.x;
            let mut a = Animator::at_x(start);
            let walk = Input {
                crouch: true,
                axis: 1.,
                ..default()
            };
            assert_eq!(step(&mut g, &mut a, walk), Pose::Sneak);
            for tick in 0..pose.clip(id).duration {
                let input = Input {
                    attack: tick == 0 && id == 0,
                    upcast: tick == 0 && id == 1,
                    ..walk
                };
                assert_eq!(step(&mut g, &mut a, input), pose);
                assert_eq!(a.frame(id), pose.clip(id).frame(tick));
            }
            assert_eq!(step(&mut g, &mut a, walk), Pose::Sneak);
            let age = ((g.player.x - start) * 32. / 21.) as u64;
            assert_eq!(a.frame(id), actor::SNEAK[id].frame(age));
        }
    }

    #[test]
    fn swapping_heroes_keeps_each_walkers_phase_through_the_follow_delay() {
        use crate::controls::{Session, advance, sample};
        use KeyCode::*;

        let mut app = App::new();
        app.init_resource::<Session>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, (sample, advance).chain());
        let s = app.world().resource::<Session>();
        let starts = [(s.game.player.x, 21.), (s.companion.x, 19.5)];
        for tick in 1..=42 {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.clear();
            keys.press(KeyS);
            keys.press(KeyD);
            if tick == 23 {
                keys.press(KeyQ);
            }
            app.update();
            let s = app.world().resource::<Session>();
            assert_eq!(s.game.active, usize::from(tick >= 23));
            for (slot, (start, stride)) in starts.into_iter().enumerate() {
                let p = [s.game.player, s.companion][slot];
                let anim = s.animation[slot];
                if slot == 1 && tick <= 12 {
                    assert_eq!(p.x, start);
                    assert!(!anim.sneaking());
                    continue;
                }
                assert!(anim.sneaking());
                let id = s.game.active ^ slot;
                let age = ((p.x - start) * 32. / stride) as u64;
                assert_eq!(anim.frame(id), actor::SNEAK[id].frame(age));
            }
        }
    }

    #[test]
    fn cast_finishes_during_cooldown_without_extending_the_spell() {
        let mut p = Game::new().player;
        let mut anim = Animator::default();
        let clip = actor::CAST[0];
        for age in 0..clip.duration {
            p.attack = CAST_TICKS.saturating_sub(age as u16);
            anim.tick(p, 0, true, false, false);
            assert_eq!(anim.frame(0), clip.frame(age));
        }
        assert_eq!(p.attack, 0);
        anim.tick(p, 0, true, false, false);
        assert_eq!(anim.pose, Pose::Idle);
    }

    #[test]
    fn wall_direction_landing_and_reactions_follow_movement() {
        let mut p = Game::new().player;
        let mut anim = Animator::default();
        p.grounded = false;
        p.vy = -10.;
        p.wall = -1;
        anim.tick(p, 1, true, true, false);
        assert_eq!(anim.pose, Pose::Cling);
        assert!(anim.facing_left(p));
        p.wall = 0;
        p.grounded = true;
        for _ in 0..actor::LAND[1].duration {
            anim.tick(p, 1, true, false, false);
            assert_eq!(anim.pose, Pose::Land);
        }
        anim.tick(p, 1, true, false, false);
        assert_eq!(anim.pose, Pose::Cheer);
        p.vx = 20.;
        anim.tick(p, 1, true, false, false);
        assert_eq!(anim.pose, Pose::Run);
        p.vx = 0.;
        anim.tick(p, 0, true, false, true);
        assert_eq!(anim.pose, Pose::Wave);
    }

    #[test]
    fn lowered_pose_follows_physics_and_specials_have_unique_clips() {
        let mut p = Game::new().player;
        let mut a = Animator::default();
        p.crouching = true;
        a.tick(p, 0, true, false, false);
        assert_eq!(a.frame(0), actor::CROUCH[0].frame(0));
        p.slide_ticks = flatspell::SLIDE_TICKS;
        for t in 0..flatspell::SLIDE_TICKS {
            a.tick(p, 0, true, false, false);
            assert_eq!(a.frame(0), actor::SLIDE[0].frame(u64::from(t)));
            p.slide_ticks -= 1;
        }
        p.crouching = false;
        p.grounded = false;
        p.slamming = true;
        a.tick(p, 0, true, false, false);
        assert_eq!(a.frame(0), actor::SPECIAL[0].frame(0));
        p.slamming = false;
        p.grounded = true;
        a.tick(p, 0, true, false, false);
        assert_eq!(a.pose, Pose::Land);
        p.attack = CAST_TICKS;
        p.upcast = true;
        for tick in 0..actor::SPECIAL[1].duration {
            a.tick(p, 1, true, false, tick == 0);
            assert_eq!(a.frame(1), actor::SPECIAL[1].frame(tick));
            p.attack = p.attack.saturating_sub(1);
        }
    }

    #[test]
    fn portrait_speaks_once_and_settles_or_holds_the_still_pose() {
        for id in 0..2 {
            let speaking = actor::SPEAK[id];
            let rest = actor::IDLE[id].frame(0);
            assert!(!speaking.looping);
            assert_ne!(speaker_frame(id, 0, false), rest);
            for age in 0..speaking.duration {
                assert_eq!(speaker_frame(id, age, false), speaking.frame(age));
                assert_eq!(speaker_frame(id, age, true), rest);
            }
            assert_eq!(speaker_frame(id, speaking.duration, false), rest);
            assert_eq!(
                speaker_frame(id, speaking.duration + 1, false),
                actor::IDLE[id].frame(1)
            );
        }
    }

    #[test]
    fn cheeks_only_puff_on_impact_and_return_to_rest() {
        let mut g = Game::new();
        g.buddy = true;
        let mut b = Buddy::at_spawn(&g);
        assert_eq!(b.mood, Mood::Float);
        g.player.hurt = IMMUNITY_TICKS;
        for age in 0..brush_buddy::PUFF.duration {
            b.tick(&g, false, false);
            assert_eq!(b.frame(), brush_buddy::PUFF.frame(age));
            g.player.hurt = g.player.hurt.saturating_sub(1);
        }
        b.tick(&g, false, false);
        assert_eq!(b.mood, Mood::Float);
        for (swap, expected) in [(true, Mood::Circle), (false, Mood::Zoom)] {
            if !swap {
                g.player.slide_ticks = flatspell::SLIDE_TICKS;
            }
            b.tick(&g, false, swap);
            assert_eq!(b.mood, expected);
            g.player.slide_ticks = 0;
            for age in 1..expected.clip().duration {
                b.tick(&g, false, false);
                assert_eq!(b.frame(), expected.clip().frame(age));
            }
            b.tick(&g, false, false);
            assert_eq!(b.mood, Mood::Float);
        }
    }

    #[test]
    fn another_swap_restarts_the_turn_even_if_the_new_lead_casts() {
        let mut g = Game::new();
        g.buddy = true;
        let mut b = Buddy::at_spawn(&g);
        b.tick(&g, false, true);
        for _ in 1..brush_buddy::CIRCLE.duration - 1 {
            b.tick(&g, false, false);
        }
        assert_eq!(b.mood, Mood::Circle);
        g.player.attack = CAST_TICKS;
        b.tick(&g, false, true);
        g.player.attack = 0;
        for age in 0..brush_buddy::CIRCLE.duration {
            assert_eq!(b.frame(), brush_buddy::CIRCLE.frame(age));
            b.tick(&g, false, false);
        }
        assert_eq!(b.mood, Mood::Float);
    }

    #[test]
    fn buddy_wakes_once_and_reacts_to_casts_and_stars() {
        let mut g = Game::new();
        g.room = flatspell::Room::load(1);
        let mut b = Buddy::at_spawn(&g);
        assert_eq!(b.mood, Mood::Sleep);
        let start = b.centre;
        g.buddy = true;
        for expected in [Mood::Peek, Mood::Hop] {
            for i in 0..expected.clip().duration {
                b.tick(&g, false, false);
                assert_eq!(b.mood, expected);
                assert_eq!(b.frame(), expected.clip().frame(i));
            }
        }
        b.tick(&g, false, false);
        assert_eq!(b.mood, Mood::Float);
        assert_ne!(b.centre, start);
        g.player.attack = CAST_TICKS;
        b.tick(&g, false, false);
        assert_eq!(b.mood, Mood::Sweep);
        b.tick(&g, true, false);
        assert_eq!(b.mood, Mood::Cheer);
        assert_eq!(Buddy::at_spawn(&g).mood, Mood::Float);
    }
}
