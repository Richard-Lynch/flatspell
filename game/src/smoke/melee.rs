//! Real keyboard presses through the normal display and fixed-update systems.
use crate::{Session, controls, menu::Action};
use bevy::{
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use flatspell::Direction;

pub fn install(app: &mut App) {
    app.init_resource::<Proof>()
        .add_systems(PreUpdate, keys.after(InputSystems).before(controls::sample))
        .add_systems(Last, check);
}

#[derive(Resource, Default)]
struct Proof {
    frame: usize,
    frozen: Option<String>,
}

fn keys(mut proof: ResMut<Proof>, s: Res<Session>, mut input: ResMut<ButtonInput<KeyCode>>) {
    use KeyCode::*;
    proof.frame += 1;
    if proof.frame == 42 {
        proof.frozen = Some(s.game.save_json().unwrap());
    }
    match proof.frame {
        36 => input.press(Space),
        37 => input.release(Space),
        40 => input.press(KeyJ),
        41 => input.release(KeyJ),
        42 | 46 => input.press(KeyP),
        43 => {
            input.release(KeyP);
            input.press(KeyK);
        }
        44 => input.release(KeyK),
        47 => {
            input.release(KeyP);
            input.press(KeyQ);
            input.press(KeyE);
        }
        48 => {
            input.release(KeyQ);
            input.release(KeyE);
        }
        49 => input.press(KeyI),
        50 => input.release(KeyI),
        53 => input.press(KeyW),
        57 => input.press(KeyK),
        58 => {
            input.release(KeyK);
            input.release(KeyW);
        }
        _ => {}
    }
}

fn check(
    mut commands: Commands,
    target: Single<&bevy::camera::RenderTarget, With<Camera2d>>,
    mut s: ResMut<Session>,
    proof: Res<Proof>,
    mut exit: MessageWriter<AppExit>,
    mut readback: super::readback::Readback,
) {
    let (hero, direction, label) = match proof.frame {
        10 => {
            s.choose(Action::Rooms);
            s.choose(Action::Practice(0));
            return;
        }
        40 => (0, Direction::Forward, "strike"),
        42..=45 => {
            assert!(s.paused());
            assert_eq!(&s.game.save_json().unwrap(), proof.frozen.as_ref().unwrap());
            return;
        }
        49 => {
            assert!(s.game.player.reserve_cooldown > 0);
            (1, Direction::Up, "strike-up")
        }
        57 => (1, Direction::Down, "strike-down"),
        86.. => {
            assert_eq!(
                (s.game.player.cooldown, s.game.player.reserve_cooldown),
                (0, 0)
            );
            assert!(s.game.player.swing.is_none());
            if readback.ready() {
                info!("FLATSPELL melee verified");
                exit.write(AppExit::Success);
            }
            return;
        }
        _ => return,
    };
    let p = &s.game.player;
    let swing = p.swing.unwrap();
    assert_eq!((s.game.active, swing.direction), (hero, direction));
    assert!(p.cooldown > 0 && p.strike_bounds().is_some());
    commands
        .spawn(Screenshot::image(target.as_image().unwrap().clone()))
        .observe(save_to_disk(format!("logs/native-{label}.png")));
}
