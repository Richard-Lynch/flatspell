//! Render the original theme, effects and a gameplay excerpt as mono 16-bit PCM.
#[path = "../tests/route/mod.rs"]
mod route;
use flatspell::{
    music::{RATE, theme},
    sound::Cue,
};
use std::{fs, io, path::Path};

fn main() -> io::Result<()> {
    let dir = Path::new("../data/audio");
    fs::create_dir_all(dir)?;
    wav(&dir.join("half-past-midnight.wav"), &theme())?;
    let mut demo = vec![];
    for cue in Cue::ALL {
        let sound = cue.samples();
        let name = format!("{cue:?}").to_lowercase();
        wav(&dir.join(format!("{name}.wav")), &sound)?;
        demo.extend(sound);
        demo.resize(demo.len() + RATE as usize / 3, 0.);
    }
    wav(&dir.join("effects.wav"), &demo)?;
    wav(&dir.join("gameplay.wav"), &preview())
}

// An offline mix of the first six bars at the exact simulation tick times.
// Listen for cues masked by the music, and for repetitive pickup runs.
fn preview() -> Vec<f32> {
    const FRAMES: usize = 12 * RATE as usize;
    let mut track = theme();
    track.truncate(FRAMES);
    let bank = Cue::ALL.map(Cue::samples);
    let mut game = flatspell::Game::new();
    for at in (0..FRAMES).step_by((RATE / flatspell::TICKS_PER_SECOND) as usize) {
        game.step_with_events(route::input(&game), |event| {
            let clip = &bank[Cue::from(event) as usize];
            for (out, x) in track[at..].iter_mut().zip(clip) {
                *out += x;
            }
        });
    }
    // Fade the cut at the end of the excerpt.
    for (i, x) in track.iter_mut().rev().take(4800).enumerate() {
        *x *= i as f32 / 4800.;
    }
    track
}

fn wav(path: &Path, samples: &[f32]) -> io::Result<()> {
    let bytes = samples.len() as u32 * 2;
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 2).to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    let peak = samples.iter().map(|x| x.abs()).fold(0f32, f32::max);
    let rms = (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt();
    for sample in samples {
        wav.extend(((sample * f32::from(i16::MAX)).round() as i16).to_le_bytes());
    }
    fs::write(path, wav)?;
    println!(
        "{} at {RATE} Hz, peak {peak:.3}, RMS {rms:.3}",
        path.display()
    );
    Ok(())
}
