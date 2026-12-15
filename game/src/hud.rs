//! On-screen controls and prompts are in the same 480 by 270 safe area as play.
use crate::{
    NAMES, Session, WIDTH,
    atlas::{actor, loot, magic, prop},
    debug::{self, Stats},
    draw::Frame,
    stage::Art,
};
use bevy::prelude::*;
use flatspell::{Game, Location, PickupKind, STARS_PER_ROOM, Status, TICKS_PER_SECOND};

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
    f.portrait(a, actor::IDLE[g.active].frame(0), vec2(23., 250.), 20.);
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

    spells(f, a, g);
    powers(f, a, g);
    room_strip(f, a, g);

    if let Some(at) = g.checkpoint()
        && g.opened
            .iter()
            .any(|c| c.x == at.x && c.y == at.y + 12. && g.tick.saturating_sub(c.opened_at) < 100)
    {
        f.tile(a, prop::PILL, 418., 222., 108., 18.);
        f.tile(a, prop::CHECKPOINT, 378., 222., 15., 15.);
        f.text("Checkpoint set", 427., 222., 9., MINT);
    }
    if let Some(route) = g.room.routes.iter().find(|r| {
        (r.checkpoint.x..r.landing.x).contains(&g.player.x) && g.player.y > r.landing.y + 25.
    }) {
        // Keep the actual return ledge marked while it is below the viewport.
        let landing = route.landing;
        let x = landing.x - s.scroll;
        if (12. ..WIDTH - 12.).contains(&x) {
            let y = (landing.y - s.lift + 30.).max(35.) + 2. * (g.tick as f32 * 0.09).sin();
            f.tile(a, prop::DISC, x, y, 16., 16.).color = INK.with_alpha(0.82);
            f.turned(
                a,
                prop::ARROW,
                vec2(x, y),
                Vec2::splat(12.),
                -std::f32::consts::FRAC_PI_2,
            );
        }
    }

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

    let location = Location::at(g.room_index);
    let announce = location.room == 0 && g.tick < u64::from(TICKS_PER_SECOND) * 3;
    if announce && !s.paused() && !s.inspecting {
        let trail = if !s.replay && s.menu.practice {
            "    /    Practice"
        } else if !s.replay && s.menu.slot.offline {
            "    /    Saving unavailable"
        } else {
            ""
        };
        f.tile(
            a,
            prop::PILL,
            240.,
            218.,
            if trail.is_empty() { 143. } else { 202. },
            17.,
        );
        f.text(
            format!(
                "Stage {}   ·   {}{}",
                location.stage + 1,
                location.theme(),
                trail
            ),
            240.,
            218.4,
            8.8,
            MINT,
        );
    } else if !s.replay && (s.menu.practice || s.menu.slot.offline) {
        f.tile(a, prop::PILL, 240., 218., 115., 16.);
        f.text(
            if s.menu.practice {
                "Practice  •  no saves"
            } else {
                "Saving unavailable"
            },
            240.,
            218.,
            8.,
            GOLD,
        );
    }
    // As the floor scrolls away, keep the hints legible over the loot.
    if s.lift > 0. && !s.replay {
        let alpha = (s.lift / 26.).min(1.);
        let scrim = f.tile(a, prop::SHADE, 240., 22., WIDTH, 44.);
        scrim.flip_y = true;
        scrim.color = Color::WHITE.with_alpha(alpha);
        f.rect(
            Vec2::ZERO,
            vec2(WIDTH, 26.),
            Color::srgba(0.08, 0.045, 0.15, 0.59 * alpha),
        );
    }
    if s.replay {
        f.tile(a, prop::PILL, 240., 15., 142., 19.);
        f.text("Replay    •    F8 to take over", 240., 15., 9., CREAM);
    } else if g.status == Status::Playing && !s.paused() {
        controls(f, a, s);
    }

    if g.status == Status::Playing
        && !s.paused()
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
        let y = if s.menu.practice || s.menu.slot.offline {
            198.
        } else {
            212.
        };
        f.tile(a, prop::PILL, 240., y, 161., 19.);
        f.text(tip, 240., y + 0.5, 8.7, MINT);
    }

    if !s.started && !s.paused() && !s.inspecting && !s.boxes {
        f.tile(a, prop::PANEL, 80., 116., 137., 43.);
        f.tile(a, prop::LEAF, 19., 135., 13., 15.);
        f.text("Jump onto the books!", 80., 123., 9.6, GOLD);
        f.text("Find 3 stars to open the door.", 80., 110., 8.3, CREAM);
    } else if g.status == Status::Playing && !s.paused() && !s.inspecting {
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
    let high =
        g.room.routes.iter().find(|r| {
            (r.entry.x..r.landing.x).contains(&g.player.x) && g.player.y > r.entry.y + 49.
        });
    let location = Location::at(g.room_index);
    let name = high.map_or_else(
        || location.label(),
        |r| format!("{}·{}  {}", location.stage + 1, location.room + 1, r.name),
    );
    let icon = if high.is_some() {
        prop::TRAIL
    } else {
        prop::GEM
    };
    f.tile(a, icon, 184., 253., 12., 12.);
    f.text(
        name,
        246.,
        253.6,
        if high.is_some() { 9. } else { 10.2 },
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

fn charge(remaining: u16, duration: u16) -> f32 {
    if remaining == 0 {
        1.
    } else {
        1. - f32::from(remaining) / f32::from(duration.max(remaining))
    }
}

fn spells(f: &mut Frame, a: &Art, g: &Game) {
    let p = &g.player;
    let icons = [prop::DIE, prop::FLOWER];
    let colours = [GOLD, MINT];
    f.tile(a, prop::PILL, 70., 224., 121., 19.);
    // The shorter meter tracks the other hero even while they follow.
    for (hero, remaining, total, x, w, size) in [
        (g.active, p.cooldown, p.cooldown_total, 32., 41., 16.),
        (
            g.active ^ 1,
            p.reserve_cooldown,
            p.reserve_cooldown_total,
            113.,
            11.,
            12.,
        ),
    ] {
        let tint = colours[hero];
        let value = charge(remaining, total);
        let icon = f.tile(a, icons[hero], x - size * 0.58, 224., size, size);
        if remaining > 0 {
            icon.color = Color::srgb(0.74, 0.72, 0.84);
        }
        f.rect(vec2(x, 222.), vec2(w, 4.), Color::srgb(0.36, 0.26, 0.42));
        if value > 0. {
            f.rect(vec2(x, 222.), vec2(w * value, 4.), tint);
        }
        if hero == g.active {
            let text = if remaining == 0 {
                "Ready".to_owned()
            } else {
                let tenths = (u32::from(remaining) * 10).div_ceil(TICKS_PER_SECOND);
                format!("{}.{}s", tenths / 10, tenths % 10)
            };
            f.text(
                text,
                86.5,
                224.5,
                8.,
                if remaining == 0 { tint } else { CREAM },
            );
        }
    }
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
        f.tile(a, prop::BADGE, x, 204., 49., 18.);
        f.tile(a, icon.frame(g.tick), x - 11., 204., 14., 14.);
        f.text(
            format!("{seconds}s"),
            x + 7.,
            204.3,
            8.8,
            if seconds <= 3 { GOLD } else { MINT },
        );
        x += 53.;
    }
}

fn controls(f: &mut Frame, a: &Art, s: &Session) {
    let p = s.game.player;
    let low = if s.animation[0].sneaking() {
        "Sneak"
    } else if p.crouching && p.slide_ticks == 0 {
        "Duck"
    } else {
        "Slide"
    };
    let special = if s.game.active == 0 {
        ("S", "Down", "Air slam")
    } else {
        ("E", "B", "Upcast")
    };
    for (centre, (key, button, action)) in [
        (31., ("A  D", "Stick", "Move")),
        (80., ("W", "A", "Jump")),
        (129., ("S", "Down", low)),
        (184., ("Space", "X", "Cast")),
        (243., ("J I K", "RB", "Strike")),
        (304., special),
        (353., ("Q", "Y", "Swap")),
        (399., ("T", "LB", "Talk")),
        (447., ("P", "Start", "Pause")),
    ] {
        let key = if s.using_pad { button } else { key };
        let width = (key.len() as f32 * 4.3 + 8.).max(13.);
        let key_x = centre - 2. - action.len() as f32 * 2.1;
        f.tile(a, prop::KEY, key_x, 15., width, 13.);
        f.text(key, key_x, 15.75, 7.7, INK);
        f.text(action, centre + 2. + width * 0.5, 15.6, 8.5, CREAM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hud_tracks_the_actual_recharge_including_legacy_saves() {
        assert_eq!(charge(0, 0), 1.);
        for duration in [26, flatspell::SPELL_TICKS, flatspell::CHARGED_TICKS] {
            assert_eq!(charge(duration, duration), 0.);
            assert_eq!(charge(duration / 2, duration), 0.5);
            assert!(charge(1, duration) < 1.);
        }
    }
}
