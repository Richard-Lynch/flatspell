//! Browser output. The inline launcher owns the audio context and user activation.
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = flatspellAudio)]
    fn preload(samples: &[f32], rate: u32) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_namespace = flatspellAudio)]
    fn playback(playing: bool, music: bool) -> Result<(), JsValue>;
}

pub(super) struct Output {
    last: (bool, bool),
}

impl Output {
    pub(super) fn new(samples: Vec<f32>, rate: u32) -> Self {
        // JS copies the borrowed mono PCM before this allocation is released.
        let _ = preload(&samples, rate);
        Self {
            last: (false, false),
        }
    }

    pub(super) fn update(&mut self, playing: bool, music: bool, _effects: bool) {
        if self.last != (playing, music) {
            self.last = (playing, music);
            let _ = playback(playing, music);
        }
    }
}
