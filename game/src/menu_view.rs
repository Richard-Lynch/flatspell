//! The menu uses the same sprites, frame timings and 480 × 270 stage as the game.
mod intro;
use crate::{
    Session,
    atlas::{actor, ambient, brush_buddy, loot, magic, prop},
    draw::Frame,
    menu::{Action, Button, Page},
    slot::{Slot, count},
    stage::Art,
};
use bevy::prelude::*;
use flatspell::{Location, STAGE_NAMES, Status};

const INK: Color = Color::srgb(0.13, 0.074, 0.196);
const PLUM: Color = Color::srgb(0.233, 0.136, 0.275);
const CREAM: Color = Color::srgb(1., 0.96, 0.82);
const GOLD: Color = Color::srgb(1., 0.76, 0.40);
const MINT: Color = Color::srgb(0.55, 1., 0.86);
const LILAC: Color = Color::srgb(0.84, 0.76, 0.88);

pub fn paint(f: &mut Frame, art: &Art, s: &Session, page: Page) {
    if page == Page::Intro {
        intro::paint(f, art, s);
        return;
    }
    if page == Page::Talk {
        talk(f, art, s);
        return;
    }
    let m = &s.menu;
    let tick = m.clock;
    let clock = (tick % 3600) as f32 / 60.;
    if page == Page::Title {
        title(f, art, s, clock);
        let notes = crate::releases::catalogue();
        let last = notes.len() - 1;
        f.tile(art, prop::PILL, 83., 13., 128., 17.);
        f.text(notes[last].label(last), 83., 13.5, 8.6, MINT);
    } else {
        f.rect(Vec2::ZERO, vec2(480., 270.), INK.with_alpha(0.73));
        match page {
            Page::Pause => {
                panel(f, art, "Paused", 226., 220., 195.);
                let note = if s.replay {
                    "REPLAY"
                } else if m.practice {
                    "PRACTICE"
                } else if m.slot.offline {
                    "IN MEMORY ONLY"
                } else {
                    "SAVED"
                };
                f.text(
                    format!("{}   /   {}", Location::at(s.game.room_index).label(), note),
                    240.,
                    194.,
                    9.6,
                    MINT,
                );
            }
            Page::Dead | Page::Won => {
                let won = page == Page::Won;
                panel(
                    f,
                    art,
                    match (won, m.practice) {
                        (false, _) => "Out of hearts",
                        (true, true) => "Last door clear!",
                        (true, false) => "Both stages clear!",
                    },
                    209.,
                    262.,
                    177.,
                );
                let line = if won {
                    format!(
                        "{}   /   {}",
                        Location::at(s.game.room_index).label(),
                        count(s.game.nugs as usize, "nug")
                    )
                } else {
                    format!(
                        "{}   /   {} found",
                        Location::at(s.game.room_index).label(),
                        count(s.game.stars, "star")
                    )
                };
                f.text(line, 240., 185., 10., MINT);
                f.text(
                    if won {
                        "Richie still owes Iulia pancakes."
                    } else if s.game.checkpoint().is_some() {
                        "Retry at the flag with your stars and treasure."
                    } else {
                        "Cast to clear a path through the dust bunnies."
                    },
                    240.,
                    168.,
                    9.5,
                    CREAM,
                );
            }
            Page::Rooms => {
                f.text("Choose a room", 240., 253., 18.5, CREAM);
                f.text("Practice without changing your save", 240., 236., 8.7, MINT);
            }
            Page::Controls => controls(f, art, s),
            Page::Files => {
                panel(f, art, "Save files", 230., 278., 216.);
                for (label, game, y) in [
                    ("Current", m.slot.current.as_ref(), 207.),
                    ("Backup", m.slot.backup.as_ref(), 193.),
                ] {
                    f.text(label, 152., y, 9.5, MINT);
                    f.text(
                        game.map_or_else(|| "Empty".to_owned(), Slot::describe),
                        265.,
                        y,
                        9.5,
                        CREAM,
                    );
                }
                let note = if m.slot.notice.is_empty() {
                    "Transfer your run between desktop and browser."
                } else {
                    m.slot.notice
                };
                f.text(note, 240., 49., 9.1, GOLD);
            }
            Page::Confirm(action) => {
                let (heading, detail, warning) = match action {
                    Action::Start => (
                        "Start over?",
                        m.slot.current.as_ref(),
                        "A new game will replace the current save.",
                    ),
                    Action::Import => (
                        "Import this run?",
                        m.slot.pending.as_ref(),
                        "This file will become your current save.",
                    ),
                    Action::BackUp => (
                        "Update backup?",
                        m.slot.current.as_ref(),
                        "This will replace the previous backup.",
                    ),
                    _ => (
                        "Restore backup?",
                        m.slot.backup.as_ref(),
                        if m.slot.current.is_some() {
                            "Your current run will become the backup."
                        } else {
                            "This will copy your backup to the save slot."
                        },
                    ),
                };
                panel(f, art, heading, 188., 300., 148.);
                f.text(
                    detail.map_or_else(|| "Existing save unavailable".into(), Slot::describe),
                    240.,
                    161.,
                    10.5,
                    MINT,
                );
                f.text(warning, 240., 141., 10., CREAM);
                if m.slot.current.is_some() && matches!(action, Action::Start | Action::Import) {
                    f.text(
                        if m.slot.backup.is_some() {
                            "The current run will replace your backup."
                        } else {
                            "Your current run will be kept as a backup."
                        },
                        240.,
                        127.,
                        9.2,
                        GOLD,
                    );
                }
            }
            Page::Notes => {
                let releases = crate::releases::catalogue();
                let item = &releases[m.release];
                panel(f, art, "Release notes", 230., 380., 224.);
                f.text(item.label(m.release), 240., 206., 10.2, MINT);
                f.text(&item.title, 240., 181., 15., CREAM);
                let top = 127. + 9.5 * (item.lines.len() - 1) as f32;
                for (i, line) in item.lines.iter().enumerate() {
                    f.text(line, 240., top - 19. * i as f32, 10.5, CREAM);
                }
                let position = if m.release + 1 == releases.len() {
                    "Latest".to_owned()
                } else {
                    format!("{} of {}", m.release + 1, releases.len())
                };
                f.text(position, 240., 78., 9.4, LILAC);
            }
            Page::Title | Page::Talk | Page::Intro => unreachable!(),
        }
    }
    for (i, b) in m.buttons().into_iter().enumerate() {
        let active = i == m.focus;
        if let Action::Practice(index) = b.action {
            card(f, art, &b, index, active, tick);
        } else {
            button(f, art, s, &b, active, clock);
        }
    }
    let help = match (s.using_pad, page) {
        (true, Page::Title) => "D-pad   Move       A   Select",
        (true, _) => "D-pad   Move       A   Select       B   Back",
        (false, Page::Title) => "W  S   Move       Enter   Select",
        (false, Page::Rooms) => "W A S D   Move       Enter   Select       Esc   Back",
        (false, Page::Controls | Page::Notes | Page::Confirm(_)) => {
            "A  D   Move       Enter   Select       Esc   Back"
        }
        (false, _) => "W  S   Move       Enter   Select       Esc   Back",
    };
    f.tile(
        art,
        prop::PILL,
        240.,
        13.,
        if page == Page::Title { 156. } else { 206. },
        17.,
    );
    f.text(help, 240., 13.5, 8., CREAM);
}

fn talk(f: &mut Frame, a: &Art, s: &Session) {
    let lines = s.conversation();
    let current = s.menu.talk_line;
    let line = &lines[current];
    let hero = crate::NAMES
        .iter()
        .position(|n| n == &line.speaker)
        .expect("speaker checked at build time");
    let accent = [GOLD, MINT][hero];
    f.rect(Vec2::ZERO, vec2(480., 270.), INK.with_alpha(0.44));
    f.tile(a, prop::PANEL, 240., 150., 414., 109.);
    let centre = vec2(91., 162.);
    f.tile(a, prop::PORTRAIT, centre.x, centre.y, 73., 73.);
    f.portrait(a, hero, centre + vec2(0., 3.), 54., s.menu.clock);
    f.tile(a, prop::PILL, 91., 126., 76., 24.);
    f.text(&line.speaker, 91., 126., 12.2, accent);
    f.rect(vec2(139., 114.), vec2(0.65, 72.), GOLD.with_alpha(0.38));
    for (i, row) in line.text.iter().enumerate() {
        let top = 160. + (line.text.len() - 1) as f32 * 9.;
        f.text(row, 289., top - 18. * i as f32, 12.3, CREAM);
    }
    let first = 289. - (lines.len() - 1) as f32 * 6.;
    for i in 0..lines.len() {
        let x = first + i as f32 * 12.;
        let size = if i == current { 10. } else { 4.5 };
        let shape = if i == current {
            prop::SPARK
        } else {
            prop::DISC
        };
        f.tile(a, shape, x, 121., size, size).color = if i <= current {
            accent
        } else {
            LILAC.with_alpha(0.4)
        };
    }
    for (i, b) in s.menu.buttons().iter().enumerate() {
        button(f, a, s, b, s.menu.focus == i, s.menu.clock as f32 / 60.);
    }
}

fn panel(f: &mut Frame, a: &Art, heading: &str, y: f32, w: f32, h: f32) {
    f.tile(a, prop::PANEL, 240., 135., w, h);
    f.tile(a, prop::SPARK, 240. - w * 0.39, y, 10., 10.).color = GOLD;
    f.tile(a, prop::SPARK, 240. + w * 0.39, y, 10., 10.).color = GOLD;
    f.text(heading, 240., y, 19., GOLD);
}

fn selected(f: &mut Frame, a: &Art, at: Vec2, w: f32, h: f32) {
    let span = w - h;
    for (delta, depth, colour) in [
        (-1.2, 1.5, INK),
        (-0.9, 0.5, Color::srgb(0.81, 0.42, 0.31)),
        (0.5, 0., Color::srgb(1., 0.87, 0.63)),
    ] {
        let y = at.y + delta;
        let r = 0.5 * h + depth;
        f.rect(vec2(at.x - span * 0.5, y - r), vec2(span, 2. * r), colour);
        for edge in [-0.5, 0.5] {
            f.tile(
                a,
                prop::DISC,
                at.x + edge * span,
                y,
                r * 64. / 28.,
                r * 64. / 28.,
            )
            .color = colour;
        }
    }
}

fn button(f: &mut Frame, a: &Art, s: &Session, b: &Button, active: bool, t: f32) {
    let Vec2 { x, y } = b.centre;
    let Vec2 { x: w, y: h } = b.size;
    let stage;
    let label: &str = match b.action {
        Action::Stage => {
            stage = format!(
                "Stage {}   ·   {}     /     Switch",
                s.menu.stage + 1,
                STAGE_NAMES[s.menu.stage]
            );
            &stage
        }
        Action::IntroPause => match (s.using_pad, s.menu.intro.paused) {
            (true, false) => "Start   Pause",
            (true, true) => "Start   Resume",
            (false, false) => "P   Pause",
            (false, true) => "P   Resume",
        },
        Action::IntroMotion => match (s.using_pad, s.menu.intro.still) {
            (true, false) => "X   Still shots",
            (true, true) => "X   Animate",
            (false, false) => "R   Still shots",
            (false, true) => "R   Animate",
        },
        Action::NextLine if s.menu.page == Some(Page::Intro) => {
            let i = &s.menu.intro;
            if i.paused {
                if s.using_pad {
                    "A   Resume"
                } else {
                    "Space   Resume"
                }
            } else if i.finished() && !i.preview {
                if s.using_pad {
                    "A   Play"
                } else {
                    "Space   Play"
                }
            } else if i.finished() {
                if s.using_pad {
                    "A   Done"
                } else {
                    "Space   Done"
                }
            } else if s.using_pad {
                "A   Next"
            } else {
                "Space   Next"
            }
        }
        Action::Back if matches!(s.menu.page, Some(Page::Talk | Page::Intro)) => {
            if s.using_pad {
                "B   Skip"
            } else {
                "Esc   Skip"
            }
        }
        Action::NextLine => match (s.using_pad, s.menu.talk_line + 1 == s.conversation().len()) {
            (true, false) => "A   Next",
            (false, false) => "Space   Next",
            (true, true) => "A   Done",
            (false, true) => "Space   Done",
        },
        Action::Music if s.using_pad => {
            if s.audio.music {
                "Music on"
            } else {
                "Music off"
            }
        }
        Action::Effects if s.using_pad => {
            if s.audio.effects {
                "Effects on"
            } else {
                "Effects off"
            }
        }
        Action::Music if s.audio.music => "M   Music on",
        Action::Music => "M   Music off",
        Action::Effects if s.audio.effects => "N   Effects on",
        Action::Effects => "N   Effects off",
        Action::Continue
            if s.menu
                .slot
                .current
                .as_ref()
                .is_some_and(|g| g.status == Status::Won) =>
        {
            "View ending"
        }
        Action::Back if matches!(s.menu.page, Some(Page::Confirm(_))) => "Cancel",
        Action::Confirm => match s.menu.page {
            Some(Page::Confirm(Action::Start)) => "Start over",
            Some(Page::Confirm(Action::Import)) => "Import",
            Some(Page::Confirm(Action::Restore)) => "Restore",
            _ => "Replace",
        },
        Action::Retry if s.game.checkpoint().is_some() => "Retry at flag",
        other => other.label(),
    };
    if active {
        selected(f, a, vec2(x, y), w, h);
        let inset = if matches!(
            b.action,
            Action::Music | Action::Effects | Action::IntroPause | Action::IntroMotion
        ) || s.menu.page == Some(Page::Intro)
        {
            8.
        } else {
            16.
        };
        let d = w * 0.5 - inset + (t * 4.).sin() * 1.4;
        for sign in [-1., 1.] {
            f.tile(a, prop::GEM, x + sign * d, y + 0.3, 10., 10.);
        }
    } else {
        f.tile(a, prop::PILL, x, y, w, h);
    }
    f.text(
        label,
        x,
        y + 0.6,
        if matches!(
            b.action,
            Action::Music | Action::Effects | Action::IntroPause | Action::IntroMotion
        ) || s.menu.page == Some(Page::Intro)
        {
            9.5
        } else if h > 24. {
            12.4
        } else {
            10.9
        },
        if active { INK } else { CREAM },
    );
}

fn card(f: &mut Frame, art: &Art, b: &Button, index: usize, active: bool, tick: u64) {
    let (name, image, source) = &art.previews[index];
    let Vec2 { x, y } = b.centre;
    let Vec2 { x: w, y: h } = b.size;
    let tint = if active { GOLD } else { LILAC };
    f.tile(art, prop::PANEL, x, y, w, h);
    let size = vec2(w - 16., h - 34.);
    let at = vec2(x, y + 9.);
    f.rect(
        at - size * 0.5 - Vec2::ONE,
        size + Vec2::splat(2.),
        if active { GOLD } else { PLUM },
    );
    f.backdrop(image.clone(), *source, at, size);
    if !active {
        f.rect(at - size * 0.5, size, INK.with_alpha(0.33));
    }
    // Put the number and selection star in the corners to leave the
    // landmarks at the centre of each miniature visible.
    let inset = size.x * 0.5 - 11.;
    let top = at.y + size.y * 0.5 - 11.;
    f.tile(art, prop::PORTRAIT, x - inset, top, 21., 21.);
    f.text(
        format!("{:02}", Location::at(index).room + 1),
        x - inset,
        top,
        9.5,
        tint,
    );
    let label = y - 22.;
    let location = Location::at(index);
    if active {
        selected(f, art, vec2(x, label), size.x, 16.);
        f.tile(art, loot::STAR.frame(tick), x + inset, top, 17., 17.);
    }
    let colour = if active { INK } else { CREAM };
    if name == location.physical() {
        f.text(name, x, label + 0.5, 11.5, colour);
    } else {
        f.text(
            format!("{} · {}", location.physical(), name),
            x,
            label + 0.5,
            9.2,
            colour,
        );
    }
}

fn title(f: &mut Frame, a: &Art, s: &Session, t: f32) {
    let tick = s.menu.clock;
    f.rect(Vec2::ZERO, vec2(480., 270.), INK.with_alpha(0.22));
    f.tile(a, prop::SHADE, 240., 221., 480., 98.);
    f.tile(a, prop::FLOOR, 240., 21., 490., 54.);
    f.tile(a, prop::TOP, 240., 47., 486., 7.);
    f.tile(a, prop::GLOW, 134., 112., 269., 173.).color = GOLD.with_alpha(0.46);
    for i in 0..6 {
        let q = i as f32;
        let x = 19. + (q * 43.2).rem_euclid(235.) + 7. * (t * 0.8 + q).sin();
        let y = 64. + (q * 66.).rem_euclid(196.) + 7. * (t + q * 2.).cos();
        f.tile(a, ambient::FIREFLY.frame(tick + 12 * i), x, y, 11., 11.)
            .color = CREAM.with_alpha(0.83);
    }
    // Ink outline, warm block shadow, cream face. The title breathes independently of play.
    let y = 204. + (t * 1.3).sin() * 1.4;
    for i in 0..10 {
        let angle = std::f32::consts::TAU * i as f32 / 10.;
        f.text(
            "Flatspell",
            136. + 2.8 * angle.cos(),
            y - 1.5 + 3.4 * angle.sin(),
            52.,
            INK,
        );
    }
    f.text(
        "Flatspell",
        136.,
        y - 2.7,
        52.,
        Color::srgb(0.84, 0.34, 0.32),
    );
    f.text("Flatspell", 136., y, 52., CREAM);
    for (x, dy, d) in [
        (31., 15., 14.),
        (236., 23., 25.),
        (254., -2., 9.),
        (46., -24., 9.),
    ] {
        f.turned(
            a,
            if d > 20. {
                loot::STAR.frame(tick)
            } else {
                prop::SPARK
            },
            vec2(x, y + dy),
            Vec2::splat(d),
            0.23 * (t + x).cos(),
        );
    }
    for (i, x) in [(0, 69.), (1, 201.)] {
        let n = (tick + 257 * i as u64) % 510;
        let wave = actor::WAVE[i];
        let tile = if n < wave.duration {
            wave.frame(n)
        } else {
            actor::IDLE[i].frame(tick + 24 * i as u64)
        };
        f.tile(a, prop::SHADOW, x, 50., 86., 12.);
        f.tile(a, tile, x, 104., 120., 120.).flip_x = i == 1;
    }
    let buddy_y = 97. + (t * 2.).sin() * 4.;
    f.tile(a, prop::SHADOW, 134., 50., 40., 7.);
    f.tile(a, brush_buddy::FLOAT.frame(tick), 134., buddy_y, 58., 58.);
    f.tile(a, magic::SHIMMER.frame(tick), 153., buddy_y + 18., 25., 25.);
    let slot = &s.menu.slot;
    let note = if slot.offline || slot.damaged {
        slot.notice.to_string()
    } else {
        slot.current
            .as_ref()
            .map_or_else(|| "".to_owned(), Slot::describe)
    };
    if !note.is_empty() {
        f.tile(a, prop::PILL, 365., 35., 181., 18.);
        f.text(note, 365., 35.6, 8.6, MINT);
    }
}

fn controls(f: &mut Frame, a: &Art, s: &Session) {
    panel(f, a, "Controls", 230., 348., 224.);
    let line = |pad, keys| if s.using_pad { pad } else { keys };
    for (i, (key, desc)) in [
        (line("Stick", "A   D"), "Move left and right"),
        (line("A", "W"), "Jump, or kick off a wall"),
        (line("Down", "S"), "Crouch, sneak or slide"),
        (line("Y", "Q"), "Swap the leader"),
        (line("X", "Space"), "Cast a D20 or magic missile"),
        (line("Down", "S"), "Richie   /   Slam in midair"),
        (line("B", "E"), "Iulia   /   Shoot straight up"),
        (
            line("RB", "J   I   K"),
            line(
                "Strike   /   Aim with right stick",
                "Strike ahead, up, down in air",
            ),
        ),
        (line("LB", "T"), "Talk to each other"),
        (line("Start", "Esc   P"), "Pause and change rooms"),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 208. - i as f32 * 13.6;
        f.tile(a, prop::KEY, 146., y, 47., 12.6);
        f.text(key, 146., y + 0.6, 8.9, INK);
        f.text(
            desc,
            265.,
            y,
            10.,
            match i {
                5 => GOLD,
                6 => MINT,
                _ => CREAM,
            },
        );
    }
    f.text(
        "Collect three stars to open each door.",
        240.,
        71.5,
        9.4,
        GOLD,
    );
}
