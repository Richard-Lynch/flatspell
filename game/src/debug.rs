//! Read-only performance and simulation counters on all targets. The optional
//! desktop inspector also edits live tuning. Networking is separately opt-in.
use crate::{NAMES, Session, WIDTH, draw::Frame};
use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin as Timing},
    prelude::*,
};
use flatspell::{ENEMY_HALF_WIDTH, LOCKOUT_TICKS, PICKUP_RADIUS, PLAYER_WIDTH};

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
    reserve_ticks: u16,
    swing_ticks: u8,
    stars: usize,
    buddy: bool,
    hits: u32,
    enemies: usize,
    encounter: String,
    crouching: bool,
    sneaking: bool,
    slide_ticks: u8,
    slamming: bool,
    cast_ticks: u16,
    projectiles: usize,
    nugs: u32,
    drops: usize,
    chests: usize,
    power_ticks: u16,
    magnet_ticks: u16,
    unlocked: bool,
}

impl Stats {
    fn movement(&self) -> &'static str {
        if self.slamming {
            "Slam"
        } else if self.slide_ticks > 0 {
            "Slide"
        } else if self.sneaking {
            "Sneak"
        } else if self.crouching {
            "Duck"
        } else if self.grounded {
            "Ground"
        } else if self.wall != 0 {
            "Wall"
        } else {
            "Air"
        }
    }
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
    stats.reserve_ticks = p.reserve_cooldown;
    stats.swing_ticks = p.swing.map_or(0, |s| flatspell::SWING_TICKS - s.age);
    stats.stars = g.stars;
    stats.buddy = g.buddy;
    stats.hits = g.hits;
    stats.enemies = g.enemies.len();
    stats.encounter.clear();
    if let Some(e) = g
        .enemies
        .iter()
        .filter(|e| e.has_brain() && (e.x - p.x).abs() < WIDTH)
        .min_by(|a, b| (a.x - p.x).abs().total_cmp(&(b.x - p.x).abs()))
    {
        use std::fmt::Write;
        let _ = write!(stats.encounter, "{:?}  {:?}", e.kind, e.mode());
        if let Some(goal) = e.target() {
            let _ = write!(stats.encounter, "  {:.0}, {:.0}", goal.x, goal.y);
        }
    }
    stats.crouching = p.crouching;
    stats.sneaking = s.animation[0].sneaking();
    stats.slide_ticks = p.slide_ticks;
    stats.slamming = p.slamming;
    stats.cast_ticks = p.attack;
    stats.projectiles = g.projectiles.len();
    stats.nugs = g.nugs;
    stats.drops = g.drops.len();
    stats.chests = g.opened.len();
    stats.power_ticks = g.power_ticks;
    stats.magnet_ticks = g.magnet_ticks;
    stats.unlocked = g.unlocked();
}

pub fn outlines(frame: &mut Frame, s: &Session) {
    let icy = Color::srgb(0.3, 1., 0.9);
    let hot = Color::srgb(1., 0.26, 0.38);
    let gold = Color::srgb(1., 0.82, 0.3);
    let mut bounds = |x: f32, y: f32, w: f32, h: f32, tint: Color| {
        let xy = vec2(x - s.scroll, y - s.lift);
        if xy.x + w < -40. || xy.x > WIDTH + 40. {
            return;
        }
        if h == 0. {
            // A one-way surface has just one collision edge.
            frame.rect(xy, vec2(w, 0.75), tint);
            return;
        }
        for offset in [0., h] {
            frame.rect(xy + vec2(0., offset), vec2(w, 0.75), tint);
        }
        for offset in [0., w] {
            frame.rect(xy + vec2(offset, 0.), vec2(0.75, h), tint);
        }
    };
    let g = &s.game;
    let p = g.player;
    bounds(p.x - PLAYER_WIDTH / 2., p.y, PLAYER_WIDTH, p.height(), icy);
    if let Some((x, y, hw, hh)) = p.strike_bounds() {
        bounds(x - hw, y - hh, hw * 2., hh * 2., gold);
    }
    for shot in &g.projectiles {
        let r = flatspell::SHOT_RADIUS;
        bounds(shot.x - r, shot.y - r, 2. * r, 2. * r, icy);
    }
    for b in g.room.platforms_at(g.tick) {
        if b.solid {
            bounds(b.x, b.y, b.w, b.h, icy)
        } else {
            bounds(b.x, b.top(), b.w, 0., icy)
        }
    }
    for h in &g.room.hazards {
        if let Some(b) = h.frame(g.tick).contact() {
            bounds(b.x, b.y, b.w, b.h, hot);
        }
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
    let r = PICKUP_RADIUS;
    for item in &g.pickups {
        bounds(item.x - r, item.y - r, 2. * r, 2. * r, gold);
    }
    for drop in &g.drops {
        let tint = if drop.age < LOCKOUT_TICKS {
            gold.with_alpha(0.35)
        } else {
            gold
        };
        bounds(drop.x - r, drop.y - r, 2. * r, 2. * r, tint);
    }
    // Show authored stops, the actual next curved leg, and the final goal
    // separately. A turn around a block can differ from a straight chord.
    for e in g
        .enemies
        .iter()
        .filter(|e| e.has_brain() && (-24.0..WIDTH + 24.).contains(&(e.x - s.scroll)))
    {
        for point in e.route(&g.room) {
            let at = vec2(point.x - s.scroll, point.y - s.lift);
            frame.rect(at - Vec2::splat(2.5), Vec2::splat(5.), Color::BLACK);
            frame.rect(at - Vec2::splat(1.7), Vec2::splat(3.4), icy);
        }
        for j in 1..=16 {
            if let Some(point) = e.intent(j as f32 / 16.) {
                frame.rect(
                    vec2(point.x - s.scroll - 0.7, point.y - s.lift - 0.7),
                    Vec2::splat(1.4),
                    gold,
                );
            }
        }
        if let Some(goal) = e.target() {
            let mark = vec2(goal.x - s.scroll, goal.y - s.lift);
            for size in [vec2(11., 1.6), vec2(1.6, 11.)] {
                frame.rect(mark - size * 0.5, size, hot);
            }
        }
        let x = (e.x - s.scroll).clamp(22., WIDTH - 22.);
        let y = (e.y - s.lift + e.height() + 20.).min(240.);
        frame.rect(
            vec2(x - 21., y - 5.),
            vec2(42., 10.),
            Color::BLACK.with_alpha(0.85),
        );
        frame.text(format!("{:?}", e.mode()), x, y, 8., Color::WHITE);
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
                        .button(if s.paused() { "Resume" } else { "Pause" })
                        .clicked()
                    {
                        s.pause();
                    }
                    if ui
                        .add_enabled(s.paused(), egui::Button::new("Step"))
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
                    t.blast_radius = t.blast_radius.clamp(12., 135.);
                    if ui.button("Restore defaults").clicked() {
                        *t = default();
                    }
                });
                ui.label("Retry to refill hearts after a change.");
                ui.separator();
                ui.heading("Live stats");
                ui.monospace(format!(
                    "{}   {}   HP {}\n\
                     Position  {:>7.1} {:>7.1}\n\
                     Velocity  {:>7.1} {:>7.1}\n\
                     {}   Wall {}   Slide {}\n\
                     Stars {}   Door {}   Buddy {}\n\
                     Hits {}   Enemies {}   Shots {}\n\
                     Nugs {}   Drops {}   Chests {}",
                    stats.room,
                    stats.lead,
                    stats.hp,
                    stats.position.x,
                    stats.position.y,
                    stats.velocity.x,
                    stats.velocity.y,
                    stats.movement(),
                    stats.wall,
                    stats.slide_ticks,
                    stats.stars,
                    if stats.unlocked { "open" } else { "shut" },
                    stats.buddy,
                    stats.hits,
                    stats.enemies,
                    stats.projectiles,
                    stats.nugs,
                    stats.drops,
                    stats.chests,
                ));
                if !stats.encounter.is_empty(){ui.monospace(&stats.encounter);}
                ui.label("Remaining ticks");
                ui.monospace(format!(
                    "Cast {}   Swing {}   Shield {}\nRecharge {}   Partner {}\nPower {}   Magnet {}",
                    stats.cast_ticks,
                    stats.swing_ticks,
                    stats.immunity_ticks,
                    stats.cooldown_ticks,
                    stats.reserve_ticks,
                    stats.power_ticks,
                    stats.magnet_ticks,
                ));
            });
        Ok(())
    }
}

#[cfg(not(feature = "inspector"))]
pub fn compact(f: &mut Frame, a: &crate::stage::Art, stats: &Stats) {
    f.tile(a, crate::atlas::prop::PANEL, 89., 146., 161., 128.);
    let lines = [
        format!(
            "{:.0} fps     {:.1} ms     tick {}",
            stats.fps, stats.frame_ms, stats.tick
        ),
        format!("X {:.1}   Y {:.1}", stats.position.x, stats.position.y),
        format!("Speed {:.1}   {:.1}", stats.velocity.x, stats.velocity.y),
        format!(
            "{}    Wall {}    Slide {}",
            stats.movement(),
            stats.wall,
            stats.slide_ticks
        ),
        format!(
            "Hits {}    Enemies {}   Buddy {}",
            stats.hits,
            stats.enemies,
            if stats.buddy { "yes" } else { "no" }
        ),
        format!(
            "Spells {} / {}    Shield {}",
            stats.cooldown_ticks, stats.reserve_ticks, stats.immunity_ticks
        ),
        format!(
            "Cast {}   Swing {}   Shots {}",
            stats.cast_ticks, stats.swing_ticks, stats.projectiles
        ),
        format!(
            "Nugs {}    Drops {}    Chests {}",
            stats.nugs, stats.drops, stats.chests
        ),
        format!(
            "Power {}    Magnet {}",
            stats.power_ticks, stats.magnet_ticks
        ),
        if stats.encounter.is_empty() {
            "F4  Collisions     P  Pause".into()
        } else {
            stats.encounter.clone()
        },
    ];
    for (i, line) in lines.iter().enumerate() {
        f.text(line, 89., 198. - 11.5 * i as f32, 8.3, Color::WHITE);
    }
}
