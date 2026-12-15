//! Build-time generated sheet references and timings. All coordinates are
//! absolute source pixels, so there is no implicit row or column stride.
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub page: usize,
    pub rect: [u32; 4],
}

impl Region {
    pub fn bounds(self) -> Rect {
        self.crop(1.)
    }
    pub fn crop(self, scale: f32) -> Rect {
        let [x, y, w, h] = self.rect.map(|v| v as f32 * scale);
        Rect::new(x + 0.5, y + 0.5, x + w - 0.5, y + h - 0.5)
    }
}

#[derive(Clone, Copy)]
pub struct Clip {
    pub frames: &'static [Region],
    pub ticks: &'static [u16],
    pub duration: u64,
    pub looping: bool,
}

impl Clip {
    pub fn once(self, age: u64) -> Region {
        let mut end = 0;
        for (frame, &hold) in self.frames.iter().zip(self.ticks) {
            end += u64::from(hold);
            if age < end {
                return *frame;
            }
        }
        *self.frames.last().unwrap()
    }

    pub fn frame(self, age: u64) -> Region {
        self.once(if self.looping {
            age % self.duration
        } else {
            age
        })
    }
}

/// One panorama stored as independently checked vertical strips.
pub type Panel = &'static [&'static [u8]];

include!(concat!(env!("OUT_DIR"), "/atlas.rs"));

// All three contacts must start together and resolve within the simulation
// swing. Sheet layout and per-drawing holds can still vary independently.
const _: () = {
    let clips = [
        actor::SWING[0],
        actor::SWING[1],
        actor::SWING_UP[0],
        actor::SWING_UP[1],
        actor::SWING_DOWN[0],
        actor::SWING_DOWN[1],
        melee::EMBER,
        melee::PETAL,
        melee::HIT,
    ];
    let mut i = 0;
    while i < clips.len() {
        assert!(!clips[i].looping && clips[i].duration == flatspell::SWING_TICKS as u64);
        i += 1;
    }
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_crosses_pages_holds_frames_and_loops_at_the_end() {
        let clip = actor::RUN[0];
        let mut elapsed = 0;
        for (i, &ticks) in clip.ticks.iter().enumerate() {
            assert_eq!(clip.frame(elapsed), clip.frames[i]);
            elapsed += u64::from(ticks);
            assert_eq!(clip.frame(elapsed - 1), clip.frames[i]);
        }
        assert_eq!(elapsed, clip.duration);
        assert_eq!(clip.frame(elapsed), clip.frames[0]);
        let cast = actor::CAST[0];
        assert_eq!(cast.frame(cast.duration + 1), *cast.frames.last().unwrap());
    }
}
