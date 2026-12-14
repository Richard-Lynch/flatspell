//! Animation advances with the simulation, even when a display frame spans
//! several ticks. The only time unit in this module is a simulation tick.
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
            Self::Slide => actor::SLIDE[id],
            Self::Special => actor::SPECIAL[id],
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Animator {
    pose: Pose,
    age: u64,
    idle_count: u8,
    airborne: bool,
    // A star is usually picked up in the air. Wait for a safe moment to
    // celebrate instead of showing a planted pose on a moving character.
    pending: Option<(Pose, u8)>,
}

impl Animator {
    pub fn frame(self, id: usize) -> Region {
        self.pose.clip(id).frame(self.age)
    }

    pub fn facing_left(self, p: Player) -> bool {
        if self.pose == Pose::Cling {
            p.wall < 0
        } else {
            p.facing < 0.
        }
    }

    pub fn tick(&mut self, p: Player, id: usize, leader: bool, star: bool, swapped: bool) {
        use Pose::*;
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
            Crouch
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
            (p.y + 58.).min(209.),
        )
    }

    pub fn perched(self) -> bool {
        matches!(self.mood, Mood::Sleep | Mood::Peek)
    }

    pub fn frame(self) -> Region {
        self.mood.clip().frame(self.age)
    }

    pub fn tick(&mut self, game: &Game, star: bool) {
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
            _ if star => Cheer,
            Cheer if !finished => Cheer,
            _ if game.player.attack == CAST_TICKS => Sweep,
            _ if finished => Float,
            other => other,
        };
        if self.mood != next {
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
    fn buddy_wakes_once_and_reacts_to_casts_and_stars() {
        let mut g = Game::new();
        g.room = flatspell::Room::load(1);
        let mut b = Buddy::at_spawn(&g);
        assert_eq!(b.mood, Mood::Sleep);
        let start = b.centre;
        g.buddy = true;
        for expected in [Mood::Peek, Mood::Hop] {
            for i in 0..expected.clip().duration {
                b.tick(&g, false);
                assert_eq!(b.mood, expected);
                assert_eq!(b.frame(), expected.clip().frame(i));
            }
        }
        b.tick(&g, false);
        assert_eq!(b.mood, Mood::Float);
        assert_ne!(b.centre, start);
        g.player.attack = CAST_TICKS;
        b.tick(&g, false);
        assert_eq!(b.mood, Mood::Sweep);
        b.tick(&g, true);
        assert_eq!(b.mood, Mood::Cheer);
        assert_eq!(Buddy::at_spawn(&g).mood, Mood::Float);
    }
}
