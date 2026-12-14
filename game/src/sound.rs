//! Original Flatspell sound effects. All voices are synthesised at startup.
//! Envelopes use milliseconds and pitches use Hz. Gains are relative per layer.
use crate::{GameEvent, PickupKind, Spell, music::RATE};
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
        }
    }
}

impl Cue {
    pub const ALL: [Self; 13] = [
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
    Buzz,
}

#[derive(Default)]
struct Clip(Vec<f32>);

impl Clip {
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
            } else {
                assert!(peak > 0.1);
            }
            bank.push(data);
        }
    }
}
