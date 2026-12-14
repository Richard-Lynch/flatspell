//! Read-only performance and simulation counters on all targets. The optional
//! desktop inspector also edits live tuning. Networking is separately opt-in.
use crate::{NAMES, Session, draw::Frame};
use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin as Timing},
    prelude::*,
};
use flatspell::{ENEMY_HALF_WIDTH, PICKUP_RADIUS, PLAYER_HEIGHT, PLAYER_WIDTH};

#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct Stats {
    fps: f64,
    frame_ms: f64,
    tick: u64,
    room: String,
    lead: String,
    position: Vec2,
    velocity: Vec2,
    grounded: bool,
    wall: i8,
    hp: u8,
    immunity_ticks: u16,
    cooldown_ticks: u16,
    stars: usize,
    buddy: bool,
    hits: u32,
    enemies: usize,
}

pub fn install(app: &mut App) {
    app.init_resource::<Stats>()
        .register_type::<Stats>()
        .add_systems(Update, record.before(crate::draw::paint));
    #[cfg(feature = "inspector")]
    {
        use bevy_inspector_egui::{
            DefaultInspectorConfigPlugin,
            bevy_egui::{EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass},
        };
        app.add_plugins((EguiPlugin::default(), DefaultInspectorConfigPlugin))
            .insert_resource(EguiGlobalSettings {
                auto_create_primary_context: false,
                ..default()
            })
            .register_type::<flatspell::Tuning>()
            .add_systems(EguiPrimaryContextPass, desktop::panel);
    }
    #[cfg(all(feature = "remote", not(target_arch = "wasm32")))]
    {
        use bevy::remote::{RemotePlugin, http::RemoteHttpPlugin};
        app.add_plugins((
            RemotePlugin::default(),
            RemoteHttpPlugin::default().with_address([127, 0, 0, 1]),
        ));
    }
}

fn record(s: Res<Session>, timing: Res<DiagnosticsStore>, mut stats: ResMut<Stats>) {
    let g = &s.game;
    let p = g.player;
    let metric = |path| timing.get(&path).and_then(|d| d.smoothed()).unwrap_or(0.);
    stats.fps = metric(Timing::FPS);
    stats.frame_ms = metric(Timing::FRAME_TIME);
    stats.tick = g.tick;
    stats.room.clone_from(&g.room.name);
    stats.lead.clear();
    stats.lead.push_str(NAMES[g.active]);
    stats.position = vec2(p.x, p.y);
    stats.velocity = vec2(p.vx, p.vy);
    stats.grounded = p.grounded;
    stats.wall = p.wall;
    stats.hp = p.hp;
    stats.immunity_ticks = p.hurt;
    stats.cooldown_ticks = p.cooldown;
    stats.stars = g.stars;
    stats.buddy = g.buddy;
    stats.hits = g.hits;
    stats.enemies = g.enemies.len();
}

pub fn outlines(frame: &mut Frame, s: &Session) {
    let icy = Color::srgb(0.3, 1., 0.9);
    let hot = Color::srgb(1., 0.26, 0.38);
    let gold = Color::srgb(1., 0.82, 0.3);
    let mut bounds = |x: f32, y: f32, w: f32, h: f32, tint: Color| {
        let xy = vec2(x - s.scroll, y);
        for offset in [0., h] {
            frame.rect(xy + vec2(0., offset), vec2(w, 0.75), tint);
        }
        for offset in [0., w] {
            frame.rect(xy + vec2(offset, 0.), vec2(0.75, h), tint);
        }
    };
    let g = &s.game;
    let p = g.player;
    bounds(
        p.x - PLAYER_WIDTH / 2.,
        p.y,
        PLAYER_WIDTH,
        PLAYER_HEIGHT,
        icy,
    );
    if p.attack > 0 {
        let reach = g.tuning.reach;
        bounds(
            p.x + (reach * p.facing).min(0.),
            p.y + PLAYER_HEIGHT * 0.5 - 14.,
            reach,
            28.,
            icy,
        );
    }
    for b in &g.room.platforms {
        if b.solid {
            bounds(b.x, b.y, b.w, b.h, icy)
        } else {
            bounds(b.x, b.top(), b.w, 0., icy)
        }
    }
    for h in &g.room.hazards {
        bounds(h.x, h.y, h.w, h.h, hot);
    }
    for e in &g.enemies {
        bounds(
            e.x - ENEMY_HALF_WIDTH,
            e.y,
            2. * ENEMY_HALF_WIDTH,
            e.height(),
            hot,
        );
    }
    for item in &g.pickups {
        bounds(
            item.x - PICKUP_RADIUS,
            item.y - PICKUP_RADIUS,
            2. * PICKUP_RADIUS,
            2. * PICKUP_RADIUS,
            gold,
        );
    }
}

#[cfg(feature = "inspector")]
mod desktop {
    use super::*;
    use bevy_inspector_egui::{bevy_egui::EguiContexts, egui, reflect_inspector};

    pub fn panel(
        mut contexts: EguiContexts,
        registry: Res<AppTypeRegistry>,
        mut s: ResMut<Session>,
        stats: Res<Stats>,
    ) -> Result {
        if !s.inspecting {
            return Ok(());
        }
        let types = registry.read();
        let ctx = contexts.ctx_mut()?;
        let x = (ctx.content_rect().width() - 290.).max(0.);
        egui::Window::new("Flatspell  /  F3")
            .default_width(265.)
            .default_pos([x, 88.])
            .vscroll(true)
            .show(ctx, |ui| {
                ui.strong(format!(
                    "{:.0} fps     {:.1} ms     tick {}",
                    stats.fps, stats.frame_ms, stats.tick
                ));
                ui.horizontal(|ui| {
                    if ui
                        .button(if s.paused { "Resume" } else { "Pause" })
                        .clicked()
                    {
                        s.pause();
                    }
                    if ui
                        .add_enabled(s.paused, egui::Button::new("Step"))
                        .clicked()
                    {
                        s.single_step = true;
                    }
                    if ui.button("Retry").clicked() {
                        s.retry();
                    }
                });
                ui.checkbox(&mut s.boxes, "Show collisions (F4)");
                ui.separator();
                ui.heading("Physics");
                ui.add_enabled_ui(!s.replay, |ui| {
                    let t = &mut s.game.tuning;
                    reflect_inspector::ui_for_value(t, ui, &types);
                    t.gravity = t.gravity.clamp(120., 2200.);
                    t.run_speed = t.run_speed.clamp(35., 450.);
                    t.jump_speed = t.jump_speed.clamp(80., 650.);
                    t.max_hp = t.max_hp.clamp(1, 9);
                    t.reach = t.reach.clamp(12., 135.);
                    if ui.button("Restore defaults").clicked() {
                        *t = default();
                    }
                });
                ui.label("Retry to refill hearts after a change.");
                ui.separator();
                ui.heading("Live stats");
                ui.monospace(format!("{}   {}   HP {}\nPosition   {:>7.1} {:>7.1}\nVelocity   {:>7.1} {:>7.1}\nGrounded   {}   Wall {}\nShield     {}   Cooldown {}\nStars {}   Hits {}   Enemies {}\nBuddy      {}",
                    stats.room, stats.lead,stats.hp,
                    stats.position.x,stats.position.y,stats.velocity.x,stats.velocity.y,
                    stats.grounded,stats.wall,stats.immunity_ticks,stats.cooldown_ticks,
                    stats.stars,stats.hits,stats.enemies,stats.buddy));
            });
        Ok(())
    }
}

#[cfg(not(feature = "inspector"))]
pub fn compact(f: &mut Frame, a: &crate::stage::Art, stats: &Stats) {
    f.tile(a, crate::atlas::prop::PANEL, 80., 178., 147., 96.);
    let lines = [
        format!(
            "{:.0} fps     {:.1} ms     tick {}",
            stats.fps, stats.frame_ms, stats.tick
        ),
        format!("X {:.1}   Y {:.1}", stats.position.x, stats.position.y),
        format!("Speed {:.1}   {:.1}", stats.velocity.x, stats.velocity.y),
        format!("Ground {}    Wall {}", stats.grounded, stats.wall),
        format!(
            "Hits {}    Enemies {}   Buddy {}",
            stats.hits,
            stats.enemies,
            if stats.buddy { "yes" } else { "no" }
        ),
        format!(
            "Cooldown {}    Shield {}",
            stats.cooldown_ticks, stats.immunity_ticks
        ),
        "F4  Collisions     P  Pause".into(),
    ];
    for (i, line) in lines.iter().enumerate() {
        f.text(line, 80., 214. - 12. * i as f32, 8.3, Color::WHITE);
    }
}
