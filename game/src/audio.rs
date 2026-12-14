//! Client-only output. The game clock supplies state, never the sample position.
use crate::Session;
use bevy::prelude::*;
use flatspell::{
    music::{RATE, theme},
    sound::Cue,
};
use serde::{Deserialize, Serialize};

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(not(target_arch = "wasm32"))]
use {crate::native_save as storage, native::Output};
#[cfg(target_arch = "wasm32")]
use {crate::web_save as storage, web::Output};

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Preferences {
    pub music: bool,
    pub effects: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            music: true,
            effects: true,
        }
    }
}

impl Preferences {
    fn load() -> Self {
        storage::read_audio()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn toggle(&mut self, music: bool) {
        let enabled = if music {
            &mut self.music
        } else {
            &mut self.effects
        };
        *enabled = !*enabled;
        info!(
            "FLATSPELL audio music={} effects={}",
            self.music, self.effects
        );
    }
}

struct Player {
    prefs: Preferences,
    output: Output,
}

pub fn install(app: &mut App) {
    let prefs = Preferences::load();
    app.world_mut().resource_mut::<Session>().audio = prefs;
    app.insert_non_send(Player {
        prefs,
        output: Output::new(theme(), RATE),
    })
    .add_systems(Update, sync);
}

fn sync(session: Res<Session>, mut player: NonSendMut<Player>, mut cues: Local<Vec<Cue>>) {
    let prefs = session.audio;
    if player.prefs != prefs {
        player.prefs = prefs;
        if let Ok(text) = serde_json::to_string(&prefs) {
            storage::write_audio(&text);
        }
    }
    cues.clear();
    cues.extend(session.events.iter().copied().map(Cue::from));
    player
        .output
        .update(!session.paused(), prefs.music, prefs.effects, &cues);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::{Action, Page};

    #[test]
    fn switches_are_independent_and_room_changes_keep_them() {
        let mut s = Session::title(true);
        s.choose(Action::Controls);
        assert_eq!(s.menu.page, Some(Page::Controls));
        assert_eq!(s.menu.buttons()[s.menu.focus].action, Action::Back);
        let click = |s: &mut Session, x| {
            s.menu_input(&ButtonInput::default(), None, Some(vec2(x, 50.)), true);
        };
        click(&mut s, 340.);
        click(&mut s, 140.);
        assert!(!s.audio.music && !s.audio.effects);
        click(&mut s, 140.);
        assert!(s.audio.music && !s.audio.effects);
        click(&mut s, 240.);
        assert_eq!(s.menu.page, Some(Page::Title));
        s.choose(Action::Start);
        s.choose(Action::Back);
        s.pause();
        s.choose(Action::Rooms);
        s.choose(Action::Practice(1));
        s.retry();
        assert!(!s.paused());
        assert_eq!(s.game.room_index, 1);
        assert!(s.audio.music && !s.audio.effects);
        let json = serde_json::to_string(&s.audio).unwrap();
        assert_eq!(serde_json::from_str::<Preferences>(&json).unwrap(), s.audio);
    }
}
