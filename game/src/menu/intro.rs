//! Scene state has its own clock. Opening a save never restores this cursor.
use super::{Action, Page, Session};
use crate::opening::{Beat, script};
use bevy::prelude::info;
use flatspell::Game;

#[derive(Default)]
pub struct Intro {
    pub beat: usize,
    pub elapsed: u64,
    pub preview: bool,
    pub paused: bool,
    pub still: bool,
    /// Ticks left on the short star wipe as the player takes control.
    pub arrival: u8,
}

impl Intro {
    pub const WIPE_TICKS: u8 = 26;

    pub fn curtain(&self) -> f32 {
        f32::from(self.arrival) / f32::from(Self::WIPE_TICKS)
    }

    pub fn current(&self) -> &'static Beat {
        &script().beats[self.beat]
    }

    pub fn finished(&self) -> bool {
        self.beat + 1 == script().beats.len()
    }

    pub fn preferred_still() -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::prelude::*;
            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(catch, js_name = flatspellReducedMotion)]
                fn reduced() -> Result<bool, JsValue>;
            }
            reduced().unwrap_or_default()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::env::var_os("FLATSPELL_REDUCE_MOTION").is_some()
        }
    }

    fn report(&self) {
        info!(
            "FLATSPELL intro={}/{} shot={} preview={} still={}",
            self.beat + 1,
            script().beats.len(),
            self.current().id,
            self.preview,
            self.still
        );
    }
}

impl Session {
    // The first campaign checkpoint doubles as the seen flag. An interrupted
    // scene and a save from an older version both go directly to Continue.
    pub(super) fn campaign(&mut self, game: Game, seen: bool) {
        let t = &script().triggers;
        if !t.new_game || (seen && (t.skip_seen || game.tick != 0 || game.room_index != 0)) {
            self.play(game, false);
        } else {
            self.game = game;
            self.open_intro(false);
        }
    }

    pub(super) fn open_intro(&mut self, preview: bool) {
        self.menu.intro = Intro {
            preview,
            still: self.menu.intro.still,
            ..Default::default()
        };
        self.menu.open(Page::Intro);
        self.menu.intro.report();
    }

    pub(super) fn intro_input(&mut self, action: Action) {
        let scene = &mut self.menu.intro;
        match action {
            Action::IntroMotion => {
                scene.still = !scene.still;
                info!("FLATSPELL intro_still={}", scene.still);
            }
            Action::IntroPause | Action::NextLine if scene.paused => {
                scene.paused = false;
                info!("FLATSPELL intro_paused=false");
            }
            Action::IntroPause => {
                scene.paused = true;
                info!("FLATSPELL intro_paused=true");
            }
            Action::NextLine if !scene.finished() => {
                scene.beat += 1;
                scene.elapsed = 0;
                scene.report();
            }
            Action::Back | Action::NextLine => {
                if scene.preview {
                    info!("FLATSPELL intro_end=title");
                    let focus = self.menu.previous;
                    self.menu.open(Page::Title);
                    self.menu.focus = focus.min(self.menu.buttons().len() - 1);
                } else {
                    info!("FLATSPELL intro_end=play");
                    let curtain = !scene.still && action == Action::NextLine;
                    self.play(self.game.clone(), false);
                    if curtain {
                        self.menu.intro.arrival = Intro::WIPE_TICKS;
                    }
                }
            }
            _ => unreachable!("Unexpected opening action"),
        }
    }
}
