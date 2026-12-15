//! Same keyboard and F8 route on both sides of the visitor comparison.
//! Deliberately uses only APIs available before visitors were introduced.
use crate::{
    Session, controls,
    menu::{Action, Page},
};
use bevy::{
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use flatspell::{Direction, Status};

pub fn install(app: &mut App) {
    app.init_resource::<Proof>()
        .add_systems(PreUpdate, keys.after(InputSystems).before(controls::sample))
        .add_systems(Last, check);
}

#[derive(Resource, Default)]
struct Proof {
    frame: u64,
    frozen: Option<String>,
    finished: u8,
}

const DEMO: u64 = 99;

fn keys(mut proof: ResMut<Proof>, s: Res<Session>, mut input: ResMut<ButtonInput<KeyCode>>) {
    use KeyCode::*;
    proof.frame += 1;
    if proof.frame == 28 {
        proof.frozen = Some(s.game.save_json().unwrap());
    }
    match proof.frame {
        26 | 97 => input.press(KeyJ),
        27 | 98 => input.release(KeyJ),
        28 | 36 | 63 | 80 => input.press(KeyP),
        29 | 37 | 64 | 81 => input.release(KeyP),
        48 => input.press(KeyR),
        49 => input.release(KeyR),
        DEMO => input.press(F8),
        100 => input.release(F8),
        _ => {}
    }
}

fn check(
    mut commands: Commands,
    target: Single<&bevy::camera::RenderTarget, With<Camera2d>>,
    mut s: ResMut<Session>,
    mut proof: ResMut<Proof>,
    mut exit: MessageWriter<AppExit>,
) {
    let frame = proof.frame;
    // Retain the original deadline through Kitchen on both builds.
    // Each further room earns 2700 ticks only after its door is crossed.
    let extra = s.game.room_index.saturating_sub(2) as u64;
    assert!(
        frame < DEMO + 2000 + extra * (2700 / 4),
        "F8 replay stalled"
    );
    assert!(!s.replay || s.game.tick <= 2700);
    assert!(s.menu.slot.current.is_none() && s.menu.slot.backup.is_none());
    if matches!(frame, 10 | 64 | 81) {
        let index = match frame {
            10 => 0,
            64 => 1,
            _ => 2,
        };
        if index > 0 {
            assert_eq!(s.menu.page, Some(Page::Pause));
        }
        s.choose(Action::Rooms);
        s.choose(Action::Practice(index));
        return;
    }

    let g = &s.game;
    let name = g.room.name.to_lowercase();
    let mut snap = |label: &str| {
        info!(
            "FLATSPELL proof={label} room={name} tick={} x={:.1} scroll={:.1}",
            g.tick, g.player.x, s.scroll
        );
        commands
            .spawn(Screenshot::image(target.as_image().unwrap().clone()))
            .observe(save_to_disk(format!("logs/native-{label}.png")));
    };

    // Each room stands still for 15 renders, four fixed ticks each.
    match frame {
        25 | 62 | 79 | 96 => {
            assert_eq!(g.tick, 60);
            assert!(s.menu.practice && !s.paused() && g.player.grounded);
            assert_eq!(g.player.x, g.room.spawn);
            assert!(g.player.swing.is_none() && g.player.cooldown == 0);
            let action = if frame == 62 { "retry" } else { "idle" };
            snap(&format!("{name}-{action}"));
        }
        27 | 98 => {
            let swing = g.player.swing.unwrap();
            assert_eq!(
                (g.tick, swing.age, swing.direction),
                (68, 7, Direction::Forward)
            );
            snap(if frame == 27 {
                "bedroom-scatter"
            } else {
                "kitchen-bob"
            });
        }
        28..=35 => {
            assert_eq!(s.menu.page, Some(Page::Pause));
            assert_eq!(&g.save_json().unwrap(), proof.frozen.as_ref().unwrap());
            if frame == 30 {
                snap("bedroom-paused");
            }
        }
        47 => {
            assert_eq!(g.tick, 116);
            assert!(!s.paused() && g.player.swing.is_none());
            snap("bedroom-gone");
        }
        DEMO.. => {
            // Compare by absolute F8 tick, including the ticks crossing doors.
            let elapsed = (frame + 1 - DEMO) * 4;
            match elapsed {
                600 | 2580 | 4560 => snap(&format!("{name}-early")),
                1380 | 3360 | 5340 => snap(&format!("{name}-late")),
                _ => {}
            }
            if g.status == Status::Won {
                proof.finished += 1;
                if proof.finished == 8 {
                    snap("won");
                } else if proof.finished == 32 {
                    info!("FLATSPELL visitors verified");
                    exit.write(AppExit::Success);
                }
            } else {
                assert!(s.replay && g.status == Status::Playing);
            }
        }
        _ => {}
    }
}
