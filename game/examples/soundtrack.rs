//! Render the exact game mix as a mono 16-bit PCM WAV for listening and review.
use flatspell::music::{RATE, theme};
use std::{fs, io, path::Path};

fn main() -> io::Result<()> {
    let path = Path::new("../data/audio/half-past-midnight.wav");
    fs::create_dir_all(path.parent().unwrap())?;
    let samples = theme();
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
