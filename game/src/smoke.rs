//! Native visual replay. Invoked by make test-native only.
use crate::Session;
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use flatspell::Status;

/// A GPU texture keeps captures valid when the desktop window is covered.
/// Both live game cameras still run their normal render passes.
pub fn target(
    mut images: ResMut<Assets<Image>>,
    mut targets: Query<&mut bevy::camera::RenderTarget, With<Camera>>,
) {
    let surface = images.add(Image::new_target_texture(
        1200,
        675,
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
    finished: usize,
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
        55 => snap("bedroom"),
        65 => {
            session.inspecting = true;
            session.boxes = true;
        }
        80 => snap("stats"),
        85 => {
            session.inspecting = false;
            session.boxes = false;
        }
        95 => session.pause(),
        105 => snap("paused"),
        115 => session.demo(),
        _ => {}
    }
    let g = &session.game;
    if session.replay && g.room.buddy.is_some() {
        if !progress.sleeping && !g.buddy {
            progress.sleeping = true;
            snap("sofa");
        } else if !progress.awake && g.buddy && g.tick >= 38 {
            progress.awake = true;
            snap("buddy");
        }
    }
    if session.replay && progress.next_room == g.room_index && g.tick > 62 {
        let name = if g.room_index == 0 {
            "jump".into()
        } else {
            g.room.name.to_lowercase()
        };
        snap(&name);
        progress.next_room += 1;
    }
    if g.status == Status::Won {
        progress.finished += 1;
        if progress.finished == 10 {
            snap("won");
        }
        if progress.finished == 35 {
            exit.write(AppExit::Success);
        }
    }
}
