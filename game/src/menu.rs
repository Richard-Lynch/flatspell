//! Keyboard, controller and pointer navigation share the same visible options.
//! Presentation lives in menu_view. None means the game owns input.
mod intro;
use crate::{HEIGHT, Session, WIDTH, slot::Slot};
use bevy::prelude::*;
use flatspell::{Game, Location, ROOMS_PER_STAGE, STAGE_NAMES, Status};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    #[default]
    Title,
    Pause,
    Dead,
    Won,
    Rooms,
    Controls,
    Files,
    Notes,
    Talk,
    Intro,
    Confirm(Action),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Start,
    Continue,
    Resume,
    Retry,
    Title,
    Rooms,
    Practice(usize),
    Stage,
    Music,
    Effects,
    Controls,
    Files,
    #[cfg(target_arch = "wasm32")]
    Server,
    BackUp,
    Restore,
    Import,
    Export,
    Replay,
    Notes,
    Older,
    Newer,
    WatchIntro,
    ArtBook,
    IntroPause,
    IntroMotion,
    NextLine,
    Back,
    Confirm,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Self::Start => "New game",
            Self::Continue => "Continue",
            Self::Resume => "Resume",
            Self::Retry => "Retry room",
            Self::Title => "Title screen",
            Self::Rooms => "Choose room",
            Self::Practice(_) => "Practice",
            Self::Stage => "Switch stage",
            Self::Controls => "Controls",
            Self::Music => "Music",
            Self::Effects => "Effects",
            Self::Files => "Save files",
            #[cfg(target_arch = "wasm32")]
            Self::Server => "Local server",
            Self::BackUp => "Make backup",
            Self::Restore => "Restore backup",
            Self::Import => "Import file",
            Self::Export => "Export file",
            Self::Replay => "Watch replay",
            Self::Notes => "Release notes",
            Self::Older => "Older",
            Self::Newer => "Newer",
            Self::WatchIntro => "Watch intro",
            Self::ArtBook => "Art book",
            Self::IntroPause => "Pause",
            Self::IntroMotion => "Motion",
            Self::NextLine => "Next",
            Self::Back => "Back",
            Self::Confirm => "Confirm",
        }
    }
}

#[derive(Default)]
pub struct Menu {
    pub page: Option<Page>,
    pub focus: usize,
    pub clock: u64,
    pub practice: bool,
    pub stage: usize,
    pub slot: Slot,
    pub guard: bool,
    root: Page,
    previous: usize,
    cursor: Option<Vec2>,
    // Keep the preferred column when crossing a shorter row or the Back button.
    room_column: Option<f32>,
    pub tilted: bool,
    pub release: usize,
    pub talk_line: usize,
    pub line_started: u64,
    pub intro: intro::Intro,
    pub local_book: bool,
}

pub struct Button {
    pub action: Action,
    pub centre: Vec2,
    pub size: Vec2,
}

impl Button {
    fn new(action: Action, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            action,
            centre: vec2(x, y),
            size: vec2(width, height),
        }
    }
}

impl Menu {
    pub fn open(&mut self, page: Page) {
        if matches!(
            page,
            Page::Pause | Page::Title | Page::Dead | Page::Won | Page::Talk
        ) {
            self.root = page;
        } else if !matches!(page, Page::Confirm(_)) && !matches!(self.page, Some(Page::Confirm(_)))
        {
            self.previous = self.focus;
        }
        self.page = Some(page);
        self.focus = 0;
        self.room_column = None;
        info!("FLATSPELL menu={page:?}");
    }

    pub fn title_scene(&self) -> bool {
        self.page.is_some() && self.root == Page::Title
    }

    pub fn close(&mut self) {
        // A door reset never starts a guard. A second reset (Continue after
        // defeat) must leave an unconsumed menu press guarded until sampled.
        self.guard |= self.page.take().is_some();
        self.focus = 0;
    }

    pub fn buttons(&self) -> Vec<Button> {
        use Action::*;
        let Some(page) = self.page else { return vec![] };
        let mut items = Vec::new();
        let saved = self.slot.current.is_some();
        let mut column = |actions: &[Action], x, top, width, height, gap| {
            for (index, &action) in actions.iter().enumerate() {
                items.push(Button::new(
                    action,
                    x,
                    top - index as f32 * gap,
                    width,
                    height,
                ));
            }
        };
        match page {
            Page::Title => {
                let mut actions = vec![Start, Rooms, Controls, Files, Replay];
                if saved {
                    actions.insert(0, Continue);
                }
                column(
                    &actions,
                    365.,
                    if saved { 216. } else { 201. },
                    151.,
                    26.,
                    30.,
                );
                if crate::opening::script().triggers.title_replay {
                    items.push(Button::new(WatchIntro, 83., 34., 128., 17.));
                }
                if self.local_book {
                    items.push(Button::new(ArtBook, 397., 34., 128., 17.));
                }
                items.push(Button::new(Notes, 397., 13., 128., 18.));
            }
            Page::Intro => {
                items.push(Button::new(NextLine, 398., 18., 127., 23.));
                items.push(Button::new(Back, 280., 18., 91., 23.));
                items.push(Button::new(IntroPause, 178., 18., 96., 23.));
                items.push(Button::new(IntroMotion, 70., 18., 105., 23.));
            }
            Page::Talk => {
                items.push(Button::new(NextLine, 304., 73., 138., 24.));
                items.push(Button::new(Back, 175., 73., 96., 24.));
            }
            Page::Notes => {
                if self.release + 1 < crate::releases::catalogue().len() {
                    items.push(Button::new(Newer, 130., 51., 98., 22.));
                }
                items.push(Button::new(Back, 240., 51., 98., 22.));
                if self.release > 0 {
                    items.push(Button::new(Older, 350., 51., 98., 22.));
                }
            }
            Page::Pause => column(
                &[Resume, Retry, Rooms, Controls, Title],
                240.,
                169.,
                146.,
                23.,
                26.,
            ),
            Page::Dead => column(&[Retry, Rooms, Title], 240., 137., 149., 23., 28.),
            Page::Won => column(&[Title, Rooms, Replay], 240., 137., 149., 23., 28.),
            Page::Controls => {
                for (action, x) in [(Music, 140.), (Back, 240.), (Effects, 340.)] {
                    items.push(Button::new(action, x, 50., 96., 22.));
                }
            }
            Page::Files => {
                let mut actions = Vec::new();
                if saved {
                    actions.extend([Export, BackUp]);
                }
                if self.slot.backup.is_some() {
                    actions.push(Restore);
                }
                actions.push(Import);
                column(&actions, 240., 166., 146., 21., 24.);
                let y = 166. - 24. * actions.len() as f32;
                #[cfg(target_arch = "wasm32")]
                if crate::web_save::has_server() {
                    items.push(Button::new(Server, 178., y, 119., 21.));
                    items.push(Button::new(Back, 302., y, 119., 21.));
                    return items;
                }
                items.push(Button::new(Back, 240., y, 146., 21.));
            }
            Page::Rooms => {
                // Centre each row independently. Buttons stay in campaign
                // order for left/right movement and focus on the saved room.
                let columns = ROOMS_PER_STAGE.div_ceil(2);
                let stride = 429. / columns as f32;
                for i in 0..ROOMS_PER_STAGE {
                    let row = i / columns;
                    let count = columns.min(ROOMS_PER_STAGE - row * columns);
                    let offset = (i % columns) as f32 - (count - 1) as f32 * 0.5;
                    items.push(Button::new(
                        Practice(self.stage * ROOMS_PER_STAGE + i),
                        240. + offset * stride,
                        166. - row as f32 * 80.,
                        stride - 10.,
                        74.,
                    ));
                }
                items.push(Button::new(Back, 240., 36., 115., 22.));
                items.push(Button::new(Stage, 240., 218., 252., 20.));
            }
            Page::Confirm(_) => {
                items.push(Button::new(Back, 178., 98., 108., 24.));
                items.push(Button::new(Confirm, 302., 98., 108., 24.));
            }
        }
        items
    }

    /// Move to the nearest column on the next row, wrapping past Back.
    /// Use the visible button centres so mouse, keys and pad agree.
    fn room_row(&mut self, buttons: &[Button], down: bool) {
        let here = buttons[self.focus].centre;
        let x = *self.room_column.get_or_insert(here.x);
        let dy = |b: &Button| {
            let gap = here.y - b.centre.y;
            (if down { gap } else { -gap }).rem_euclid(HEIGHT)
        };
        let dx = |b: &Button| (x - b.centre.x).abs();
        self.focus = buttons
            .iter()
            .enumerate()
            .filter(|(_, b)| b.centre.y != here.y)
            .min_by(|(_, a), (_, b)| {
                dy(a)
                    .total_cmp(&dy(b))
                    .then_with(|| dx(a).total_cmp(&dx(b)))
            })
            .map_or(self.focus, |(i, _)| i);
    }

    fn navigate(
        &mut self,
        keys: &ButtonInput<KeyCode>,
        pad: Option<&Gamepad>,
        point: Option<Vec2>,
        click: bool,
    ) -> Option<Action> {
        use GamepadButton as Pad;
        use KeyCode::*;
        let buttons = self.buttons();
        let count = buttons.len();
        self.focus = self.focus.min(count - 1);
        let tap = |b| pad.is_some_and(|p| p.just_pressed(b));
        let stick = pad.map_or(Vec2::ZERO, Gamepad::left_stick);
        let horizontal = stick.x.abs() > stick.y.abs();
        let tilt = if horizontal { stick.x } else { -stick.y };
        let flick = !self.tilted && tilt.abs() > 0.55;
        self.tilted = flick || self.tilted && tilt.abs() > 0.28;
        if self.cursor != point || click {
            self.cursor = point;
            if let Some(i) = point.and_then(|p| {
                buttons
                    .iter()
                    .position(|b| Rect::from_center_size(b.centre, b.size).contains(p))
            }) {
                self.focus = i;
                self.room_column = None;
                if click {
                    return Some(buttons[i].action);
                }
            }
        }
        if keys.just_pressed(Escape) || tap(Pad::East) {
            return Some(Action::Back);
        }
        if self.page == Some(Page::Intro) {
            if keys.just_pressed(KeyP) || tap(Pad::Start) {
                return Some(Action::IntroPause);
            }
            if keys.just_pressed(KeyR) || tap(Pad::West) {
                return Some(Action::IntroMotion);
            }
        }
        if matches!(self.page, Some(Page::Talk | Page::Intro)) {
            // Navigation taps must never select Skip by accident.
            return (keys.any_just_pressed([Enter, NumpadEnter, Space]) || tap(Pad::South))
                .then_some(Action::NextLine);
        }
        let down = keys.any_just_pressed([KeyS, ArrowDown])
            || tap(Pad::DPadDown)
            || (flick && !horizontal && tilt > 0.);
        let up = keys.any_just_pressed([KeyW, ArrowUp])
            || tap(Pad::DPadUp)
            || (flick && !horizontal && tilt < 0.);
        let right = keys.any_just_pressed([KeyD, ArrowRight])
            || tap(Pad::DPadRight)
            || (flick && horizontal && tilt > 0.);
        let left = keys.any_just_pressed([KeyA, ArrowLeft])
            || tap(Pad::DPadLeft)
            || (flick && horizontal && tilt < 0.);
        if self.page == Some(Page::Rooms) && (down || up) {
            self.room_row(&buttons, down);
        } else if down || right || up || left {
            self.room_column = None;
            let step = if down || right { 1 } else { count - 1 };
            self.focus = (self.focus + step) % count;
        }
        if keys.any_just_pressed([Enter, NumpadEnter, Space]) || tap(Pad::South) {
            return Some(buttons[self.focus].action);
        }
        None
    }
}

/// Map the pointer through the same 16:9 viewport as stage::fit, ignoring letterboxes.
pub fn pointer(window: &Window, pos: Vec2) -> Option<Vec2> {
    let (origin, extent) = crate::stage::viewport(window.physical_size())?;
    // Both Window::cursor_position and Touch::position are in logical pixels.
    let offset = pos * window.scale_factor() - origin.as_vec2();
    if !offset.cmpge(Vec2::ZERO).all() || !offset.cmplt(extent.as_vec2()).all() {
        return None;
    }
    let point = offset / extent.as_vec2() * vec2(WIDTH, HEIGHT);
    Some(vec2(point.x, HEIGHT - point.y))
}

// Only the installed FastAPI origin advertises a gallery. The same four
// game files work in a static ZIP and on the game-only sharing link.
fn art_book(open: bool) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::prelude::*;
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(catch, js_name = flatspellArtBook)]
            fn gallery(open: bool) -> Result<bool, JsValue>;
        }
        gallery(open).unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = open;
        false
    }
}

impl Session {
    pub fn title(testing: bool) -> Self {
        let mut s = Self::default();
        #[cfg(not(target_arch = "wasm32"))]
        let storage = !testing || std::env::var_os("FLATSPELL_SAVE_DIR").is_some();
        #[cfg(target_arch = "wasm32")]
        let storage = !testing;
        if storage {
            s.menu.slot = Slot::open();
            s.menu.local_book = art_book(false);
        }
        s.menu.intro.still = !testing && intro::Intro::preferred_still();
        s.menu.open(Page::Title);
        s
    }

    pub fn paused(&self) -> bool {
        self.menu.page.is_some()
    }

    pub fn remember(&mut self) {
        if !self.menu.practice && !self.menu.title_scene() {
            self.menu.slot.remember(&self.game);
        }
    }

    fn play(&mut self, game: Game, practice: bool) {
        self.menu.practice = practice;
        self.replay = false;
        self.game = game;
        self.reset_view();
        self.started = practice || self.game.tick > 0 || self.game.room_index > 0;
        self.inspecting = false;
        self.boxes = false;
        if self.game.status == Status::Dead {
            self.retry();
        } else if self.game.status == Status::Won {
            self.menu.open(Page::Won);
        }
        info!(
            "FLATSPELL playing={} practice={} active={}",
            self.game.room.name,
            practice,
            crate::NAMES[self.game.active]
        );
    }

    pub fn choose(&mut self, action: Action) {
        use Action::*;
        let Some(page) = self.menu.page else { return };
        let slot = &mut self.menu.slot;
        info!("FLATSPELL choose={action:?}");
        match action {
            WatchIntro => self.open_intro(true),
            ArtBook => {
                if self.menu.local_book && self.menu.page == Some(Page::Title) {
                    info!("FLATSPELL artbook=open");
                    art_book(true);
                }
            }
            IntroPause | IntroMotion => self.intro_input(action),
            NextLine if page == Page::Intro => self.intro_input(action),
            NextLine => self.advance_talk(false),
            Back => match page {
                Page::Intro => self.intro_input(Back),
                Page::Talk => self.advance_talk(true),
                Page::Pause => self.pause(),
                Page::Title => {}
                Page::Dead | Page::Won => self.choose(Title),
                Page::Confirm(Start) => self.menu.open(Page::Title),
                Page::Confirm(_) => {
                    slot.pending = None;
                    self.menu.open(Page::Files);
                }
                _ => {
                    let focus = self.menu.previous;
                    self.menu.open(self.menu.root);
                    self.menu.focus = focus.min(self.menu.buttons().len() - 1);
                }
            },
            Title => {
                self.remember();
                self.replay = false;
                self.inspecting = false;
                self.boxes = false;
                self.menu.open(Page::Title);
            }
            Start if slot.current.is_some() || slot.damaged => self.menu.open(Page::Confirm(Start)),
            Start => {
                let game = Game::new();
                slot.remember(&game);
                self.campaign(game, false);
            }
            Continue => {
                if let Some(game) = slot.current.clone() {
                    self.campaign(game, true);
                }
            }
            Resume => self.pause(),
            Retry => self.retry(),
            Replay => self.demo(),
            Rooms => {
                let room = if self.menu.title_scene() {
                    self.menu.slot.current.as_ref().map_or(0, |g| g.room_index)
                } else {
                    self.game.room_index
                };
                self.menu.open(Page::Rooms);
                let location = Location::at(room);
                self.menu.stage = location.stage;
                self.menu.focus = location.room;
            }
            Stage => {
                self.menu.stage = (self.menu.stage + 1) % STAGE_NAMES.len();
                info!("FLATSPELL stage={}", self.menu.stage + 1);
            }
            Practice(i) => {
                if let Some(game) = Game::practice(i) {
                    self.play(game, true);
                }
            }
            Notes => {
                self.menu.release = crate::releases::catalogue().len() - 1;
                self.menu.open(Page::Notes);
                self.show_release(Older);
            }
            Older | Newer => {
                let last = crate::releases::catalogue().len() - 1;
                self.menu.release = if action == Older {
                    self.menu.release.saturating_sub(1)
                } else {
                    (self.menu.release + 1).min(last)
                };
                self.show_release(action);
            }
            Controls => {
                self.menu.open(Page::Controls);
                self.menu.focus = 1;
            }
            Music | Effects => self.audio.toggle(action == Music),
            Files => self.menu.open(Page::Files),
            Export => slot.transfer_out(),
            #[cfg(target_arch = "wasm32")]
            Server => {
                let snapshot = slot.current.as_ref().map(Game::save_json).transpose();
                if snapshot.is_err()
                    || crate::web_save::server_slot(
                        snapshot.ok().flatten(),
                        flatspell::MAX_SAVE_BYTES,
                    )
                    .is_err()
                {
                    slot.notice = "Cannot open the local slot. Try again.";
                }
            }
            Import => {
                slot.request_import();
                if slot.pending.is_some() {
                    self.menu.open(Page::Confirm(Import));
                }
            }
            BackUp if slot.backup.is_none() => {
                slot.back_up();
            }
            Restore | BackUp => self.menu.open(Page::Confirm(action)),
            Confirm => {
                let proposed = match page {
                    Page::Confirm(Import) => slot.pending.take(),
                    Page::Confirm(Restore) => slot.backup.clone(),
                    Page::Confirm(Start) => Some(Game::new()),
                    Page::Confirm(BackUp) => {
                        slot.back_up();
                        self.menu.open(Page::Files);
                        return;
                    }
                    _ => None,
                };
                if let Some(game) = proposed {
                    if slot.replace(&game) {
                        if page == Page::Confirm(Start) {
                            self.campaign(game, false);
                        } else {
                            self.play(game, false);
                        }
                    } else {
                        self.menu.open(Page::Files);
                    }
                }
            }
        }
    }

    // Keep repeated selections on the same direction. At either end,
    // focus Back and preserve the original title selection for Escape / B.
    fn show_release(&mut self, direction: Action) {
        let buttons = self.menu.buttons();
        self.menu.focus = buttons
            .iter()
            .position(|b| b.action == direction)
            .or_else(|| buttons.iter().position(|b| b.action == Action::Back))
            .unwrap();
        info!(
            "FLATSPELL release={} version={}",
            self.menu.release + 1,
            crate::releases::catalogue()[self.menu.release].version
        );
    }

    pub fn menu_input(
        &mut self,
        keys: &ButtonInput<KeyCode>,
        pad: Option<&Gamepad>,
        point: Option<Vec2>,
        click: bool,
    ) {
        #[cfg(target_arch = "wasm32")]
        if let Some(result) = crate::web_save::poll()
            && self.menu.page == Some(Page::Files)
        {
            self.menu.slot.offer(result);
            if self.menu.slot.pending.is_some() {
                self.menu.open(Page::Confirm(Action::Import));
            }
            return;
        }
        if let Some(action) = self.menu.navigate(keys, pad, point, click) {
            self.choose(action);
        }
    }
}

#[cfg(test)]
mod room_tests {
    use super::*;

    fn rooms() -> Menu {
        let mut menu = Menu::default();
        menu.open(Page::Rooms);
        menu
    }

    fn press(menu: &mut Menu, key: KeyCode) -> Option<Action> {
        let mut keys = ButtonInput::default();
        keys.press(key);
        menu.navigate(&keys, None, None, false)
    }

    #[test]
    fn every_card_and_back_are_separate_pointer_targets() {
        let mut menu = rooms();
        let buttons = menu.buttons();
        let keys = ButtonInput::default();
        assert_eq!(buttons.len(), ROOMS_PER_STAGE + 2);
        for (i, b) in buttons.iter().enumerate() {
            let bounds = Rect::from_center_size(b.centre, b.size);
            assert!(bounds.min.cmpge(Vec2::ZERO).all());
            assert!(bounds.max.cmple(vec2(WIDTH, HEIGHT)).all());
            for other in &buttons[..i] {
                let gap = (b.centre - other.centre).abs() - (b.size + other.size) * 0.5;
                assert!(gap.max_element() > 0.);
            }
            let expected = if i == ROOMS_PER_STAGE + 1 {
                Action::Stage
            } else if i == ROOMS_PER_STAGE {
                Action::Back
            } else {
                Action::Practice(i)
            };
            assert_eq!(
                menu.navigate(&keys, None, Some(b.centre), true),
                Some(expected)
            );
        }
        // The previous single-row click targets stay inside their cards.
        for (index, x) in [97., 240., 383.].into_iter().enumerate() {
            assert_eq!(
                menu.navigate(&keys, None, Some(vec2(x, 134.)), true),
                Some(Action::Practice(index))
            );
        }
    }

    #[test]
    fn keys_follow_room_order_and_remember_the_column_across_shorter_rows() {
        use KeyCode::*;
        let mut m = rooms();
        for i in 0..ROOMS_PER_STAGE {
            assert_eq!(press(&mut m, Enter), Some(Action::Practice(i)));
            press(&mut m, KeyD);
        }
        assert_eq!(press(&mut m, Space), Some(Action::Back));
        press(&mut m, ArrowRight);
        assert_eq!(press(&mut m, Enter), Some(Action::Stage));
        press(&mut m, ArrowRight);
        assert_eq!(m.focus, 0);
        for (top, bottom) in [(0, 3), (1, 3), (2, 4)] {
            assert_eq!(m.focus, top);
            press(&mut m, ArrowDown);
            assert_eq!(m.focus, bottom);
            press(&mut m, KeyS);
            assert_eq!(m.focus, ROOMS_PER_STAGE);
            press(&mut m, ArrowUp);
            assert_eq!(m.focus, bottom);
            press(&mut m, KeyW);
            assert_eq!(m.focus, top);
            press(&mut m, KeyD);
        }
        assert_eq!(press(&mut m, Space), Some(Action::Practice(3)));
        press(&mut m, KeyA);
        assert_eq!(press(&mut m, Enter), Some(Action::Practice(2)));
    }

    #[test]
    fn both_pickers_revisit_the_same_room_without_moving_the_save() {
        use KeyCode::*;
        let mut session = Session::default();
        session.menu.open(Page::Title);
        session.menu.slot.current = Game::practice(7);
        session.choose(Action::Rooms);
        assert_eq!(session.menu.stage, 1);
        let mut keys = ButtonInput::default();
        keys.press(KeyW);
        session.menu_input(&keys, None, None, false);
        assert_eq!(press(&mut session.menu, Enter), Some(Action::Stage));
        session.choose(Action::Stage);
        assert_eq!(session.menu.stage, 0);
        press(&mut session.menu, KeyS);
        assert_eq!(press(&mut session.menu, Enter), Some(Action::Practice(2)));
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::DPadUp);
        session.menu_input(&ButtonInput::default(), Some(&pad), None, false);
        pad.digital_mut().reset_all();
        pad.digital_mut().press(GamepadButton::South);
        session.menu_input(&ButtonInput::default(), Some(&pad), None, false);
        assert_eq!(session.menu.stage, 1);
        for room in 0..flatspell::ROOM_COUNT {
            let location = Location::at(room);
            if session.menu.stage != location.stage {
                session.menu_input(&ButtonInput::default(), None, Some(vec2(240., 218.)), true);
            }
            let button = &session.menu.buttons()[location.room];
            assert_eq!(button.action, Action::Practice(room));
            session.menu_input(&ButtonInput::default(), None, Some(button.centre), true);
            assert!(session.menu.practice);
            assert_eq!(session.game.room_index, room);
            session.pause();
            session.choose(Action::Retry);
            assert_eq!(session.game.room_index, room);
            session.pause();
            session.choose(Action::Rooms);
            assert_eq!(
                (session.menu.stage, session.menu.focus),
                (location.stage, location.room)
            );
        }
        assert_eq!(session.menu.slot.current.unwrap().room_index, 7);
    }

    #[test]
    fn pad_starts_on_the_saved_room_and_can_practise_either_new_room() {
        let mut s = Session::default();
        s.menu.open(Page::Title);
        s.menu.slot.current = Game::practice(2);
        s.choose(Action::Rooms);
        assert_eq!(s.menu.focus, 2);
        let input = ButtonInput::default();
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::DPadDown);
        s.menu_input(&input, Some(&pad), None, false);
        assert_eq!(s.menu.focus, 4);
        pad.digital_mut().reset_all();
        pad.analog_mut().set(GamepadAxis::LeftStickX, -0.9);
        for _ in 0..4 {
            s.menu_input(&input, Some(&pad), None, false);
        }
        assert_eq!(s.menu.focus, 3);
        pad.digital_mut().press(GamepadButton::South);
        s.menu_input(&input, Some(&pad), None, false);
        assert_eq!(s.game.room_index, 3);
        assert!(s.menu.practice);
        s.pause();
        s.choose(Action::Rooms);
        assert_eq!(s.menu.focus, 3);
        for key in [GamepadButton::DPadRight, GamepadButton::South] {
            pad.digital_mut().reset_all();
            pad.digital_mut().press(key);
            s.menu_input(&input, Some(&pad), None, false);
        }
        assert_eq!(s.game.room_index, 4);
        assert_eq!(s.menu.slot.current.as_ref().unwrap().room_index, 2);
    }
}

#[cfg(test)]
mod history_tests {
    use super::*;
    use crate::releases::catalogue;

    #[test]
    fn gallery_is_a_title_only_action_on_the_combined_service() {
        let mut s = Session::title(true);
        assert!(!s.menu.buttons().iter().any(|b| b.action == Action::ArtBook));
        s.menu.local_book = true;
        let buttons = s.menu.buttons();
        assert_eq!(buttons.last().unwrap().action, Action::Notes);
        let book = buttons
            .iter()
            .find(|b| b.action == Action::ArtBook)
            .unwrap();
        for other in buttons.iter().filter(|b| b.action != Action::ArtBook) {
            let distance = (book.centre - other.centre).abs();
            let gap = (book.size + other.size) / 2.;
            assert!(distance.x > gap.x || distance.y > gap.y);
        }
        s.menu.open(Page::Pause);
        assert!(!s.menu.buttons().iter().any(|b| b.action == Action::ArtBook));
    }

    #[test]
    fn notes_restore_title_focus_and_never_change_either_save() {
        for saved in [true, false] {
            let mut s = Session::title(true);
            if saved {
                s.menu.slot.current = Some(Game::new());
                s.menu.slot.backup = Some(Game::new());
            }
            let slots = |s: &Session| {
                let slot = &s.menu.slot;
                [&slot.current, &slot.backup].map(|v| v.as_ref().map(|g| g.save_json().unwrap()))
            };
            let initial = slots(&s);
            let index = s
                .menu
                .buttons()
                .iter()
                .position(|b| b.action == Action::Notes)
                .unwrap();
            s.menu.focus = index;
            s.choose(Action::Notes);
            for release in (0..catalogue().len()).rev() {
                assert_eq!(s.menu.release, release);
                assert_eq!(s.menu.page, Some(Page::Notes));
                let buttons = s.menu.buttons();
                assert_eq!(
                    buttons.iter().any(|b| b.action == Action::Newer),
                    release + 1 < catalogue().len()
                );
                assert_eq!(
                    buttons.iter().any(|b| b.action == Action::Older),
                    release > 0
                );
                assert_eq!(
                    buttons[s.menu.focus].action,
                    if release == 0 {
                        Action::Back
                    } else {
                        Action::Older
                    }
                );
                if release > 0 {
                    s.choose(Action::Older);
                }
            }
            if catalogue().len() > 1 {
                let mut pad = Gamepad::default();
                pad.digital_mut().press(GamepadButton::DPadLeft);
                s.menu_input(&ButtonInput::default(), Some(&pad), None, false);
                assert_eq!(s.menu.buttons()[s.menu.focus].action, Action::Newer);
                pad.digital_mut().clear();
                pad.digital_mut().press(GamepadButton::South);
                s.menu_input(&ButtonInput::default(), Some(&pad), None, false);
                assert_eq!(s.menu.release, 1);
            }
            let mut pad = Gamepad::default();
            pad.digital_mut().press(GamepadButton::East);
            s.menu_input(&ButtonInput::default(), Some(&pad), None, false);
            assert_eq!(s.menu.page, Some(Page::Title));
            assert_eq!(s.menu.focus, index);
            assert_eq!(slots(&s), initial);
        }
    }
}

#[test]
fn both_cameras_and_pointer_share_physical_edges_after_resizing() {
    let mut app = App::new();
    app.add_systems(Update, crate::stage::fit);
    let id = app.world_mut().spawn(Window::default()).id();
    let cameras = [0, 1].map(|_| app.world_mut().spawn(Camera::default()).id());
    for (size, scale, corner, view) in [
        (uvec2(1920, 1080), 2., UVec2::ZERO, uvec2(1920, 1080)),
        (uvec2(1001, 1000), 1.25, uvec2(0, 218), uvec2(1001, 563)),
        (uvec2(2301, 1080), 1.5, uvec2(190, 0), uvec2(1920, 1080)),
        (uvec2(960, 540), 1., UVec2::ZERO, uvec2(960, 540)),
    ] {
        let mut window = app.world_mut().get_mut::<Window>(id).unwrap();
        window.resolution.set_scale_factor(scale);
        window.resolution.set_physical_resolution(size.x, size.y);
        app.update();
        for camera in cameras {
            let viewport = &app.world().get::<Camera>(camera).unwrap().viewport;
            assert_eq!(
                viewport
                    .as_ref()
                    .map(|v| (v.physical_position, v.physical_size)),
                (size != view).then_some((corner, view))
            );
        }
        let window = app.world().get::<Window>(id).unwrap();
        let at = |p: Vec2| pointer(window, (corner.as_vec2() + p) / scale);
        let half = view.as_vec2() * 0.5;
        assert!(at(half).unwrap().distance(vec2(240., 135.)) < 0.001);
        for axis in [Vec2::X, Vec2::Y] {
            let edge = (Vec2::ONE - axis) * half;
            assert!(at(edge - 0.5 * axis).is_none());
            assert!(at(edge + 0.5 * axis).is_some());
            assert!(at(view.as_vec2() - edge - 0.5 * axis).is_some());
            assert!(at(view.as_vec2() - edge + 0.5 * axis).is_none());
        }
    }
    assert_eq!(crate::stage::viewport(uvec2(0, 1080)), None);
}
