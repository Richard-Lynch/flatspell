//! One output stream for the lifetime of the client. Only its callback owns the
//! playhead, so retries, room changes and repeated updates cannot restart it.
use cpal::{
    FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering::Relaxed},
};

const PLAYING: u8 = 1;
const MUSIC: u8 = 2;
const EFFECTS: u8 = 4;

#[derive(Default)]
struct Controls {
    flags: AtomicU8,
    #[cfg(test)]
    cursor: std::sync::atomic::AtomicU64,
    #[cfg(test)]
    audible: std::sync::atomic::AtomicBool,
    #[cfg(test)]
    before_wrap: std::sync::atomic::AtomicBool,
    #[cfg(test)]
    after_wrap: std::sync::atomic::AtomicBool,
}

pub(super) struct Output {
    controls: Arc<Controls>,
    _stream: Option<Stream>,
}

impl Output {
    pub(super) fn new(samples: Vec<f32>, rate: u32) -> Self {
        let controls = Arc::new(Controls::default());
        let stream = open(samples, rate, controls.clone())
            .inspect_err(|error| eprintln!("Playing without audio ({error})"))
            .ok();
        Self {
            controls,
            _stream: stream,
        }
    }

    pub(super) fn update(&mut self, playing: bool, music: bool, effects: bool) {
        // One complete snapshot per buffer. Effects will share this stream.
        let flags = (u8::from(playing) * PLAYING)
            | (u8::from(music) * MUSIC)
            | (u8::from(effects) * EFFECTS);
        self.controls.flags.store(flags, Relaxed);
    }
}

type AudioResult = Result<Stream, Box<dyn std::error::Error>>;

fn open(samples: Vec<f32>, rate: u32, controls: Arc<Controls>) -> AudioResult {
    if samples.is_empty() || rate == 0 {
        return Err("invalid music data".into());
    }
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no default output device")?;
    let output = device.default_output_config()?;
    let config = output.config();
    if config.sample_rate == 0 || config.channels == 0 {
        return Err("invalid audio device configuration".into());
    }
    let track = Track::new(samples, rate, config.sample_rate);
    match output.sample_format() {
        SampleFormat::F32 => track.start::<f32>(&device, &config, controls),
        SampleFormat::F64 => track.start::<f64>(&device, &config, controls),
        SampleFormat::I8 => track.start::<i8>(&device, &config, controls),
        SampleFormat::I16 => track.start::<i16>(&device, &config, controls),
        SampleFormat::I24 => track.start::<cpal::I24>(&device, &config, controls),
        SampleFormat::I32 => track.start::<i32>(&device, &config, controls),
        SampleFormat::I64 => track.start::<i64>(&device, &config, controls),
        SampleFormat::U8 => track.start::<u8>(&device, &config, controls),
        SampleFormat::U16 => track.start::<u16>(&device, &config, controls),
        SampleFormat::U24 => track.start::<cpal::U24>(&device, &config, controls),
        SampleFormat::U32 => track.start::<u32>(&device, &config, controls),
        SampleFormat::U64 => track.start::<u64>(&device, &config, controls),
        format => Err(format!("unsupported output format {format}").into()),
    }
}

struct Track {
    samples: Vec<f32>,
    // Position in source frames is phase / output_rate. Integer steps retain
    // the fractional remainder across callbacks and across the loop boundary.
    phase: u64,
    source_rate: u64,
    output_rate: u64,
    level: u32,
    fade: u32,
}

impl Track {
    fn new(samples: Vec<f32>, rate: u32, output_rate: u32) -> Self {
        Self {
            samples,
            phase: 0,
            source_rate: u64::from(rate),
            output_rate: u64::from(output_rate),
            level: 0,
            fade: (output_rate * 15 / 1000).max(1),
        }
    }

    fn start<T: SizedSample + FromSample<f32>>(
        mut self,
        device: &cpal::Device,
        config: &StreamConfig,
        controls: Arc<Controls>,
    ) -> AudioResult {
        let channels = usize::from(config.channels);
        #[cfg(test)]
        let mut wrapped = false;
        let stream = device.build_output_stream(
            config,
            move |output: &mut [T], _| {
                #[cfg(test)]
                let previous = self.phase;
                self.render(output, channels, controls.flags.load(Relaxed));
                // The opt-in device test observes whole non-silent callbacks on
                // both sides of a wrap, then sends silence to the device.
                #[cfg(test)]
                {
                    controls.cursor.store(self.phase, Relaxed);
                    controls
                        .audible
                        .store(output.iter().any(|&s| s != T::EQUILIBRIUM), Relaxed);
                    if self.phase < previous {
                        wrapped = true;
                    } else if controls.audible.load(Relaxed) {
                        let signal = if wrapped {
                            &controls.after_wrap
                        } else {
                            &controls.before_wrap
                        };
                        signal.store(true, Relaxed);
                    }
                    output.fill(T::EQUILIBRIUM);
                }
            },
            |error| eprintln!("Audio stream error ({error})"),
            None,
        )?;
        stream.play()?;
        Ok(stream)
    }

    fn render<T: SizedSample + FromSample<f32>>(
        &mut self,
        output: &mut [T],
        channels: usize,
        flags: u8,
    ) {
        let playing = flags & PLAYING != 0;
        let audible = playing && flags & MUSIC != 0;
        let period = self.samples.len() as u64 * self.output_rate;
        for frame in output.chunks_mut(channels) {
            // A pause freezes the score after the fade. Muting it during play
            // keeps time, so unmuting rejoins the current phrase.
            if !playing && self.level == 0 {
                frame.fill(T::EQUILIBRIUM);
                continue;
            }
            self.level = if audible {
                (self.level + 1).min(self.fade)
            } else {
                self.level.saturating_sub(1)
            };
            let i = (self.phase / self.output_rate) as usize;
            let t = (self.phase % self.output_rate) as f32 / self.output_rate as f32;
            let a = self.samples[i];
            let b = self.samples[(i + 1) % self.samples.len()];
            let value = (a + (b - a) * t) * (self.level as f32 / self.fade as f32);
            frame.fill(T::from_sample(value.clamp(-1., 1. - f32::EPSILON)));
            self.phase = (self.phase + self.source_rate) % period;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resamples_across_callbacks_and_interpolates_last_to_first() {
        let mut track = Track::new(vec![0., 0.5, -0.5], 2, 4);
        let mut stereo = [0_f32; 16];
        track.render(&mut stereo[..10], 2, PLAYING | MUSIC);
        track.render(&mut stereo[10..], 2, PLAYING | MUSIC | EFFECTS);
        let expected = [0., 0.25, 0.5, 0., -0.5, -0.25, 0., 0.25];
        for (frame, value) in stereo.as_chunks::<2>().0.iter().zip(expected) {
            assert_eq!(*frame, [value, value]);
        }
    }

    #[test]
    fn different_device_rates_keep_exact_time() {
        for (source, device) in [(44_100, 48_000), (48_000, 44_100)] {
            let mut track = Track::new(vec![0.5; source as usize / 100], source, device);
            let mut out = vec![0_i16; 2 * device as usize / 100];
            for part in out.chunks_mut(137) {
                track.render(part, 1, PLAYING | MUSIC);
            }
            assert_eq!(track.phase, 0);
            assert_eq!(out.last(), Some(&16384));
        }
    }

    #[test]
    fn mute_ramps_and_advances_but_pause_fades_and_holds() {
        let mut track = Track::new(vec![0.5; 101], 1000, 1000);
        let mut out = vec![0_f32; track.fade as usize];
        track.render(&mut out, 1, PLAYING | MUSIC);
        assert!(out.windows(2).all(|s| s[0] < s[1]));
        assert_eq!(out.last(), Some(&0.5));
        track.render(&mut out, 1, PLAYING | EFFECTS);
        assert!(out.windows(2).all(|s| s[0] > s[1]));
        assert_eq!(out.last(), Some(&0.));
        let muted = track.phase;
        let mut silence = [0_u16; 10];
        track.render(&mut silence, 1, PLAYING);
        assert_eq!(silence, [32768; 10]);
        assert_ne!(track.phase, muted);
        track.render(&mut out, 1, PLAYING | MUSIC);
        assert_eq!(out.last(), Some(&0.5));
        track.render(&mut out, 1, MUSIC);
        assert!(out.windows(2).all(|s| s[0] > s[1]));
        let held = track.phase;
        track.render(&mut out, 1, MUSIC);
        assert!(out.iter().all(|&v| v == 0.));
        assert_eq!(track.phase, held);
        track.render(&mut out[..1], 1, PLAYING | MUSIC);
        assert!(out[0] > 0. && out[0] < 0.5);
        assert_eq!(track.phase, held + track.source_rate);
    }

    #[test]
    #[ignore = "requires a running native output device, sends only silence"]
    fn device_loop() {
        use flatspell::music::{RATE, theme};
        use std::time::{Duration, Instant};
        let samples = theme();
        let duration = Duration::from_secs_f64(samples.len() as f64 / f64::from(RATE));
        let mut output = Output::new(samples, RATE);
        assert!(output._stream.is_some(), "no audio stream available");
        let start = Instant::now();
        use crate::{
            Session,
            menu::{Action, Page},
        };
        let mut session = Session::default();
        session.menu.open(Page::Title);
        let controls = output.controls.clone();
        let phase = || controls.cursor.load(Relaxed);
        let wait = || std::thread::sleep(Duration::from_millis(230));
        let sync = |s: &Session, out: &mut Output| {
            out.update(!s.paused(), s.audio.music, s.audio.effects);
            wait();
        };
        session.choose(Action::Start);
        sync(&session, &mut output);
        session.pause();
        sync(&session, &mut output);
        let paused = phase();
        wait();
        assert_eq!(phase(), paused, "pause failed to hold the cursor");
        session.pause();
        sync(&session, &mut output);
        assert!(phase() > paused);
        let resumed = phase();
        session.retry();
        sync(&session, &mut output);
        assert!(phase() > resumed);
        session.pause();
        sync(&session, &mut output);
        let before_change = phase();
        session.choose(Action::Rooms);
        session.choose(Action::Practice(2));
        sync(&session, &mut output);
        assert!(phase() > before_change);
        session.audio.toggle(true);
        sync(&session, &mut output);
        assert!(session.audio.effects);
        assert!(!controls.audible.load(Relaxed), "music mute left output");
        session.audio.toggle(true);
        sync(&session, &mut output);
        assert!(session.audio.effects);
        assert!(controls.audible.load(Relaxed), "restore failed");
        println!("Native device passed pause, resume, retry, room switch and independent mute");
        while !output.controls.after_wrap.load(Relaxed) {
            assert!(
                start.elapsed() < duration + Duration::from_secs(8),
                "no signal after wrap"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(
            output.controls.before_wrap.load(Relaxed),
            "silent first pass"
        );
        println!(
            "Native callback rendered the theme on both sides of a loop in {:?}",
            start.elapsed()
        );
    }
}
