//! Drive keyboard input before sampling and read back the resulting frame.
#[path = "../../tests/route/climb.rs"]
mod climb;
#[path = "../../tests/route/sneak.rs"]
mod sneak;

use crate::{Session, controls, menu::Action};
use bevy::{
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};

pub fn install(app: &mut App, scene: &'static str) {
    app.insert_resource(Probe {
        scene,
        steps: if scene == "sneak" {
            sneak::STEPS
        } else {
            climb::STEPS
        },
        frame: 0,
        part: 0,
        ticks: 0,
        readback: 0,
    })
    .add_systems(PreUpdate, keys.after(InputSystems).before(controls::sample))
    .add_systems(Last, check);
}

#[derive(Resource)]
pub struct Probe {
    scene: &'static str,
    steps: &'static [(u32, &'static str, &'static str)],
    frame: u32,
    part: usize,
    ticks: u32,
    readback: u32,
}

impl Probe {
    pub fn resolution(&self) -> (u32, u32) {
        match self.scene {
            "climb-small" => (480, 270),
            "climb-large" => (1920, 1080),
            _ => (1200, 675),
        }
    }
}

fn keys(mut probe: ResMut<Probe>, mut input: ResMut<ButtonInput<KeyCode>>) {
    probe.frame += 1;
    if probe.frame <= 12 {
        return;
    }
    let Some(&(_, held, _)) = probe.steps.get(probe.part) else {
        return;
    };
    for (key, code) in [
        ('D', KeyCode::KeyD),
        ('S', KeyCode::KeyS),
        ('Q', KeyCode::KeyQ),
        ('W', KeyCode::KeyW),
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
        s.menu.slot.current = Some(if probe.scene == "sneak" {
            sneak::checkpoint()
        } else {
            climb::departure()
        });
        s.choose(Action::Continue);
        return;
    }
    let Some(&(ticks, _, name)) = probe.steps.get(probe.part) else {
        // Allow the final GPU readback to finish.
        probe.readback += 1;
        if probe.readback == 12 {
            info!("FLATSPELL {} verified", probe.scene);
            exit.write(AppExit::Success);
        }
        return;
    };
    if probe.ticks < ticks {
        return;
    }

    let p = s.game.player;
    let id = s.game.active;
    let scene = probe.scene;
    assert_eq!(p.hp, s.game.tuning.max_hp);
    if scene == "sneak" {
        super::sneak::check(&s, name, probe.part);
    } else {
        assert!(s.lift > 0. && s.game.buddy);
        assert_eq!(id, usize::from(probe.part >= 2));
        assert!((38. ..=182.).contains(&(p.y - s.lift)));
        match name {
            "edge" => assert!(p.grounded && p.y == 263.),
            "rise" | "swap" => assert!(!p.grounded && p.y > 321.),
            "flag" => assert!(p.grounded && s.game.checkpoint().is_some_and(|c| c.y == p.y)),
            "return" => assert!(p.y < 280. && s.game.checkpoint().is_some()),
            _ => unreachable!(),
        }
    }
    info!(
        "FLATSPELL {scene}={name} lead={id} x={:.2} tick={}",
        p.x, s.game.tick
    );
    commands
        .spawn(Screenshot::image(target.as_image().unwrap().clone()))
        .observe(save_to_disk(format!("logs/native-{scene}-{name}.png")));
    probe.part += 1;
    probe.ticks = 0;
}
