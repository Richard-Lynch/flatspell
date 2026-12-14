//! Browser output. The inline launcher owns the audio context and user activation.
use flatspell::sound::Cue;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = flatspellAudio)]
    fn preload(samples: &[f32], rate: u32) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_namespace = flatspellAudio)]
    fn clip(id: u8, samples: &[f32]) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_namespace = flatspellAudio)]
    fn playback(playing: bool, music: bool, effects: bool) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_namespace = flatspellAudio)]
    fn trigger(id: u8) -> Result<(), JsValue>;
}

pub(super) struct Output {
    last: (bool, bool, bool),
}

impl Output {
    pub(super) fn new(samples: Vec<f32>, rate: u32) -> Self {
        // The theme and all cues use the same mono sample rate. JS copies
        // each borrowed slice before Rust releases it.
        let _ = preload(&samples, rate);
        for cue in Cue::ALL {
            let _ = clip(cue as u8, &cue.samples());
        }
        Self {
            last: (false, false, false),
        }
    }

    pub(super) fn update(&mut self, playing: bool, music: bool, effects: bool, cues: &[Cue]) {
        if self.last != (playing, music, effects) {
            self.last = (playing, music, effects);
            let _ = playback(playing, music, effects);
        }
        // Continue and a fatal hit can share one display frame. Neither
        // menu snapshot says "playing", but the tick still made a sound.
        if effects {
            for &cue in cues {
                let _ = trigger(cue as u8);
            }
        }
    }
}
