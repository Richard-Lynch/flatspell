//! Drive keyboard input before sampling and read back the resulting frame.
#[path = "../../tests/route/sneak.rs"]
mod route;

use crate::{Session, atlas::actor, controls, menu::Action};
use bevy::{
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use flatspell::{HazardKind, PLAYER_WIDTH};

pub fn install(app: &mut App) {
    app.init_resource::<Probe>()
        .add_systems(PreUpdate, keys.after(InputSystems).before(controls::sample))
        .add_systems(Last, check);
}

#[derive(Resource, Default)]
struct Probe {
    frame: u32,
    part: usize,
    ticks: u32,
    readback: u32,
}

fn keys(mut probe: ResMut<Probe>, mut input: ResMut<ButtonInput<KeyCode>>) {
    probe.frame += 1;
    if probe.frame <= 12 {
        return;
    }
    let Some(&(_, held, _)) = route::STEPS.get(probe.part) else {
        return;
    };
    for (key, code) in [
        ('D', KeyCode::KeyD),
        ('S', KeyCode::KeyS),
        ('Q', KeyCode::KeyQ),
    ] {
        if held.contains(key) {
            input.press(code);
        } else {
            input.release(code);
        }
    }
    probe.ticks += 4;
}

fn check(
    mut commands: Commands,
    target: Single<&bevy::camera::RenderTarget, With<Camera2d>>,
    mut s: ResMut<Session>,
    mut probe: ResMut<Probe>,
    mut exit: MessageWriter<AppExit>,
) {
    if probe.frame == 12 {
        s.menu.slot.current = Some(route::checkpoint());
        s.choose(Action::Continue);
        return;
    }
    let Some(&(ticks, _, name)) = route::STEPS.get(probe.part) else {
        // Allow the final GPU readback to finish.
        probe.readback += 1;
        if probe.readback == 12 {
            info!("FLATSPELL sneak verified");
            exit.write(AppExit::Success);
        }
        return;
    };
    if probe.ticks < ticks {
        return;
    }
    let p = s.game.player;
    let id = s.game.active;
    assert_eq!(p.hp, s.game.tuning.max_hp);
    let clips = match name {
        "still" | "stop" => {
            assert_eq!(p.vx, 0.);
            actor::CROUCH
        }
        "run" => actor::RUN,
        "slide" => {
            assert!(p.slide_ticks > 0);
            actor::SLIDE
        }
        _ => {
            assert_eq!(p.slide_ticks, 0);
            assert!(p.crouching && p.vx > 0.);
            actor::SNEAK
        }
    };
    assert_eq!(id, usize::from(probe.part >= 4));
    let frame = s.animation[0].frame(id);
    assert!(clips[id].frames.contains(&frame), "Wrong {name} drawing");
    if name == "under" || name == "clear" {
        let arc = s
            .game
            .room
            .hazards
            .iter()
            .find(|h| h.kind == HazardKind::Arc)
            .unwrap();
        assert!(p.y + p.height() <= arc.y);
        if name == "under" {
            assert!((p.x - arc.x - arc.w * 0.5).abs() < 4.);
        } else {
            assert!(p.x - PLAYER_WIDTH * 0.5 > arc.x + arc.w);
        }
    }
    info!(
        "FLATSPELL sneak={name} lead={id} x={:.2} tick={}",
        p.x, s.game.tick
    );
    commands
        .spawn(Screenshot::image(target.as_image().unwrap().clone()))
        .observe(save_to_disk(format!("logs/native-sneak-{name}.png")));
    probe.part += 1;
    probe.ticks = 0;
}
