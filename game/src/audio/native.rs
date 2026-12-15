//! One stream at a time. The callback owns the playhead and publishes a resume
//! position in case the operating system disconnects the output device.
use cpal::{
    FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use flatspell::{music::RATE, sound::Cue};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed},
};

const PLAYING: u64 = 1;
const MUSIC: u64 = 2;
const EFFECTS: u64 = 4;
const CLEAR: u64 = 8;
const VOICES: usize = 16;
const FLAG_BITS: usize = 4;
const CUE_BITS: usize = 5;
const CUE_MASK: u64 = (1 << CUE_BITS) - 1;
const PENDING: usize = (u64::BITS as usize - FLAG_BITS) / CUE_BITS;
const _: () = assert!(Cue::ALL.len() <= CUE_MASK as usize);

// One atomic word keeps the flags and the pending sounds consistent even
// when several display updates fit in one device buffer. The low four bits
// are the controls. Each five-bit slot holds a cue ID plus one, or zero if empty.
#[derive(Default)]
struct Controls {
    packet: AtomicU64,
    cursor: AtomicUsize,
    lost: AtomicBool,
    #[cfg(test)]
    audible: AtomicBool,
    #[cfg(test)]
    signal_buffers: AtomicUsize,
    #[cfg(test)]
    before_wrap: AtomicBool,
    #[cfg(test)]
    after_wrap: AtomicBool,
}

impl Controls {
    fn publish(&self, flags: u64, cues: &[Cue]) -> u64 {
        let mut old = self.packet.load(Relaxed);
        loop {
            // Cancel old sounds across pause, resume or effects mute, then
            // admit this update's cues (including the last hit on death).
            let reset = (old ^ flags) & (PLAYING | EFFECTS) != 0;
            let mut queue = if reset { 0 } else { old >> FLAG_BITS };
            if flags & EFFECTS != 0 {
                // On overflow the oldest cue falls off the high end.
                for &cue in &cues[cues.len().saturating_sub(PENDING)..] {
                    queue = (queue << CUE_BITS) | (cue as u64 + 1);
                }
            }
            let clear = if reset { CLEAR } else { old & CLEAR };
            let next = (queue << FLAG_BITS) | flags | clear;
            match self
                .packet
                .compare_exchange_weak(old, next, Relaxed, Relaxed)
            {
                Ok(_) => return old,
                Err(current) => old = current,
            }
        }
    }

    fn take(&self) -> u64 {
        // Only flags persist. No callback lock, wait or retry.
        self.packet.fetch_and(PLAYING | MUSIC | EFFECTS, Relaxed)
    }
}

pub(super) struct Output {
    controls: Arc<Controls>,
    stream: Option<Stream>,
    samples: Arc<[f32]>,
    rate: u32,
}

impl Output {
    pub(super) fn new(samples: Vec<f32>, rate: u32) -> Self {
        Self {
            controls: Arc::default(),
            stream: None,
            samples: samples.into(),
            rate,
        }
    }

    pub(super) fn update(&mut self, playing: bool, music: bool, effects: bool, cues: &[Cue]) {
        if self.controls.lost.swap(false, Relaxed) {
            self.stream = None;
            self.controls.take();
        }
        let flags = (u64::from(playing) * PLAYING)
            | (u64::from(music) * MUSIC)
            | (u64::from(effects) * EFFECTS);
        let was = self.controls.publish(flags, cues);
        // Retry on resume or unmute, never poll a missing device every frame.
        let starting = playing && (music || effects) && flags & !was != 0;
        let terminal = !playing && effects && !cues.is_empty();
        if self.stream.is_none() && (starting || terminal) {
            self.stream = open(self.samples.clone(), self.rate, self.controls.clone())
                .inspect_err(|error| eprintln!("Playing without audio ({error})"))
                .ok();
        }
        if self.stream.is_none() {
            self.controls.take();
        }
    }
}

type AudioResult = Result<Stream, Box<dyn std::error::Error>>;

fn open(samples: Arc<[f32]>, rate: u32, controls: Arc<Controls>) -> AudioResult {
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
    let mut track = Track::new(samples, rate, config.sample_rate);
    track.phase = controls.cursor.load(Relaxed) as u64 * track.output_rate;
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

struct Voice {
    cue: usize,
    phase: u64,
}

struct Track {
    clips: [Vec<f32>; Cue::ALL.len()],
    voices: Vec<Voice>,
    samples: Arc<[f32]>,
    // Position in source frames is phase / output_rate. Integer steps retain
    // the fractional remainder across callbacks and across the loop boundary.
    phase: u64,
    source_rate: u64,
    output_rate: u64,
    level: u32,
    fade: u32,
}

impl Track {
    fn new(samples: impl Into<Arc<[f32]>>, rate: u32, output_rate: u32) -> Self {
        Self {
            clips: Cue::ALL.map(|cue| cue.samples()),
            voices: Vec::with_capacity(VOICES),
            samples: samples.into(),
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
        let errors = controls.clone();
        let channels = usize::from(config.channels);
        #[cfg(test)]
        let mut wrapped = false;
        let stream = device.build_output_stream(
            config,
            move |output: &mut [T], _| {
                #[cfg(test)]
                let previous = self.phase;
                self.render(output, channels, controls.take());
                controls
                    .cursor
                    .store((self.phase / self.output_rate) as usize, Relaxed);
                // The opt-in device test observes whole non-silent callbacks on
                // both sides of a wrap, then sends silence to the device.
                #[cfg(test)]
                {
                    controls
                        .audible
                        .store(output.iter().any(|&s| s != T::EQUILIBRIUM), Relaxed);
                    if controls.audible.load(Relaxed) {
                        controls.signal_buffers.fetch_add(1, Relaxed);
                    }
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
            move |_| errors.lost.store(true, Relaxed),
            None,
        )?;
        stream.play()?;
        Ok(stream)
    }

    fn trigger(&mut self, packet: u64) {
        if packet & CLEAR != 0 {
            self.voices.clear();
        }
        for slot in (0..PENDING).rev() {
            let shift = FLAG_BITS + slot * CUE_BITS;
            let id = ((packet >> shift) & CUE_MASK) as usize;
            if id != 0 {
                if self.voices.len() == VOICES {
                    self.voices.remove(0);
                }
                self.voices.push(Voice {
                    cue: id - 1,
                    phase: 0,
                });
            }
        }
    }

    fn render<T: SizedSample + FromSample<f32>>(
        &mut self,
        output: &mut [T],
        channels: usize,
        packet: u64,
    ) {
        self.trigger(packet);
        let playing = packet & PLAYING != 0;
        let audible = playing && packet & MUSIC != 0;
        if !playing && self.level == 0 && self.voices.is_empty() {
            output.fill(T::EQUILIBRIUM);
            return;
        }
        let period = self.samples.len() as u64 * self.output_rate;
        for frame in output.chunks_mut(channels) {
            let mut value = 0.;
            // A pause freezes the score after the fade. Music mute keeps time.
            if playing || self.level > 0 {
                self.level = if audible {
                    (self.level + 1).min(self.fade)
                } else {
                    self.level.saturating_sub(1)
                };
                value = interpolate(&self.samples, self.phase, self.output_rate, self.samples[0])
                    * (self.level as f32 / self.fade as f32);
                self.phase = (self.phase + self.source_rate) % period;
            }
            // One-shots run to silence independently of the score's playhead.
            self.voices.retain_mut(|voice| {
                let clip = &self.clips[voice.cue];
                value += interpolate(clip, voice.phase, self.output_rate, 0.);
                voice.phase += u64::from(RATE);
                voice.phase < clip.len() as u64 * self.output_rate
            });
            // Leave ordinary mixes at unity. Ease a loud pile-up towards ±1.
            let excess = value.abs() - 0.8;
            if excess > 0. {
                value = value.signum() * (0.8 + excess / (1. + 5. * excess));
            }
            frame.fill(T::from_sample(value));
        }
    }
}

fn interpolate(samples: &[f32], phase: u64, rate: u64, end: f32) -> f32 {
    let i = (phase / rate) as usize;
    let t = (phase % rate) as f32 / rate as f32;
    let a = samples[i];
    let b = samples.get(i + 1).copied().unwrap_or(end);
    a + (b - a) * t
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
    fn each_cue_reaches_the_mixer_once_without_music() {
        let controls = Controls::default();
        let mut track = Track::new(vec![0.25], RATE, RATE);
        for cue in Cue::ALL {
            let expected = cue.samples();
            controls.publish(PLAYING | EFFECTS, &[cue]);
            controls.publish(PLAYING | EFFECTS, &[]);
            let mut out = vec![0_f32; expected.len() + 137];
            for buffer in out.chunks_mut(113) {
                track.render(buffer, 1, controls.take());
            }
            assert!(out.iter().any(|v| v.abs() > 0.01), "silent {cue:?}");
            assert!(out.starts_with(&expected), "incorrect samples for {cue:?}");
            assert!(out[expected.len()..].iter().all(|&v| v == 0.));
        }
    }

    #[test]
    fn effects_mute_clears_active_and_pending_voices_without_touching_music() {
        let controls = Controls::default();
        let mut track = Track::new(vec![0.125], RATE, RATE);
        let mut out = vec![0_f32; track.fade as usize];
        controls.publish(PLAYING | MUSIC | EFFECTS, &[]);
        track.render(&mut out, 1, controls.take());
        controls.publish(PLAYING | MUSIC | EFFECTS, &[Cue::Jump]);
        track.render(&mut out, 1, controls.take());
        assert!(out.iter().any(|&v| v != 0.125));
        assert!(
            out.iter()
                .zip(Cue::Jump.samples())
                .all(|(&v, s)| v == 0.125 + s)
        );
        controls.publish(PLAYING | MUSIC | EFFECTS, &[Cue::Die]);
        controls.publish(PLAYING | MUSIC, &[Cue::Slam]);
        // Muting and unmuting between buffers must still cancel both sounds.
        controls.publish(PLAYING | MUSIC | EFFECTS, &[]);
        track.render(&mut out, 1, controls.take());
        assert!(out.iter().all(|&v| v == 0.125));
        assert!(track.voices.is_empty());
    }

    #[test]
    fn terminal_hit_plays_through_pause_at_the_device_rate() {
        let controls = Controls::default();
        let mut track = Track::new(vec![0.25], RATE, RATE * 2);
        controls.publish(PLAYING | EFFECTS, &[Cue::Nug]);
        controls.publish(EFFECTS, &[Cue::Hurt]);
        controls.publish(EFFECTS, &[]);
        let expected = Cue::Hurt.samples();
        let mut out = vec![0_f32; expected.len() * 2 + 200];
        for buffer in out.chunks_mut(127) {
            track.render(buffer, 1, controls.take());
        }
        assert!(out.iter().step_by(2).zip(expected).all(|(&v, s)| v == s));
        assert_eq!(track.phase, 0);
        assert!(track.voices.is_empty());
    }

    #[test]
    fn full_queue_preserves_order_and_high_cue_ids() {
        let controls = Controls::default();
        let mut track = Track::new(vec![0.], RATE, RATE);
        for &cue in &Cue::ALL {
            controls.publish(PLAYING | EFFECTS, &[cue]);
        }
        track.trigger(controls.take());
        assert_eq!(track.voices.len(), PENDING);
        let kept = &Cue::ALL[Cue::ALL.len() - PENDING..];
        for (voice, &cue) in track.voices.iter().zip(kept) {
            assert_eq!(voice.cue, cue as usize);
        }
    }

    #[test]
    fn dense_bursts_keep_the_newest_voices_and_limit_the_sum() {
        let controls = Controls::default();
        let mut track = Track::new(vec![0.], RATE, RATE);
        controls.publish(PLAYING | EFFECTS, &[Cue::Jump; VOICES - PENDING + 1]);
        track.render(&mut [0_f32], 1, controls.take());
        controls.publish(PLAYING | EFFECTS, &[Cue::Star; 40]);
        controls.publish(PLAYING | EFFECTS, &[Cue::Hurt]);
        let mut out = vec![0_f32; Cue::Star.samples().len()];
        track.render(&mut out[..1], 1, controls.take());
        assert_eq!(track.voices.len(), VOICES);
        assert_eq!(track.voices[0].cue, Cue::Jump as usize);
        assert_eq!(track.voices[VOICES - 1].cue, Cue::Hurt as usize);
        track.render(&mut out[1..], 1, controls.take());
        assert!(out.iter().all(|v| v.abs() < 1.));
        assert!(out.iter().any(|v| v.abs() > 0.8));
    }

    #[test]
    #[ignore = "requires a running native output device, sends only silence"]
    fn device_loop() {
        use flatspell::music::theme;
        use std::time::{Duration, Instant};
        let samples = theme();
        let duration = Duration::from_secs_f64(samples.len() as f64 / f64::from(RATE));
        let mut output = Output::new(samples, RATE);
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
            out.update(!s.paused(), s.audio.music, s.audio.effects, &[]);
            wait();
        };
        session.choose(Action::Start);
        session.choose(Action::Back);
        sync(&session, &mut output);
        session.pause();
        sync(&session, &mut output);
        assert!(output.stream.is_some(), "no audio stream available");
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
        let uninterrupted = phase();
        // Simulate the driver's error callback, then use the real output again.
        controls.lost.store(true, Relaxed);
        session.pause();
        sync(&session, &mut output);
        assert!(output.stream.is_none());
        session.pause();
        sync(&session, &mut output);
        assert!(output.stream.is_some() && phase() > uninterrupted);
        println!(
            "Native device passed pause, resume, retry, room switch, independent mute and stream recovery"
        );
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

        // Start each cue from digital silence so a previous tail cannot pass
        // the next check. Exercise the last hit with a stopped music clock.
        output.update(true, false, false, &[]);
        wait();
        for cue in Cue::ALL {
            assert!(!controls.audible.load(Relaxed));
            let before = controls.signal_buffers.load(Relaxed);
            output.update(cue != Cue::Hurt, false, true, &[cue]);
            let until = Instant::now() + Duration::from_secs(2);
            while controls.signal_buffers.load(Relaxed) == before {
                assert!(Instant::now() < until, "silent {cue:?} on native device");
                std::thread::sleep(Duration::from_millis(10));
            }
            output.update(true, false, false, &[]);
            wait();
        }
        println!(
            "Native device rendered all {} effects with music muted",
            Cue::ALL.len()
        );
    }
}
