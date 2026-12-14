//! Half past midnight • Flatspell original • 120 bpm, 4/4, D major.
//! The score is the source asset. Render once, then loop the PCM on the audio clock.
use std::f32::consts::TAU;

pub const RATE: u32 = 24_000;
const BEAT: usize = RATE as usize / 2;
const BAR: usize = BEAT * 4;

// Bass, four close keyboard voices, and the hook in swung eighths (zero is a rest).
// Each four-bar answer changes the contour. Bar ten borrows a minor iv.
struct Bar(u8, [u8; 4], [u8; 8]);
const SCORE: [Bar; 16] = [
    Bar(38, [54, 57, 59, 64], [78, 0, 0, 76, 74, 0, 69, 71]),
    Bar(37, [52, 57, 59, 64], [73, 0, 76, 0, 0, 0, 0, 69]),
    Bar(35, [54, 57, 62, 64], [71, 74, 0, 78, 0, 76, 74, 0]),
    Bar(33, [55, 59, 62, 64], [0, 69, 71, 73, 0, 0, 76, 0]),
    Bar(31, [54, 57, 59, 62], [78, 0, 0, 76, 74, 0, 71, 74]),
    Bar(30, [52, 57, 61, 64], [76, 0, 73, 0, 69, 0, 0, 0]),
    Bar(28, [55, 59, 62, 66], [67, 71, 0, 74, 0, 78, 76, 0]),
    Bar(33, [55, 59, 61, 64], [73, 0, 71, 0, 69, 0, 0, 0]),
    Bar(31, [54, 57, 59, 62], [0, 0, 71, 74, 78, 0, 81, 0]),
    Bar(31, [53, 57, 58, 62], [79, 0, 77, 0, 74, 0, 70, 0]),
    Bar(30, [52, 57, 61, 64], [69, 0, 73, 76, 0, 78, 0, 81]),
    Bar(35, [54, 57, 62, 66], [83, 0, 0, 81, 78, 0, 0, 74]),
    Bar(28, [55, 59, 62, 66], [76, 0, 0, 74, 71, 0, 67, 0]),
    Bar(30, [52, 57, 61, 64], [69, 73, 0, 76, 78, 0, 0, 0]),
    Bar(31, [54, 57, 59, 62], [74, 0, 71, 74, 0, 69, 71, 0]),
    Bar(33, [55, 59, 61, 64], [73, 0, 0, 0, 0, 69, 74, 76]),
];

#[derive(Clone, Copy)]
enum Voice {
    Bell,
    Felt,
    Bass,
    Drop,
    Shaker,
    Tap,
}

struct Mix {
    pcm: Vec<f32>,
    noise: u32,
}

impl Mix {
    fn note(&mut self, start: usize, voice: Voice, midi: u8, gain: f32, length: f32) {
        let count = (length * RATE as f32) as usize;
        let pitch = 440. * 2f32.powf((midi as f32 - 69.) / 12.);
        let mut last = 0.;
        let size = self.pcm.len();
        for i in 0..count {
            let t = i as f32 / RATE as f32;
            let p = TAU * pitch * t;
            let release = ((count - i) as f32 / (0.036 * RATE as f32)).min(1.);
            let x = match voice {
                Voice::Bell => {
                    // A wooden hit over a gently bending glass overtone.
                    let bell = (p + 0.56 * (2.01 * p).sin() * (-10. * t).exp()).sin();
                    let tine = (3.996 * p).sin() * (-17. * t).exp();
                    (bell + 0.18 * tine) * (-4.9 * t).exp() * (t * 250.).min(1.)
                }
                Voice::Felt => {
                    let key = p.sin() + 0.31 * (1.004 * p).sin() + 0.17 * (2. * p).sin();
                    key * (-3.7 * t).exp() * (t * 92.).min(1.)
                }
                Voice::Bass => {
                    let string = p.sin() + 0.30 * (2. * p).sin() + 0.13 * (3. * p).sin();
                    string * (-3.3 * t).exp() * (t * 160.).min(1.)
                }
                Voice::Drop => {
                    let phase = TAU * (54. * t + 1.7 * (1. - (-42. * t).exp()));
                    phase.sin() * (-16. * t).exp() * (t * 500.).min(1.)
                }
                Voice::Tap | Voice::Shaker => {
                    self.noise ^= self.noise << 13;
                    self.noise ^= self.noise >> 17;
                    self.noise ^= self.noise << 5;
                    let noise = self.noise as i32 as f32 / i32::MAX as f32;
                    let air = noise - last;
                    last = noise;
                    let hit = match voice {
                        Voice::Tap => 0.52 * noise + 0.45 * (TAU * 481. * t).sin(),
                        _ => air * 0.48,
                    };
                    hit * (-4.2 * t / length).exp() * (t * 800.).min(1.)
                }
            };
            // Ring across the boundary so the final upbeat resolves into beat one.
            self.pcm[(start + i) % size] += gain * x * release;
        }
    }
}

pub fn theme() -> Vec<f32> {
    use Voice::*;
    let mut mix = Mix {
        pcm: vec![0.; SCORE.len() * BAR],
        noise: 0xf177_a81e,
    };
    for (bar, &Bar(root, voicing, melody)) in SCORE.iter().enumerate() {
        let at = |eighth: usize| bar * BAR + eighth * BEAT / 2 + (eighth % 2) * BEAT / 16;
        let sparse = (8..10).contains(&bar) || bar == 15;
        for (i, pitch) in melody.into_iter().enumerate() {
            if pitch == 0 {
                continue;
            }
            let gain = if i % 2 == 0 { 0.185 } else { 0.134 };
            mix.note(at(i), Bell, pitch, gain, 0.83);
            if (8..14).contains(&bar) {
                mix.note(at(i) + 120, Felt, pitch - 12, 0.055, 0.47);
            }
        }
        for (i, pitch) in voicing.into_iter().enumerate() {
            let strum = i * 155;
            mix.note(at(0) + strum, Felt, pitch, 0.059, 1.18);
            mix.note(at(3) + strum, Felt, pitch, 0.043, 0.61);
            if bar % 2 == 1 {
                mix.note(at(6) + strum, Felt, pitch, 0.037, 0.61);
            }
        }
        if bar % 4 == 1 || bar == 7 || bar == 13 {
            for (i, pitch) in voicing[1..].iter().enumerate() {
                mix.note(at(5 + i) + 74, Bell, pitch + 12, 0.078, 0.46);
            }
        }
        mix.note(at(0), Bass, root, 0.187, 0.60);
        mix.note(at(3), Bass, root + 12, 0.088, 0.21);
        mix.note(at(4), Bass, root, 0.146, 0.51);
        if !sparse {
            mix.note(at(6), Bass, root + 7, 0.096, 0.22);
            mix.note(at(0), Drop, 0, 0.143, 0.31);
            mix.note(at(if bar % 2 == 1 { 5 } else { 4 }), Drop, 0, 0.105, 0.20);
            for i in [2, 6] {
                mix.note(at(i) + 216, Tap, 0, 0.105, 0.115);
            }
            for i in 0..8 {
                let gain = if i % 2 == 0 { 0.025 } else { 0.048 };
                mix.note(at(i), Shaker, 0, gain, if i == 7 { 0.15 } else { 0.078 });
            }
        }
    }
    // A short room reflection and a fainter dotted eighth, both periodic.
    let dry = &mix.pcm;
    (0..dry.len())
        .map(|i| {
            let echo = |offset| dry[(i + dry.len() - offset) % dry.len()];
            dry[i] + 0.125 * echo(RATE as usize / 26) + 0.092 * echo(3 * BEAT / 4)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn score_has_headroom_and_wraps_at_a_natural_sample_step() {
        let samples = theme();
        assert_eq!(samples.len(), 32 * RATE as usize);
        let peak = samples.iter().map(|x| x.abs()).fold(0f32, f32::max);
        let rms = (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt();
        assert!(samples.iter().all(|x| x.is_finite()));
        assert!((0.25..0.80).contains(&peak), "peak {peak}");
        assert!((0.055..0.15).contains(&rms), "rms {rms}");
        assert!((samples[0] - samples.last().unwrap()).abs() < 0.01);
        assert!(
            samples
                .as_chunks::<BAR>()
                .0
                .iter()
                .all(|bar| bar.iter().any(|x| x.abs() > 0.10))
        );
    }
}
