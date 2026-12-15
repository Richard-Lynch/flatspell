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
mod visitor_view;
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
    #[cfg(not(target_arch = "wasm32"))]
    let launched = std::time::Instant::now();
    let mut app = App::new();
    #[cfg(not(target_arch = "wasm32"))]
    let testing = std::env::args().any(|a| a == "--smoke");
    #[cfg(target_arch = "wasm32")]
    let testing = false;
    let window = WindowPlugin {
        primary_window: Some(Window {
            title: "Flatspell".into(),
            // Let the backend apply its monitor scale. On a 2× display the
            // initial desktop surface is 1920 × 1080 physical pixels.
            #[cfg(not(target_arch = "wasm32"))]
            resolution: WindowResolution::new(960, 540),
            #[cfg(target_arch = "wasm32")]
            resolution: WindowResolution::new(1200, 675),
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
        #[cfg(not(target_arch = "wasm32"))]
        app.add_systems(Update, fullscreen.before(stage::fit));
    }
    app.add_plugins(FrameTimeDiagnosticsPlugin::default())
        .insert_resource(ClearColor(Color::srgb_u8(20, 13, 38)))
        .insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
        .insert_resource(Session::title(testing))
        .add_systems(Startup, stage::setup)
        .add_systems(PreUpdate, controls::sample.after(InputSystems))
        .add_systems(FixedUpdate, controls::advance)
        .add_systems(
            Update,
            (
                stage::follow,
                stage::stream.before(draw::paint),
                draw::paint,
            ),
        );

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
        } else if std::env::args().any(|arg| arg == "--visitors") {
            smoke::visitors::install(&mut app);
        } else if std::env::args().any(|arg| arg == "--melee") {
            smoke::melee::install(&mut app);
        } else if let Some(scene) = ["sneak", "climb-small", "climb-large"]
            .into_iter()
            .find(|name| std::env::args().any(|arg| arg.strip_prefix("--") == Some(*name)))
        {
            smoke::keys::install(&mut app, scene);
        } else if std::env::args().any(|arg| arg == "--opening") {
            smoke::opening::install(&mut app);
        } else {
            app.add_systems(
                PreUpdate,
                smoke::swap_key.after(InputSystems).before(controls::sample),
            )
            .add_systems(Last, smoke::capture);
            smoke::fidelity::install(&mut app, launched);
        }
    }
    app.run();
}

#[cfg(not(target_arch = "wasm32"))]
fn fullscreen(keys: Res<ButtonInput<KeyCode>>, mut window: Single<&mut Window>) {
    use bevy::window::{MonitorSelection, WindowMode};
    if keys.just_pressed(KeyCode::F11) {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn fullscreen_toggles_on_distinct_presses() {
    use bevy::window::{MonitorSelection, WindowMode};
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, fullscreen);
    let id = app.world_mut().spawn(Window::default()).id();
    let full = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
    for (pressed, expected) in [
        (true, full),
        (true, full),
        (false, full),
        (true, WindowMode::Windowed),
    ] {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.clear();
        if pressed {
            keys.press(KeyCode::F11);
        } else {
            keys.release(KeyCode::F11);
        }
        app.update();
        assert_eq!(app.world().get::<Window>(id).unwrap().mode, expected);
    }
}
