//! Input and GPU proof for the opening. Each render advances four fixed ticks.
use crate::{
    Session, controls,
    menu::{Action, Page},
};
use bevy::{
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
};
use flatspell::{GameEvent, Status};

pub fn install(app: &mut App) {
    app.init_resource::<Proof>()
        .add_systems(PreUpdate, keys.after(InputSystems).before(controls::sample))
        .add_systems(Last, check);
}

const START: usize = 48;
// Four ticks per render plus room for the final pose and readback.
// A replay always uses the duration of the longest shot in its script.
fn step() -> usize {
    let longest = crate::opening::script()
        .beats
        .iter()
        .map(|b| b.ticks)
        .max()
        .unwrap();
    longest.div_ceil(4).max(8) as usize + 5
}

fn play_frame() -> usize {
    START + crate::opening::script().beats.len() * step()
}

#[derive(Resource, Default)]
struct Proof {
    frame: usize,
    paused_at: u64,
    pictures: Vec<Vec<[u8; 4]>>,
}

fn keys(mut proof: ResMut<Proof>, s: Res<Session>, mut input: ResMut<ButtonInput<KeyCode>>) {
    use KeyCode::*;
    if proof.frame == 0 {
        proof
            .pictures
            .resize(crate::opening::script().beats.len() + 1, Vec::new());
    }
    proof.frame += 1;
    let frame = proof.frame;
    match frame {
        12 => {
            input.press(KeyM);
            input.press(KeyN);
        }
        13 => {
            input.release(KeyM);
            input.release(KeyN);
        }
        24 => {
            proof.paused_at = s.menu.intro.elapsed;
            input.press(KeyP);
        }
        32 => input.press(KeyP),
        25 | 33 => input.release(KeyP),
        35 | 40 => input.press(KeyR),
        36 | 41 => input.release(KeyR),
        44 => input.press(Escape),
        45 => input.release(Escape),
        START => input.press(Enter),
        52 => input.release(Enter),
        _ => {}
    }
    // Hold Space for several renders to catch double advances. Hold W as
    // well through the final transition to exercise the gameplay guards.
    if (START + step()..=play_frame() + 5).contains(&frame) {
        match (frame - START) % step() {
            0 => input.press(Space),
            5 => input.release(Space),
            _ => {}
        }
    }
    if frame == play_frame() - 2 {
        input.press(KeyW);
    } else if frame == play_frame() + 5 {
        input.release(KeyW);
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
    if frame == 20 {
        s.choose(Action::WatchIntro);
    }
    if frame >= 20 {
        assert!(
            !s.audio.music && !s.audio.effects,
            "opening changed the mute settings"
        );
    }
    let m = &s.menu;
    if frame < play_frame() {
        assert_eq!(s.game.tick, 0, "gameplay advanced behind the opening");
        if frame < START {
            assert!(m.slot.current.is_none() && m.slot.backup.is_none());
        } else {
            let saved = m
                .slot
                .current
                .as_ref()
                .expect("New game must save before the first beat");
            assert_eq!((saved.room_index, saved.tick), (0, 0));
        }
        if frame < 20 || (44..START).contains(&frame) {
            assert_eq!(m.page, Some(Page::Title));
            return;
        }
        let intro = &m.intro;
        assert_eq!(m.page, Some(Page::Intro), "frame {frame}");
        assert_eq!(intro.preview, frame < START);
        assert_eq!(intro.beat, frame.saturating_sub(START) / step());
        assert_eq!(intro.still, (35..40).contains(&frame));
        assert_eq!(intro.paused, (24..32).contains(&frame));
        if intro.paused {
            assert!(proof.paused_at > 0);
            assert_eq!(intro.elapsed, proof.paused_at);
        } else if frame == 34 {
            assert!(intro.elapsed > proof.paused_at, "scene failed to resume");
        }
    } else {
        let game = &s.game;
        assert_eq!(m.page, None);
        assert!(!m.practice && !s.replay && game.room_index == 0);
        assert_eq!(game.status, Status::Playing);
        assert!(game.player.grounded && game.player.attack == 0 && game.projectiles.is_empty());
        assert!(
            !s.events
                .iter()
                .any(|e| matches!(e, GameEvent::Jump | GameEvent::Cast(_)))
        );
        if frame == play_frame() {
            assert!(m.intro.curtain() > 0.);
        } else if frame >= play_frame() + 10 {
            assert_eq!(m.intro.curtain(), 0.);
        }
        if frame >= play_frame() + step().max(20) && readback.ready() {
            assert!(
                proof.pictures.iter().all(|p| !p.is_empty()),
                "missing opening capture"
            );
            assert!(game.tick > 0);
            compare(&proof.pictures);
            info!("FLATSPELL opening verified");
            exit.write(AppExit::Success);
        }
    }

    let beats = &crate::opening::script().beats;
    if frame >= START && (frame - START) % step() == step() - 3 {
        let index = (frame - START) / step();
        if index > beats.len() {
            return;
        }
        let label = if index == beats.len() {
            "intro-play".to_string()
        } else {
            format!("intro-{}", index + 1)
        };
        commands
            .spawn(Screenshot::image(target.as_image().unwrap().clone()))
            .observe(save_to_disk(format!("logs/native-{label}.png")))
            .observe(
                move |shot: On<ScreenshotCaptured>, mut proof: ResMut<Proof>| {
                    let data = shot.image.data.as_deref().unwrap();
                    assert_eq!(data.len(), 1200 * 675 * 4);
                    // Compare only the illustrated area, excluding all captions and controls.
                    proof.pictures[index] = data.as_chunks::<4>().0[..1200 * 405]
                        .iter()
                        .step_by(19)
                        .copied()
                        .collect();
                },
            );
    }
}

fn compare(pictures: &[Vec<[u8; 4]>]) {
    for (index, image) in pictures.iter().enumerate() {
        let colours: std::collections::HashSet<_> = image.iter().collect();
        assert!(colours.len() > 100, "blank {} capture", index + 1);
        for (previous, prior) in pictures[..index].iter().enumerate() {
            // Two consecutive lines may deliberately share one shot.
            let beats = &crate::opening::script().beats;
            if index < beats.len() && beats[index].shot == beats[previous].shot {
                continue;
            }
            let changed = image
                .iter()
                .zip(prior)
                .filter(|(a, b)| {
                    a[..3]
                        .iter()
                        .zip(b.iter())
                        .any(|(x, y)| x.abs_diff(*y) > 40)
                })
                .count();
            assert!(changed > image.len() / 200, "stale {} capture", index + 1);
        }
    }
}
