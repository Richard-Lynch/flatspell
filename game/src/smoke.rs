//! Native visual replays for make test-native and make test-app.
pub mod fidelity;
pub mod keys;
pub mod melee;
pub mod opening;
pub mod sneak;
pub mod talk;
pub mod visitors;

use crate::{
    Session, WIDTH,
    menu::{Action, Page},
};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use flatspell::{Effect, HazardKind, PickupKind, ROOM_COUNT, Spell, Status};
use std::collections::HashSet;

/// A GPU texture keeps captures valid when the desktop window is covered.
/// Both live game cameras still run their normal render passes.
pub fn target(
    probe: Option<Res<fidelity::Probe>>,
    keyboard: Option<Res<keys::Probe>>,
    mut images: ResMut<Assets<Image>>,
    mut targets: Query<&mut bevy::camera::RenderTarget, With<Camera>>,
) {
    let (width, height) = probe
        .map(|p| p.size)
        .or_else(|| keyboard.map(|input| input.resolution()))
        .unwrap_or((1200, 675));
    let surface = images.add(Image::new_target_texture(
        width,
        height,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    for mut target in &mut targets {
        *target = surface.clone().into();
    }
}

#[derive(Default)]
pub struct Progress {
    frame: usize,
    next_room: usize,
    sleeping: bool,
    awake: bool,
    moments: HashSet<&'static str>,
    finished: usize,
    last_kitchen_frame: Option<std::time::Instant>,
    kitchen_intervals: Vec<f64>,
}

/// The replay advances four ticks per render. Look for sustained poses and
/// effects, never a one-tick button press or the exact instant of impact.
fn moment(s: &Session, taken: &mut HashSet<&'static str>) -> Option<&'static str> {
    let g = &s.game;
    let p = g.player;
    let shot = |spell, vertical, age| {
        g.projectiles.iter().any(|q| {
            q.spell == spell
                && (q.vx == 0.) == vertical
                && q.age >= age
                && (24.0..WIDTH - 24.).contains(&(q.x - s.scroll))
                && (g.room.floor + 8.0..222.).contains(&q.y)
        })
    };
    let impact = |kind| {
        g.impacts
            .iter()
            .any(|i| i.kind == kind && (6..16).contains(&i.age))
    };
    let slide = p.slide_ticks > 0
        && g.room.hazards.iter().any(|h| {
            h.kind == HazardKind::Arc
                && (p.x - h.x - h.w * 0.5).abs() < 10.
                && p.y + p.height() <= h.y
        });
    let door = s.door_seen.is_some_and(|at| g.tick - at >= 40)
        && (60.0..160.).contains(&(g.room.exit - p.x));
    // Leave enough space between the opened chest and the trailing character.
    let chest = g
        .opened
        .iter()
        .any(|c| c.x > g.room.width * 0.5 && (48.0..100.).contains(&(p.x - c.x)));
    let treasure = g.room_index == 2
        && p.x > g.room.width * 0.6
        && g.pickups
            .iter()
            .any(|item| item.kind == PickupKind::Chest && (70.0..112.).contains(&(item.x - p.x)));
    // Only one readback per render target in a frame.
    if let Some(label) = s.obstacle() {
        let capture = match (label, s.boxes) {
            ("rail", true) => "rail-bounds",
            ("tap-flow", true) => "tap-bounds",
            _ => label,
        };
        if taken.insert(capture) {
            return Some(capture);
        }
    }
    [
        (
            "enemy-warn",
            g.enemies.iter().any(|e| {
                e.kind == flatspell::EnemyKind::Bunny
                    && e.mode() == flatspell::behaviour::Mode::Warning
                    && e.progress() > 0.4
            }),
        ),
        (
            "enemy-dodge",
            g.enemies
                .iter()
                .any(|e| e.mode() == flatspell::behaviour::Mode::Dodge && e.progress() > 0.3),
        ),
        (
            "enemy-hunt",
            g.enemies.iter().any(|e| {
                e.kind == flatspell::EnemyKind::Wisp
                    && e.mode() == flatspell::behaviour::Mode::Pursuit
                    && e.progress() > 0.06
            }),
        ),
        ("slam", impact(Effect::Slam)),
        ("slide", slide),
        ("upcast", g.active == 1 && shot(Spell::Missile, true, 5)),
        ("die", g.active == 0 && shot(Spell::Die, false, 15)),
        ("missile", g.active == 1 && shot(Spell::Missile, false, 15)),
        ("spring", impact(Effect::Spring)),
        ("chest", chest),
        ("treasure", treasure),
        ("door", door),
    ]
    .into_iter()
    .find_map(|(label, visible)| (visible && taken.insert(label)).then_some(label))
}

// Exercise both new cards after the original previews. The extra 60
// renders keep the fidelity probe's sampling cadence aligned with F8.
const PRACTICE: usize = 270;
const REPLAY: usize = PRACTICE + 60 + 1;

fn practice(frame: usize) -> Option<(usize, usize)> {
    let t = frame.checked_sub(PRACTICE)?;
    (t < 60).then_some((3 + t / 30, t % 30))
}

/// Inject real presses before sampling. The saved Bedroom points down to
/// Bathroom. Reopen the picker there, then move right to Balcony.
pub fn swap_key(mut frame: Local<usize>, mut keys: ResMut<ButtonInput<KeyCode>>) {
    use KeyCode::*;
    *frame += 1;
    match *frame {
        157 => keys.press(KeyQ),
        164 => keys.release(KeyQ),
        REPLAY => keys.press(F8),
        n if n == REPLAY + 1 => keys.release(F8),
        _ => {}
    }
    if let Some((room, t)) = practice(*frame) {
        let direction = if room == 3 { ArrowDown } else { ArrowRight };
        for (key, press, release) in [
            (direction, 2, 3),
            (Enter, 6, 7),
            (KeyD, 9, 15),
            (KeyR, 17, 18),
            (KeyP, 21, 22),
        ] {
            if t == press {
                keys.press(key);
            } else if t == release {
                keys.release(key);
            }
        }
    }
}

fn check_practice(s: &mut Session, room: usize, t: usize) {
    match t {
        0 => s.choose(Action::Rooms),
        4 => {
            assert_eq!(s.menu.page, Some(Page::Rooms));
            assert_eq!(
                s.menu.buttons()[s.menu.focus].action,
                Action::Practice(room)
            );
        }
        16 => {
            assert!(s.menu.practice && !s.paused() && !s.replay);
            assert_eq!(s.game.room_index, room);
            assert!(s.game.player.x > s.game.room.spawn);
        }
        17 => {
            let g = &s.game;
            assert!(s.menu.practice && !s.paused() && !s.replay);
            assert_eq!((g.room_index, g.tick), (room, 4));
            assert_eq!((g.player.x, g.player.y), (g.room.spawn, g.room.floor));
            assert!(g.player.grounded && g.player.hp == g.tuning.max_hp);
            assert!(g.checkpoint().is_none() && g.stars == 0);
            info!("FLATSPELL practice_retry={} tick={}", g.room.name, g.tick);
        }
        26 => {
            assert_eq!(s.menu.page, Some(Page::Pause));
            if room == 4 {
                s.choose(Action::Title);
            }
        }
        _ => {}
    }
}

pub fn capture(
    mut commands: Commands,
    target: Single<&bevy::camera::RenderTarget, With<Camera2d>>,
    mut session: ResMut<Session>,
    mut progress: Local<Progress>,
    mut exit: MessageWriter<AppExit>,
) {
    progress.frame += 1;
    let mut snap = |label: &str| {
        commands
            .spawn(Screenshot::image(target.as_image().unwrap().clone()))
            .observe(save_to_disk(format!("logs/native-{label}.png")));
    };
    match progress.frame {
        40 => snap("title"),
        44 => session.choose(Action::Controls),
        55 => snap("controls"),
        60 => session.choose(Action::Back),
        65 => session.choose(Action::Rooms),
        75 => snap("rooms"),
        80 => session.choose(Action::Practice(2)),
        90 => snap("practice"),
        94 => session.pause(),
        95 => session.choose(Action::Title),
        100 => {
            if let Some(game) = &session.menu.slot.current {
                info!("FLATSPELL restored tick={}", game.tick);
                session.choose(Action::Continue);
            } else {
                session.choose(Action::Start);
                assert_eq!(session.menu.page, Some(Page::Intro));
                // Skip on this same render to preserve gameplay preview timing.
                session.choose(Action::Back);
            }
            assert_eq!(session.menu.page, None);
        }
        155 => snap("bedroom"),
        163 => snap("swap"),
        165 => {
            session.inspecting = true;
            session.boxes = true;
        }
        180 => snap("stats"),
        185 => {
            session.inspecting = false;
            session.boxes = false;
        }
        195 => session.pause(),
        205 => snap("paused"),
        210 => session.choose(Action::Title),
        215 => session.choose(Action::Start),
        223 => snap("confirm"),
        225 => session.choose(Action::Back),
        228 => session.choose(Action::Files),
        230 => session.choose(Action::BackUp),
        242 => snap("files"),
        245 => session.choose(Action::Back),
        250 => session.choose(Action::Notes),
        260 => snap("notes"),
        265 => session.choose(Action::Back),
        REPLAY => assert!(session.replay && session.menu.page.is_none()),
        _ => {}
    }
    if let Some((room, t)) = practice(progress.frame) {
        check_practice(&mut session, room, t);
    }
    let g = &session.game;
    if progress.frame >= REPLAY {
        assert!(session.replay || g.status == Status::Won);
        assert!(g.tick <= 2700, "Replay stalled in {}", g.room.name);
    }
    if session.replay && g.room.name == "Kitchen" {
        let now = std::time::Instant::now();
        if let Some(last) = progress.last_kitchen_frame.replace(now) {
            progress
                .kitchen_intervals
                .push((now - last).as_secs_f64() * 1000.);
        }
    } else if progress.last_kitchen_frame.take().is_some() {
        let times = &mut progress.kitchen_intervals;
        times.sort_by(f64::total_cmp);
        if !times.is_empty() {
            info!(
                "FLATSPELL Kitchen render intervals, {} frames, p50 {:.2} ms, p95 {:.2} ms",
                times.len(),
                times[times.len() / 2],
                times[times.len() * 95 / 100]
            );
        }
    }
    if session.replay && g.room.buddy.is_some() {
        if !progress.sleeping && !g.buddy {
            progress.sleeping = true;
            snap("sofa");
            return;
        } else if !progress.awake && g.buddy && g.tick >= 38 {
            progress.awake = true;
            snap("buddy");
            return;
        }
    }
    if session.replay && progress.next_room == g.room_index && g.tick > 62 {
        let name = if g.room_index == 0 {
            "jump".into()
        } else {
            g.room.name.to_lowercase()
        };
        info!(
            "FLATSPELL stage_frame={name} room={} tick={} x={:.0}",
            g.room.name, g.tick, g.player.x
        );
        snap(&name);
        progress.next_room += 1;
    } else if session.replay
        && let Some(label) = moment(&session, &mut progress.moments)
    {
        info!(
            "FLATSPELL capture={label} room={} tick={} x={:.0}",
            g.room.name, g.tick, g.player.x
        );
        snap(label);
    }
    if g.status == Status::Won {
        assert_eq!(progress.next_room, ROOM_COUNT, "Missing a room capture");
        assert_eq!(g.room_index + 1, ROOM_COUNT, "Early victory");
        assert!(g.unlocked() && g.buddy && session.menu.page == Some(Page::Won));
        progress.finished += 1;
        if progress.finished == 10 {
            snap("won");
        }
        if progress.finished == 35 {
            exit.write(AppExit::Success);
        }
    }
    if session.replay {
        // Capture each effect normally, then check the very next render with F4 outlines.
        session.boxes = [("rail", "rail-bounds"), ("tap-flow", "tap-bounds")]
            .iter()
            .any(|(normal, bounds)| {
                progress.moments.contains(*normal) && !progress.moments.contains(*bounds)
            });
    }
}
