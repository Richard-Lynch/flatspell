//! Original Flatspell sound effects. All voices are synthesised at startup.
//! Envelopes use milliseconds and pitches use Hz. Gains are relative per layer.
use crate::{EnemyKind, GameEvent, PickupKind, Spell, music::RATE};
use std::f32::consts::TAU;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Jump,
    Die,
    Missile,
    Slam,
    Spring,
    Nug,
    Star,
    Heal,
    Treasure,
    Hurt,
    Unlock,
    Swap,
    Buddy,
    Paint,
    Ribbon,
    Strike,
    DieReady,
    MissileReady,
    Squeak,
    Flutter,
    BunnyAlert,
    MothAlert,
    WispAlert,
    Drip,
    Pour,
}

impl From<GameEvent> for Cue {
    fn from(event: GameEvent) -> Self {
        use GameEvent as E;
        match event {
            E::Jump => Self::Jump,
            E::Cast(Spell::Die) => Self::Die,
            E::Cast(Spell::Missile) => Self::Missile,
            E::Slam => Self::Slam,
            E::Spring => Self::Spring,
            E::Pickup(PickupKind::Star) => Self::Star,
            E::Pickup(PickupKind::Heart) => Self::Heal,
            E::Pickup(PickupKind::Nug) => Self::Nug,
            E::Pickup(PickupKind::Chest | PickupKind::Magnet) => Self::Treasure,
            E::Hurt => Self::Hurt,
            E::Unlock => Self::Unlock,
            E::Swap => Self::Swap,
            E::Buddy => Self::Buddy,
            E::Swing(0) => Self::Paint,
            E::Swing(_) => Self::Ribbon,
            E::Strike => Self::Strike,
            E::Ready(0) => Self::DieReady,
            E::Ready(_) => Self::MissileReady,
            E::Squeak => Self::Squeak,
            E::Flutter => Self::Flutter,
            E::Alert(EnemyKind::Bunny) => Self::BunnyAlert,
            E::Alert(EnemyKind::Moth) => Self::MothAlert,
            E::Alert(EnemyKind::Wisp) => Self::WispAlert,
            E::Drip => Self::Drip,
            E::Pour => Self::Pour,
        }
    }
}

impl Cue {
    pub const ALL: [Self; 25] = [
        Self::Jump,
        Self::Die,
        Self::Missile,
        Self::Slam,
        Self::Spring,
        Self::Nug,
        Self::Star,
        Self::Heal,
        Self::Treasure,
        Self::Hurt,
        Self::Unlock,
        Self::Swap,
        Self::Buddy,
        Self::Paint,
        Self::Ribbon,
        Self::Strike,
        Self::DieReady,
        Self::MissileReady,
        Self::Squeak,
        Self::Flutter,
        Self::BunnyAlert,
        Self::MothAlert,
        Self::WispAlert,
        Self::Drip,
        Self::Pour,
    ];

    pub fn samples(self) -> Vec<f32> {
        use Timbre::*;
        let mut clip = Clip::default();
        let peak = match self {
            Self::Jump => {
                clip.add(Whistle, 0, 176, 238., 738., 1.);
                clip.add(Air, 0, 90, 450., 970., 0.54);
                0.21
            }
            Self::Die => {
                // A tumbling wooden rattle, with a low pitch arc beneath it.
                for (start, hz) in [(0, 762.), (54, 458.), (99, 913.), (135, 631.), (168, 548.)] {
                    clip.add(Wood, start, 63, hz, hz * 0.71, 1.);
                    clip.add(Air, start, 29, 1700., 430., 1.);
                }
                clip.add(Whistle, 8, 218, 155., 412., 0.2);
                0.31
            }
            Self::Missile => {
                clip.add(Glass, 0, 191, 484., 1480., 1.);
                clip.add(Glass, 59, 216, 938., 1540., 0.4);
                clip.add(Air, 22, 161, 2200., 710., 0.9);
                0.21
            }
            Self::Slam => {
                clip.add(Whistle, 0, 302, 153., 43., 1.);
                clip.add(Air, 1, 331, 1050., 186., 1.75);
                clip.add(Wood, 9, 114, 382., 86., 0.6);
                for (start, hz) in [(83, 732.), (155, 532.), (172, 910.), (239, 607.)] {
                    clip.add(Wood, start, 46, hz, hz * 0.67, 0.29);
                }
                0.34
            }
            Self::Spring => {
                clip.add(Elastic, 0, 320, 166., 567., 1.);
                clip.add(Wood, 0, 95, 566., 264., 0.45);
                0.24
            }
            Self::Nug => {
                // Trails can deliver a dozen in a second. Keep the attack
                // tiny and let the D above the theme glint only briefly.
                clip.add(Wood, 0, 68, 1175., 1220., 1.);
                clip.add(Glass, 4, 64, 1760., 1760., 0.33);
                0.066
            }
            Self::Star => {
                for (start, hz) in [(0, 880.), (66, 1175.), (132, 1480.)] {
                    clip.add(Glass, start, 247, hz, hz, 1.);
                }
                0.22
            }
            Self::Heal => {
                for start in [0, 119] {
                    clip.add(Whistle, start, 152, 116., 68., 1.);
                }
                clip.add(Glass, 40, 247, 587., 587., 0.55);
                clip.add(Glass, 156, 199, 740., 740., 0.6);
                0.25
            }
            Self::Treasure => {
                for (start, hz) in [(0, 370.), (58, 440.), (116, 554.), (174, 740.)] {
                    clip.add(Wood, start, 235, hz, hz, 1.);
                    clip.add(Glass, start, 262, hz * 2., hz * 2., 0.38);
                }
                0.26
            }
            Self::Hurt => {
                clip.add(Buzz, 0, 265, 312., 82., 1.);
                clip.add(Buzz, 49, 213, 267., 62., 0.68);
                clip.add(Air, 0, 146, 1490., 240., 1.38);
                0.33
            }
            Self::Unlock => {
                // Give the last star space, then click the lock and answer in D.
                clip.add(Wood, 171, 70, 431., 258., 0.72);
                clip.add(Wood, 217, 93, 273., 210., 0.82);
                for (start, hz) in [(258, 294.), (298, 440.), (340, 587.), (387, 740.)] {
                    clip.add(Glass, start, 254, hz, hz, 1.);
                }
                0.24
            }
            Self::Swap => {
                clip.add(Whistle, 0, 111, 697., 368., 0.89);
                clip.add(Whistle, 76, 118, 435., 885., 1.);
                0.18
            }
            Self::Buddy => {
                clip.add(Elastic, 0, 140, 760., 1047., 0.8);
                clip.add(Whistle, 149, 181, 990., 726., 1.);
                0.17
            }
            Self::Paint => {
                // A broad brush stroke with two little droplets at the tip.
                clip.add(Air, 0, 136, 320., 2900., 1.);
                clip.add(Air, 26, 102, 1860., 240., 0.67);
                clip.add(Whistle, 12, 101, 293., 99., 0.23);
                clip.add(Elastic, 69, 49, 493., 766., 0.23);
                clip.add(Elastic, 96, 41, 642., 922., 0.16);
                0.22
            }
            Self::Ribbon => {
                // Light silk snaps out and curls back with a glint of glass.
                clip.add(Air, 0, 116, 2680., 520., 0.88);
                clip.add(Air, 42, 102, 745., 2900., 0.68);
                clip.add(Whistle, 3, 105, 828., 347., 0.22);
                clip.add(Glass, 52, 103, 522., 1180., 0.2);
                0.19
            }
            Self::Strike => {
                clip.add(Wood, 0, 68, 674., 215., 1.);
                clip.add(Whistle, 1, 94, 215., 72., 0.9);
                clip.add(Air, 1, 48, 3260., 506., 1.18);
                clip.add(Wood, 16, 51, 1087., 880., 0.45);
                0.29
            }
            Self::DieReady => {
                // Both spells answer with A to C sharp, an octave apart.
                clip.add(Wood, 0, 91, 440., 440., 0.77);
                clip.add(Wood, 39, 111, 554., 554., 1.);
                clip.add(Whistle, 42, 93, 554., 554., 0.23);
                0.118
            }
            Self::MissileReady => {
                clip.add(Glass, 0, 78, 880., 880., 0.67);
                clip.add(Glass, 39, 105, 1109., 1109., 1.);
                0.107
            }
            Self::Squeak => {
                // A puff of air opens the rubber duck's little reed.
                clip.add(Air, 0, 72, 2160., 740., 0.48);
                clip.add(Reed, 5, 148, 1010., 586., 1.);
                0.12
            }
            Self::Flutter => {
                // A soft snap at the fold, then smaller flaps as the paper scatters.
                clip.add(Wood, 0, 54, 348., 152., 0.23);
                clip.add(Air, 0, 62, 2870., 690., 1.);
                clip.add(Air, 43, 53, 3240., 950., 0.76);
                clip.add(Air, 78, 66, 1950., 720., 0.66);
                clip.add(Air, 127, 74, 2610., 425., 0.41);
                0.132
            }
            Self::BunnyAlert => {
                // Two little foot stamps, the second higher and harder.
                for (start, hz, gain) in [(0, 252., 0.78), (58, 367., 1.)] {
                    clip.add(Wood, start, 70, hz, hz * 0.52, gain);
                    clip.add(Whistle, start, 76, hz * 0.64, 79., gain * 0.72);
                    clip.add(Air, start, 30, 1860., 409., gain * 0.67);
                }
                0.19
            }
            Self::MothAlert => {
                // Three accelerating wingbeats with a rising, bristly chirr.
                for (start, hz) in [(0, 458.), (46, 610.), (82, 815.)] {
                    clip.add(Buzz, start, 42, hz, hz * 1.37, 0.45);
                    clip.add(Air, start, 44, 2780., 960., 1.);
                }
                0.17
            }
            Self::WispAlert => {
                // A glassy falling call over a hollow, wavering echo.
                clip.add(Glass, 0, 124, 1318., 586., 0.79);
                clip.add(Elastic, 19, 126, 660., 294., 1.);
                clip.add(Air, 1, 110, 1420., 376., 0.54);
                0.17
            }
            Self::Drip => {
                // One drop per strike. The tap times the gap between warnings.
                clip.water_drop(0, 482., 1.);
                0.135
            }
            Self::Pour => {
                // A brief widening rush with smaller drops catching in the splash.
                clip.add(Air, 0, 247, 740., 2840., 1.);
                clip.add(Air, 29, 216, 2920., 570., 0.86);
                clip.add(Air, 96, 192, 1530., 320., 0.64);
                clip.water_drop(23, 322., 0.29);
                clip.water_drop(65, 586., 0.21);
                clip.water_drop(121, 394., 0.14);
                clip.water_drop(179, 715., 0.07);
                0.18
            }
        };
        let gain = peak / clip.0.iter().copied().map(f32::abs).fold(0., f32::max);
        for x in &mut clip.0 {
            *x *= gain;
        }
        clip.0
    }
}

enum Timbre {
    Whistle,
    Glass,
    Wood,
    Air,
    Elastic,
    Reed,
    Buzz,
}

#[derive(Default)]
struct Clip(Vec<f32>);

impl Clip {
    // A tiny impact, a rising bubble and a faint ring from the sink.
    fn water_drop(&mut self, start: usize, hz: f32, level: f32) {
        self.add(Timbre::Air, start, 18, 3030., 960., 0.44 * level);
        self.add(Timbre::Whistle, start + 2, 58, hz, hz * 2.6, level);
        self.add(
            Timbre::Glass,
            start + 8,
            74,
            hz * 2.04,
            hz * 2.18,
            0.17 * level,
        );
    }

    fn add(
        &mut self,
        voice: Timbre,
        offset_ms: usize,
        duration_ms: usize,
        from: f32,
        to: f32,
        level: f32,
    ) {
        const MS: usize = RATE as usize / 1000;
        let start = offset_ms * MS;
        let len = duration_ms * MS;
        self.0.resize(self.0.len().max(start + len), 0.);
        let mut seed = 0x7356_48df ^ start as u32;
        let mut filtered = 0.;
        let mut phase = 0.;
        for (i, out) in self.0[start..start + len].iter_mut().enumerate() {
            let t = i as f32 / RATE as f32;
            let f = i as f32 / (len - 1) as f32;
            let hz = from + (to - from) * f;
            let hz = match voice {
                Timbre::Elastic => hz * (1. + 0.18 * (TAU * 15. * t).sin() * (1. - f)),
                Timbre::Reed => {
                    let bend = 0.44 * (-140. * t).exp();
                    hz * (1. - bend + 0.022 * (TAU * 23. * t).sin())
                }
                _ => hz,
            };
            phase += hz * TAU / RATE as f32;
            let fundamental = phase.sin();
            let x = match voice {
                Timbre::Air => {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    let noise = seed as i32 as f32 / i32::MAX as f32;
                    filtered += (noise - filtered) * (TAU * hz / RATE as f32);
                    filtered
                }
                Timbre::Reed => fundamental + 0.58 * (2. * phase).sin() + 0.23 * (3. * phase).sin(),
                Timbre::Buzz => (2.5 * (fundamental + 0.4 * (3. * phase).sin())).tanh(),
                Timbre::Glass => fundamental + 0.31 * (2.006 * phase).sin() * (1. - f),
                Timbre::Wood => (fundamental + 0.54 * (2.77 * phase).sin()) * (-5. * f).exp(),
                Timbre::Whistle | Timbre::Elastic => fundamental + 0.17 * (2. * phase).sin(),
            };
            let attack = (t * 340.).min(1.);
            let decay = (1. - f) * (1. - f * f);
            *out += level * x * attack * decay;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swings_and_recharge_notes_follow_the_hero() {
        for (event, cue) in [
            (GameEvent::Swing(0), Cue::Paint),
            (GameEvent::Swing(1), Cue::Ribbon),
            (GameEvent::Strike, Cue::Strike),
            (GameEvent::Ready(0), Cue::DieReady),
            (GameEvent::Ready(1), Cue::MissileReady),
        ] {
            assert_eq!(Cue::from(event), cue);
            assert!(cue.samples().len() < RATE as usize / 5);
        }
    }

    #[test]
    fn visitor_cues_are_brief_and_quiet() {
        for (event, cue, id) in [
            (GameEvent::Squeak, Cue::Squeak, 18),
            (GameEvent::Flutter, Cue::Flutter, 19),
        ] {
            assert_eq!(Cue::from(event), cue);
            assert_eq!(cue as u8, id);
            let samples = cue.samples();
            assert!(samples.len() < RATE as usize / 4);
            assert!(samples.iter().all(|x| x.abs() < 0.15));
        }
    }

    #[test]
    fn alerts_start_in_the_first_tick_and_finish_within_nine() {
        let tick = (RATE / crate::TICKS_PER_SECOND) as usize;
        for (kind, cue, id) in [
            (EnemyKind::Bunny, Cue::BunnyAlert, 20),
            (EnemyKind::Moth, Cue::MothAlert, 21),
            (EnemyKind::Wisp, Cue::WispAlert, 22),
        ] {
            assert_eq!(Cue::from(GameEvent::Alert(kind)), cue);
            assert_eq!(cue as u8, id);
            let samples = cue.samples();
            assert!(samples[..tick].iter().any(|x| x.abs() > 0.07));
            assert!(samples.len() <= 9 * tick);
        }
    }

    #[test]
    fn tap_warning_and_splash_are_prompt_short_one_shots() {
        let tick = (RATE / crate::TICKS_PER_SECOND) as usize;
        for (event, cue, id, ticks, ceiling) in [
            (GameEvent::Drip, Cue::Drip, 23, 3..=6, 0.15),
            (GameEvent::Pour, Cue::Pour, 24, 12..=18, 0.20),
        ] {
            assert_eq!(Cue::from(event), cue);
            assert_eq!(cue as u8, id);
            let samples = cue.samples();
            assert!(ticks.contains(&samples.len().div_ceil(tick)));
            assert!(samples[..tick].iter().any(|x| x.abs() > 0.03));
            assert!(samples.iter().all(|x| x.abs() < ceiling));
        }
    }

    #[test]
    fn effects_have_unique_audio_stable_indices_and_silent_edges() {
        let mut bank = vec![];
        for (index, cue) in Cue::ALL.into_iter().enumerate() {
            assert_eq!(cue as usize, index);
            let data = cue.samples();
            assert_eq!(data, cue.samples());
            assert!(!bank.contains(&data));
            assert!(data.len() < RATE as usize);
            assert_eq!(data.first(), Some(&0.));
            assert_eq!(data.last(), Some(&0.));
            assert!(data.iter().all(|x| x.is_finite() && x.abs() < 0.35));
            let peak = data.iter().map(|x| x.abs()).fold(0., f32::max);
            if cue == Cue::Nug {
                assert!((0.04..0.08).contains(&peak));
            } else if matches!(cue, Cue::DieReady | Cue::MissileReady) {
                assert!((0.1..0.13).contains(&peak));
            } else {
                assert!(peak > 0.1);
            }
            bank.push(data);
        }
    }
}
