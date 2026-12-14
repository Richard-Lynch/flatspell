//! On-screen controls and prompts are in the same 480 by 270 safe area as play.
use crate::{
    NAMES, Session, WIDTH,
    atlas::{loot, magic, prop},
    debug::{self, Stats},
    draw::Frame,
    stage::Art,
};
use bevy::prelude::*;
use flatspell::{Game, PickupKind, STARS_PER_ROOM, Status, TICKS_PER_SECOND};

const INK: Color = Color::srgb(0.17, 0.09, 0.21);
const CREAM: Color = Color::srgb(1., 0.96, 0.82);
const GOLD: Color = Color::srgb(1., 0.80, 0.48);
const MINT: Color = Color::srgb(0.55, 1., 0.86);

pub fn draw(f: &mut Frame, a: &Art, s: &Session, stats: &Stats) {
    let g = &s.game;
    if s.boxes {
        debug::outlines(f, s);
    }
    f.tile(a, prop::SHADE, 240., 245., 480., 50.).color = Color::WHITE.with_alpha(0.65);

    f.tile(a, prop::PILL, 70., 249., 121., 24.);
    f.tile(a, prop::PORTRAIT, 23., 249., 30., 30.);
    f.portrait(a, g.active, vec2(23., 250.));
    f.text(NAMES[g.active], 55., 249.2, 10., CREAM);
    let capacity = usize::from(g.tuning.max_hp);
    let d = 51. / capacity.max(1) as f32;
    for i in 0..capacity {
        let size = (d - 0.35).min(10.);
        f.tile(
            a,
            if i < usize::from(g.player.hp) {
                prop::HEART
            } else {
                prop::EMPTY_HEART
            },
            73. + (i as f32 + 0.5) * d,
            249.,
            size,
            size,
        );
    }

    powers(f, a, g);
    room_strip(f, a, g);

    f.tile(a, prop::BADGE, 359., 249., 54., 23.);
    f.tile(a, loot::NUG.frame(g.tick), 346., 249., 16., 16.);
    f.text(g.nugs.to_string(), 367., 249., 10.6, CREAM);
    f.tile(a, prop::PILL, 432., 249., 78., 23.);
    for i in 0..STARS_PER_ROOM {
        f.tile(
            a,
            if i < g.stars {
                prop::STAR
            } else {
                prop::EMPTY_STAR
            },
            407. + i as f32 * 13.5,
            249.,
            12.,
            12.,
        );
    }
    f.text(
        format!("{} / {}", g.stars, STARS_PER_ROOM),
        453.,
        249.,
        9.6,
        if g.unlocked() { MINT } else { GOLD },
    );

    if s.replay {
        f.tile(a, prop::PILL, 240., 15., 142., 19.);
        f.text("Replay    •    F8 to take over", 240., 15., 9., CREAM);
    } else if g.status == Status::Playing && !s.paused {
        controls(f, a, s.using_pad, g.active);
    }

    if g.status == Status::Playing
        && !s.paused
        && !s.inspecting
        && !s.boxes
        && (g.can_wake_buddy() || (g.buddy && s.buddy.perched()))
    {
        let tip = if g.buddy {
            "Buddy joined! Stars heal a heart."
        } else if s.using_pad {
            "Cast with X to wake Buddy"
        } else {
            "Cast with Space to wake Buddy"
        };
        f.tile(a, prop::PILL, 240., 212., 161., 19.);
        f.text(tip, 240., 212.5, 8.7, MINT);
    }

    if !s.started && !s.paused && !s.inspecting && !s.boxes {
        f.tile(a, prop::PANEL, 80., 116., 137., 43.);
        f.tile(a, prop::LEAF, 19., 135., 13., 15.);
        f.text("One joint and we’re tiny?!", 80., 123., 9.6, GOLD);
        f.text("Find 3 stars to open the door.", 80., 110., 8.3, CREAM);
    } else if g.status == Status::Playing && !s.paused && !s.inspecting {
        if g.unlocked_at
            .is_some_and(|at| g.tick - at < u64::from(TICKS_PER_SECOND) * 2)
        {
            f.tile(a, prop::PILL, 420., 224., 102., 17.);
            f.text("Door unlocked", 414., 224., 8.6, MINT);
            f.tile(a, prop::ARROW, 457., 224., 10., 10.);
        } else if g.room.exit - s.scroll <= WIDTH
            && g.pickups
                .iter()
                .any(|p| p.kind == PickupKind::Star && p.x < s.scroll)
        {
            f.tile(a, prop::PILL, 423., 224., 96., 17.);
            f.tile(a, prop::ARROW, 388., 224., 10., 10.).flip_x = true;
            f.text("Missed a star", 430., 224., 8.6, GOLD);
        }
    }

    if g.status != Status::Playing || (s.paused && !s.inspecting) {
        modal(f, a, s);
    }
    #[cfg(not(feature = "inspector"))]
    if s.inspecting {
        debug::compact(f, a, stats);
    }
    #[cfg(feature = "inspector")]
    let _ = stats;
}

/// The remaining stars stay at their world positions, even when taken out of order.
fn room_strip(f: &mut Frame, a: &Art, g: &Game) {
    f.tile(a, prop::PILL, 240., 248.5, 144., 32.);
    f.tile(a, prop::GEM, 203., 253., 10., 10.);
    f.text(
        format!("{:02}   {}", g.room_index + 1, g.room.name),
        246.,
        253.6,
        10.2,
        CREAM,
    );
    let track = vec2(184., 239.);
    let progress = |x: f32| 112. * (x / g.room.width).clamp(0., 1.);
    let distance = progress(g.player.x);
    f.rect(track, vec2(112., 1.4), CREAM.with_alpha(0.32));
    f.rect(track, vec2(distance, 1.4), MINT.with_alpha(0.86));
    for item in g.pickups.iter().filter(|p| p.kind == PickupKind::Star) {
        // Keep stars above the player marker when directly overhead.
        f.tile(a, prop::STAR, track.x + progress(item.x), 244., 7.5, 7.5);
    }
    let x = track.x + distance;
    f.tile(a, prop::DISC, x, 239.7, 6., 6.).color = INK;
    f.tile(a, prop::DISC, x, 239.7, 4., 4.).color = MINT;
}

fn powers(f: &mut Frame, a: &Art, g: &Game) {
    let spell = if g.active == 0 {
        magic::ROLL
    } else {
        magic::MISSILE
    };
    let mut x = 34.;
    for (ticks, icon) in [(g.power_ticks, spell), (g.magnet_ticks, loot::MAGNET)] {
        if ticks == 0 {
            continue;
        }
        let seconds = u32::from(ticks).div_ceil(TICKS_PER_SECOND);
        f.tile(a, prop::BADGE, x, 224., 49., 18.);
        f.tile(a, icon.frame(g.tick), x - 11., 224., 14., 14.);
        f.text(
            format!("{seconds}s"),
            x + 7.,
            224.3,
            8.8,
            if seconds <= 3 { GOLD } else { MINT },
        );
        x += 53.;
    }
}

fn controls(f: &mut Frame, a: &Art, pad: bool, active: usize) {
    let special = if active == 0 {
        ("S", "Down", "Air slam")
    } else {
        ("E", "B", "Upcast")
    };
    for (centre, (key, button, action)) in [
        (39., ("A  D", "Stick", "Move")),
        (98., ("W", "A", "Jump")),
        (166., ("S", "Down", "Duck / Slide")),
        (241., ("Space", "X", "Cast")),
        (310., special),
        (372., ("J", "Y", "Swap")),
        (435., ("P", "Start", "Pause")),
    ] {
        let key = if pad { button } else { key };
        let width = (key.len() as f32 * 4.3 + 8.).max(13.);
        let key_x = centre - 2. - action.len() as f32 * 2.1;
        f.tile(a, prop::KEY, key_x, 15., width, 13.);
        f.text(key, key_x, 15.75, 7.7, INK);
        f.text(action, centre + 2. + width * 0.5, 15.6, 8.5, CREAM);
    }
}

fn modal(f: &mut Frame, a: &Art, s: &Session) {
    let (title, subtitle, line1, line2, button) = match s.game.status {
        Status::Playing => (
            "Flatspell",
            "PAUSED",
            "Collect three stars in each room.",
            "Hold towards a wall, then jump to kick off.",
            if s.using_pad {
                "Start    Resume"
            } else {
                "P    Resume       R    Retry room"
            },
        ),
        Status::Dead => (
            "Out of hearts",
            "TRY AGAIN",
            "Dust bunnies and moths bite. Cast to clear a path.",
            "Jump over green spills and rising steam.",
            if s.using_pad {
                "A    Retry room"
            } else {
                "Enter    Retry room"
            },
        ),
        Status::Won => (
            "Full size again!",
            "ALL STARS FOUND",
            "The kitchen clicks back into place.",
            "Maybe we should order in.",
            if s.using_pad {
                "A    Play again"
            } else {
                "Enter    Play again"
            },
        ),
    };
    f.rect(
        Vec2::ZERO,
        vec2(480., 270.),
        Color::srgba(0.051, 0.029, 0.13, 0.70),
    );
    f.tile(a, prop::PANEL, 240., 134., 264., 151.);
    for (i, tile) in [prop::SPARK, prop::STAR, prop::SPARK]
        .into_iter()
        .enumerate()
    {
        let size = if i == 1 { 27. } else { 12. };
        f.tile(a, tile, 217. + 23. * i as f32, 204., size, size)
            .color = if tile == prop::STAR {
            Color::WHITE
        } else {
            GOLD
        };
    }
    f.text(subtitle, 240., 181., 9.3, MINT);
    f.text(title, 240., 158., 22., GOLD);
    f.text(line1, 240., 133., 9., CREAM);
    f.text(line2, 240., 120., 9., CREAM);
    f.tile(a, prop::PILL, 240., 91., 177., 24.);
    f.text(button, 240., 91.3, 10.5, CREAM);
}
