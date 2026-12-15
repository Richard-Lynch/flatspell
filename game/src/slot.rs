//! One campaign with a separate recovery slot. Gameplay may continue with
//! in-memory progress if the OS or browser denies access to storage.
#[cfg(not(target_arch = "wasm32"))]
use crate::native_save as device;
#[cfg(target_arch = "wasm32")]
use crate::web_save as device;
use flatspell::{Game, Status};

#[derive(Default)]
pub struct Slot {
    pub current: Option<Game>,
    pub backup: Option<Game>,
    pub pending: Option<Game>,
    pub notice: &'static str,
    pub offline: bool,
    pub damaged: bool,
    persistent: bool,
    // Until the first write, an upgraded or pretty-printed file may differ
    // from the game in memory. Compare against the exact bytes we loaded.
    original: Option<String>,
}

pub fn count(number: usize, singular: &str) -> String {
    let suffix = if number == 1 { "" } else { "s" };
    format!("{number} {singular}{suffix}")
}

impl Slot {
    pub fn open() -> Self {
        let mut slot = Self::load(device::read(false), device::read(true));
        slot.persistent = true;
        slot
    }

    fn load(primary: Result<Option<String>, ()>, backup: Result<Option<String>, ()>) -> Self {
        let parse = |json: String| Game::from_save(&json).map_err(|_| ());
        let mut slot = Slot::default();
        match backup.and_then(|raw| raw.map(parse).transpose()) {
            Ok(game) => slot.backup = game,
            Err(_) => slot.notice = "Backup unavailable",
        }
        match primary {
            Ok(None) => {}
            Ok(Some(raw)) => match Game::from_save(&raw) {
                Ok(game) => {
                    slot.original = Some(raw);
                    slot.current = Some(game);
                }
                Err(_) => {
                    slot.damaged = true;
                    slot.notice = "Unreadable save. Check Save files.";
                }
            },
            Err(_) => {
                // A missing file is Ok(None). A read error could hide an
                // existing save, so require confirmation before replacing it.
                slot.damaged = true;
                slot.offline = true;
                slot.notice = "Storage unavailable. Play in memory.";
            }
        }
        slot
    }

    pub fn describe(game: &Game) -> String {
        let nugs = count(game.nugs as usize, "nug");
        if game.status == Status::Won {
            format!("Cleared   /   {nugs}")
        } else {
            let stars = count(game.stars, "star");
            format!(
                "{}   /   {stars}   /   {nugs}",
                flatspell::Location::at(game.room_index).label()
            )
        }
    }

    fn write(&self, game: &Game, backup: bool) -> Result<(), ()> {
        let json = game.save_json().map_err(|_| ())?;
        if self.persistent {
            device::write(&json, backup)?;
        }
        Ok(())
    }

    /// Only a user-confirmed replacement can start a new campaign over
    /// existing progress. Keep the previous run until another replacement.
    pub fn replace(&mut self, game: &Game) -> bool {
        if self.current.is_none() && self.backup.is_none() && self.offline {
            // No accessible progress at risk. Keep first-time play available
            // when the browser has disabled storage.
            self.damaged = false;
            self.remember(game);
            return true;
        }
        if let Some(previous) = self.current.as_ref() {
            let result = (|| {
                let old = previous.save_json().map_err(|_| ())?;
                let new = game.save_json().map_err(|_| ())?;
                if self.persistent {
                    device::exchange(self.original.as_deref().unwrap_or(&old), &new)?;
                }
                Ok::<_, ()>(())
            })();
            if result.is_err() {
                self.notice = "Swap failed. Export your run and retry.";
                return false;
            }
            self.backup = self.current.take();
        } else if self.write(game, false).is_err() {
            self.notice = "Save failed. Backup unchanged.";
            return false;
        }
        self.original = None;
        self.current = Some(game.clone());
        self.offline = false;
        self.damaged = false;
        self.notice = "";
        true
    }

    pub fn remember(&mut self, game: &Game) {
        self.original = None;
        self.current = Some(game.clone());
        self.offline = self.write(game, false).is_err();
        self.notice = if self.offline {
            "In memory only. Export to keep it."
        } else {
            ""
        };
    }

    pub fn back_up(&mut self) -> bool {
        let Some(game) = self.current.as_ref() else {
            return false;
        };
        if self.write(game, true).is_err() {
            self.notice = "Backup failed. Progress unchanged.";
            return false;
        }
        self.backup = Some(game.clone());
        self.notice = "Backup created";
        true
    }

    pub fn transfer_out(&mut self) {
        let Some(game) = self.current.as_ref() else {
            return;
        };
        self.notice = match game.save_json().map_err(|_| ()).and_then(|json| {
            #[cfg(target_arch = "wasm32")]
            {
                device::export(&json).map(|()| true)
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                device::export(&json)
            }
        }) {
            Ok(true) => "Save exported",
            Ok(false) => "Export cancelled",
            Err(_) => "Export failed. Check file permissions.",
        };
    }

    pub fn request_import(&mut self) {
        self.pending = None;
        self.notice = "";
        #[cfg(target_arch = "wasm32")]
        if device::import().is_err() {
            self.notice = "File picker unavailable";
        }
        #[cfg(not(target_arch = "wasm32"))]
        match device::import() {
            Ok(Some(json)) => self.offer(Ok(json)),
            Ok(None) => self.notice = "Import cancelled",
            Err(()) => self.notice = "Could not open file",
        }
    }

    pub fn offer(&mut self, contents: Result<String, ()>) {
        self.pending = contents.ok().and_then(|json| Game::from_save(&json).ok());
        self.notice = if self.pending.is_some() {
            ""
        } else {
            "Invalid file. Progress unchanged."
        };
        bevy::log::info!("FLATSPELL import_valid={}", self.pending.is_some());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_works_without_a_save_and_continue_bypasses_an_interrupted_intro() {
        use crate::{
            Session,
            menu::{Action, Page},
        };
        let mut s = Session::default();
        s.menu.open(Page::Title);
        let preview = |s: &Session| {
            s.menu
                .buttons()
                .iter()
                .any(|b| b.action == Action::WatchIntro)
        };
        assert!(preview(&s));
        s.choose(Action::WatchIntro);
        s.choose(Action::Back);
        assert!(s.menu.slot.current.is_none());
        s.choose(Action::Start);
        assert_eq!(s.menu.page, Some(Page::Intro));
        let json = s.menu.slot.current.as_ref().unwrap().save_json().unwrap();
        assert_eq!(json, Game::new().save_json().unwrap());

        let mut reopened = Session::default();
        reopened.menu.slot = Slot::load(Ok(Some(json.clone())), Ok(None));
        reopened.menu.open(Page::Title);
        assert!(preview(&reopened));
        reopened.choose(Action::Continue);
        assert!(!reopened.paused());
        assert_eq!(reopened.game.save_json().unwrap(), json);
    }

    #[test]
    fn replace_after_migration_keeps_the_old_snapshot_until_the_first_write() {
        let raw = include_str!("../tests/fixtures/lounge-0.1.15.json");
        let mut slot = Slot::load(Ok(Some(raw.to_owned())), Ok(None));
        assert_eq!(slot.original.as_deref(), Some(raw));
        let g = slot.current.as_ref().unwrap();
        assert_eq!((g.room_index, g.tick), (1, 555));
        assert_ne!(g.save_json().unwrap(), raw.trim_end());
        assert!(slot.replace(&Game::new()));
        assert!(slot.original.is_none());
        assert_eq!(slot.backup.unwrap().tick, 555);

        let mut resumed = Slot::load(Ok(Some(raw.to_owned())), Ok(None));
        let mut game = resumed.current.clone().unwrap();
        game.step(Default::default());
        resumed.remember(&game);
        assert!(resumed.original.is_none());
        assert!(resumed.replace(&Game::new()));
        assert_eq!(resumed.backup.unwrap().tick, 556);
    }

    #[test]
    fn slot_summary_distinguishes_a_single_collectible() {
        let mut game = Game::new();
        game.nugs = 1;
        game.stars = 1;
        assert_eq!(
            Slot::describe(&game),
            "1·1  Bedroom   /   1 star   /   1 nug"
        );
        game.nugs = 0;
        game.stars = 2;
        assert_eq!(
            Slot::describe(&game),
            "1·1  Bedroom   /   2 stars   /   0 nugs"
        );
    }

    #[test]
    fn corrupt_files_cannot_replace_or_erase_progress() {
        let original = Game::practice(1).unwrap();
        let json = original.save_json().unwrap();
        let mut slot = Slot::load(Ok(Some(json.clone())), Ok(None));
        assert!(slot.back_up());
        slot.offer(Ok("{}".to_owned()));
        assert!(slot.pending.is_none());
        assert_eq!(slot.current.unwrap().room_index, 1);
        let damaged = Slot::load(Ok(Some("not json".into())), Ok(Some(json)));
        assert!(damaged.damaged && damaged.current.is_none());
        assert_eq!(damaged.backup.unwrap().room_index, 1);
        let unreadable = Slot::load(Err(()), Err(()));
        assert!(unreadable.damaged && unreadable.offline);
    }
    #[test]
    fn offline_does_not_bypass_recovery() {
        let mut slot = Slot::default();
        slot.remember(&Game::new());
        slot.offline = true;
        slot.backup = Game::practice(1);
        let backup = slot.backup.clone().unwrap();
        assert!(slot.replace(&backup));
        assert_eq!(slot.backup.unwrap().room_index, 0);
        assert_eq!(slot.current.unwrap().room_index, 1);
        assert!(!slot.offline);
    }

    #[test]
    fn recovery_slot_survives_periodic_saves_and_exchanges_on_restore() {
        let mut slot = Slot::default();
        slot.remember(&Game::practice(1).unwrap());
        assert!(slot.replace(&Game::new()));
        slot.remember(&Game::practice(2).unwrap());
        let backup = slot.backup.clone().unwrap();
        assert_eq!(backup.room_index, 1);
        assert!(slot.replace(&backup));
        assert_eq!(slot.current.unwrap().room_index, 1);
        assert_eq!(slot.backup.unwrap().room_index, 2);
    }
}
