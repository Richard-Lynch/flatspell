//! Optional conversation, isolated from the normal replay and its previews.
use crate::{
    Session, controls,
    menu::{Action, Page},
};
use bevy::{
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
};
use flatspell::GameEvent;

pub fn install(app: &mut App) {
    app.init_resource::<Proof>()
        .add_systems(PreUpdate, keys.after(InputSystems).before(controls::sample))
        .add_systems(Last, check);
}

#[derive(Resource, Default)]
struct Proof {
    frame: usize,
    frozen: u64,
    pictures: [Option<Vec<u8>>; 2],
}

fn keys(mut proof: ResMut<Proof>, s: Res<Session>, mut input: ResMut<ButtonInput<KeyCode>>) {
    use KeyCode::*;
    proof.frame += 1;
    match proof.frame {
        40 | 86 => {
            proof.frozen = s.game.tick;
            input.press(KeyT);
        }
        43 | 89 => input.release(KeyT),
        52 | 76 | 90 => input.press(Space),
        59 => input.release(Space),
        64 | 68 | 72 => input.press(Enter),
        65 | 69 | 73 => input.release(Enter),
        // Keep both gameplay buttons down through each kind of dismissal.
        74 | 91 => input.press(KeyW),
        84 | 102 => {
            input.release(Space);
            input.release(KeyW);
        }
        94 => input.press(Escape),
        95 => input.release(Escape),
        104 => {
            proof.frozen = s.game.tick;
            input.press(KeyP);
        }
        105 => input.release(KeyP),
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
    let frame = proof.frame;
    if frame == 10 {
        s.choose(Action::Rooms);
        s.choose(Action::Practice(0));
    }
    if frame < 40 {
        return;
    }
    let g = &s.game;
    assert!(s.menu.practice && g.room_index == 0 && !s.menu.title_scene());
    assert!(g.player.grounded && g.player.attack == 0 && g.projectiles.is_empty());
    assert!(
        !s.events
            .iter()
            .any(|e| matches!(e, GameEvent::Jump | GameEvent::Cast(_)))
    );
    let line = match frame {
        40..=51 | 86..=89 => Some(0),
        52..=63 | 90..=93 => Some(1),
        64..=67 => Some(2),
        68..=71 => Some(3),
        72..=75 => Some(4),
        _ => None,
    };
    if let Some(line) = line {
        assert_eq!(s.menu.page, Some(Page::Talk), "frame {frame}");
        assert_eq!(s.menu.talk_line, line, "frame {frame}");
        assert_eq!(g.tick, proof.frozen, "world moved during conversation");
        if matches!(frame, 49 | 61) {
            let label = if line == 0 { "talk" } else { "talk-next" };
            commands
                .spawn(Screenshot::image(target.as_image().unwrap().clone()))
                .observe(save_to_disk(format!("logs/native-{label}.png")))
                .observe(
                    move |shot: On<ScreenshotCaptured>, mut proof: ResMut<Proof>| {
                        proof.pictures[line] = shot.image.data.clone();
                    },
                );
        }
    } else if frame < 104 {
        assert_eq!(s.menu.page, None, "frame {frame}");
        if matches!(frame, 85 | 103) {
            assert!(g.tick > proof.frozen, "play did not resume");
        }
    } else {
        assert_eq!(s.menu.page, Some(Page::Pause));
        assert_eq!(g.tick, proof.frozen);
        if frame >= 112 && readback.ready() {
            let [Some(first), Some(next)] = &proof.pictures else {
                panic!("missing dialogue capture");
            };
            compare(first, next);
            info!("FLATSPELL dialogue verified");
            exit.write(AppExit::Success);
        }
    }
}

// The shared smoke target is 1200 × 675 RGBA. Check the actual dialogue
// panel and leave some tolerance for small ambient changes above it.
fn compare(first: &[u8], next: &[u8]) {
    assert_eq!(first.len(), 1200 * 675 * 4);
    assert_eq!(next.len(), first.len());
    let mut panel = 0;
    let mut sky = 0;
    let pairs = first.as_chunks::<4>().0.iter().zip(next.as_chunks::<4>().0);
    for (i, (a, b)) in pairs.enumerate() {
        if a[..3].iter().zip(b).any(|(x, y)| x.abs_diff(*y) > 40) {
            let (x, y) = (i % 1200, i / 1200);
            if (85..1115).contains(&x) && (162..438).contains(&y) {
                panel += 1;
            } else if y < 125 {
                sky += 1;
            }
        }
    }
    assert!(panel > 1000, "speaker change affected only {panel} pixels");
    assert!(sky < 7500, "room changed by {sky} pixels above the panel");
}
