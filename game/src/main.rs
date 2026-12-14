//! Desktop and WebGL entry point. The library owns the game rules.
mod animation;
mod atlas;
mod audio;
mod controls;
mod debug;
mod dialogue;
mod draw;
mod effects;
mod hud;
mod menu;
mod menu_view;
#[cfg(not(target_arch = "wasm32"))]
mod native_save;
mod opening;
mod releases;
#[path = "../tests/route/mod.rs"]
mod route;
mod slot;
#[cfg(not(target_arch = "wasm32"))]
mod smoke;
mod stage;
#[cfg(target_arch = "wasm32")]
mod web_save;

use bevy::{
    diagnostic::FrameTimeDiagnosticsPlugin,
    input::InputSystems,
    prelude::*,
    window::{WindowPlugin, WindowResolution},
};
use controls::Session;
use flatspell::TICKS_PER_SECOND;

const WIDTH: f32 = 480.;
const HEIGHT: f32 = 270.;
use atlas::NAMES;

fn main() {
    let mut app = App::new();
    #[cfg(not(target_arch = "wasm32"))]
    let testing = std::env::args().any(|a| a == "--smoke");
    #[cfg(target_arch = "wasm32")]
    let testing = false;
    let window = WindowPlugin {
        primary_window: Some(Window {
            title: "Flatspell".into(),
            resolution: WindowResolution::new(1200, 675).with_scale_factor_override(1.),
            canvas: Some("#game".into()),
            fit_canvas_to_parent: true,
            prevent_default_event_handling: true,
            ..default()
        }),
        ..default()
    };
    if testing {
        app.add_plugins(
            DefaultPlugins
                // A software Vulkan adapter may still be compiling at the first capture.
                // Make offscreen tests wait for actual pipelines on every platform.
                .set(bevy::render::RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: bevy::window::ExitCondition::DontExit,
                    ..default()
                })
                .disable::<bevy::winit::WinitPlugin>(),
        );
    } else {
        app.add_plugins(DefaultPlugins.set(window))
            .add_systems(Update, stage::fit);
    }
    app.add_plugins(FrameTimeDiagnosticsPlugin::default())
        .insert_resource(ClearColor(Color::srgb_u8(20, 13, 38)))
        .insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
        .insert_resource(Session::title(testing))
        .add_systems(Startup, stage::setup)
        .add_systems(PreUpdate, controls::sample.after(InputSystems))
        .add_systems(FixedUpdate, controls::advance)
        .add_systems(Update, (stage::follow, draw::paint));

    if !testing {
        audio::install(&mut app);
    }
    debug::install(&mut app);
    #[cfg(not(target_arch = "wasm32"))]
    if testing {
        app.add_plugins(bevy::app::ScheduleRunnerPlugin::run_loop(
            std::time::Duration::from_millis(4),
        ))
        .insert_resource(bevy::time::TimeUpdateStrategy::FixedTimesteps(4))
        .add_systems(Startup, smoke::target.after(stage::setup));
        if std::env::args().any(|arg| arg == "--talk") {
            smoke::talk::install(&mut app);
        } else if std::env::args().any(|arg| arg == "--opening") {
            smoke::opening::install(&mut app);
        } else {
            app.add_systems(
                PreUpdate,
                smoke::swap_key.after(InputSystems).before(controls::sample),
            )
            .add_systems(Last, smoke::capture);
        }
    }
    app.run();
}
