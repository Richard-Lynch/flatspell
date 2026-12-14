//! Optional wall-clock measurements for the unmodified input-only replay.
use crate::Session;
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::renderer::{RenderAdapter, RenderDevice},
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    text::FontAtlasSet,
};
use flatspell::Status;
use std::{collections::HashSet, time::Instant};

#[derive(Resource)]
pub struct Probe {
    pub(super) size: (u32, u32),
    launch: Instant,
    previous: Instant,
    first_ms: Option<f64>,
    frame: usize,
    intervals_ms: Vec<f64>,
    peak_images: u64,
    peak_glyphs: u64,
}

pub fn install(app: &mut App, launch: Instant) {
    let Some(size) = std::env::args().find_map(|a| match a.as_str() {
        "--fidelity=1920x1080" => Some((1920, 1080)),
        "--fidelity=960x540" => Some((960, 540)),
        _ => None,
    }) else {
        return;
    };
    app.insert_resource(Probe {
        size,
        launch,
        previous: launch,
        first_ms: None,
        frame: 0,
        intervals_ms: Vec::new(),
        peak_images: 0,
        peak_glyphs: 0,
    })
    .add_systems(Last, measure.after(super::capture));
}

fn measure(
    mut commands: Commands,
    target: Single<&bevy::camera::RenderTarget, With<Camera2d>>,
    session: Res<Session>,
    mut p: ResMut<Probe>,
    images: Res<Assets<Image>>,
    glyphs: Res<FontAtlasSet>,
    (adapter, device): (Res<RenderAdapter>, Res<RenderDevice>),
) {
    let now = Instant::now();
    let interval = (now - p.previous).as_secs_f64() * 1000.;
    p.previous = now;
    p.frame += 1;
    // Poll only on startup, before the first regular screenshot at frame 40.
    // Readback includes the GPU round trip. No window or compositor is involved.
    if p.first_ms.is_none() && p.frame < 40 && p.frame % 4 == 1 {
        commands
            .spawn(Screenshot::image(target.as_image().unwrap().clone()))
            .observe(first_frame);
    }
    // Count handles once at each sample, even after the CPU pixels are
    // released. This is a texture estimate, excluding driver overhead.
    let finished = session.game.status == Status::Won && !p.intervals_ms.is_empty();
    if p.frame == 1 || p.frame.is_multiple_of(60) || finished {
        let total = images
            .iter()
            .filter(|(_, image)| image.asset_usage.contains(RenderAssetUsages::RENDER_WORLD))
            .map(|(_, image)| bytes(image))
            .sum();
        let text = glyphs
            .values()
            .flatten()
            .filter_map(|atlas| images.get(&atlas.texture))
            .map(bytes)
            .sum();
        p.peak_images = p.peak_images.max(total);
        p.peak_glyphs = p.peak_glyphs.max(text);
    }
    if session.replay && session.game.tick > 0 {
        p.intervals_ms.push(interval);
    } else if finished {
        let report = serde_json::json!({
            "size": p.size,
            "adapter_max_texture_2d": adapter.limits().max_texture_dimension_2d,
            "device_max_texture_2d": device.limits().max_texture_dimension_2d,
            "peak_image_bytes": p.peak_images,
            "peak_glyph_bytes": p.peak_glyphs,
            "memory_method": "Image descriptors every 60 renders plus first and last. Includes glyphs and target, excludes driver and render-pass allocations.",
            "version": env!("CARGO_PKG_VERSION"),
            "first_readback_ms": p.first_ms.expect("no nonblank title readback"),
            "frame_ms": std::mem::take(&mut p.intervals_ms),
        });
        std::fs::write("logs/timing.json", report.to_string()).expect("write native timings");
    }
}

fn bytes(image: &Image) -> u64 {
    let d = &image.texture_descriptor;
    let levels: u64 = (0..d.mip_level_count)
        .map(|level| {
            d.format
                .theoretical_memory_footprint(d.size.mip_level_size(level, d.dimension))
        })
        .sum();
    levels * u64::from(d.sample_count)
}

fn first_frame(shot: On<ScreenshotCaptured>, mut p: ResMut<Probe>) {
    if p.first_ms.is_some() {
        return;
    }
    let ms = p.launch.elapsed().as_secs_f64() * 1000.;
    let mut colours = HashSet::new();
    for pixel in shot
        .image
        .data
        .as_deref()
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .step_by(97)
    {
        colours.insert(pixel);
        if colours.len() > 100 {
            p.first_ms = Some(ms);
            break;
        }
    }
}
