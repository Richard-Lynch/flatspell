//! All cosmetics use the game clock. Nothing in this module can modify the
//! simulation, including the little creatures that react to a passing player.
use crate::{
    Session, WIDTH,
    atlas::{RIDES, fixtures, loot, magic, melee, prop},
    draw::Frame,
    stage::Art,
};
use bevy::prelude::*;
use flatspell::{
    DROP_TICKS, Effect, Hazard, HazardFrame, HazardKind, LOCKOUT_TICKS, PickupKind, PlatformKind,
    Spell,
};

const GOLD: Color = Color::srgb(1., 0.8, 0.33);
const MINT: Color = Color::srgb(0.38, 1., 0.84);
const FIRE: Color = Color::srgb(1., 0.32, 0.1);

pub fn visible(x: f32, margin: f32) -> bool {
    (-margin..=WIDTH + margin).contains(&x)
}

impl Frame {
    fn glow(&mut self, art: &Art, pos: Vec2, size: Vec2, tint: Color) {
        self.tile(art, prop::GLOW, pos.x, pos.y, size.x, size.y)
            .color = tint;
    }

    fn tap(&mut self, art: &Art, h: &Hazard, x: f32, tick: u64) {
        let top = h.y + h.h;
        let aqua = Color::srgb(0.26, 0.93, 1.);
        // A brass tap and a small drain mark the crossing even while it is safe.
        self.tile(art, prop::SHADOW, x, h.y, h.w * 1.6, 6.);
        let nozzle = top + 21.;
        let frame = h.frame(tick);
        let (lamp, strength) = match frame {
            HazardFrame::Drip(p) => (GOLD, 0.5 + 0.5 * (p * 2. * std::f32::consts::TAU).cos()),
            HazardFrame::Active(_) => (aqua, 1.),
            HazardFrame::Dry => (MINT, 0.28),
        };
        self.glow(
            art,
            vec2(x, nozzle),
            vec2(64., 54.),
            lamp.with_alpha(0.45 * strength),
        );
        self.tile(art, fixtures::FAUCET.frame(tick), x, nozzle, 46., 46.);
        self.tile(art, prop::DISC, x + 4., nozzle + 13.5, 5.2, 5.2)
            .color = lamp.with_alpha(0.86 + strength * 0.14);
        if !matches!(frame, HazardFrame::Active(_)) {
            // Repeat the indicator by the drain when the HUD hides the valve.
            for side in [-1., 1.] {
                self.tile(art, prop::DISC, x + side * h.w * 0.51, h.y + 1., 3.2, 2.4)
                    .color = lamp.with_alpha(0.7 + strength * 0.3);
            }
        }
        match frame {
            HazardFrame::Drip(p) => {
                // Two harmless beads fall before the valve opens. The pool
                // below and the flashing spout make the warning legible from afar.
                let t = (p * 2.).fract();
                let y = top - (h.h - 7.) * t * t;
                self.glow(
                    art,
                    vec2(x, h.y + 2.),
                    vec2(h.w * 1.8, 12.),
                    GOLD.with_alpha(0.34 + 0.35 * strength),
                );
                self.tile(art, fixtures::DROPLET.frame(tick), x, y - 4., 9., 12.);
                self.tile(art, prop::DISC, x, h.y + 1., h.w * (0.6 + t), 2.)
                    .color = aqua.with_alpha(0.85 - 0.6 * t);
            }
            HazardFrame::Active(b) => {
                let y = b.y + b.h * 0.5;
                self.glow(
                    art,
                    vec2(x, y),
                    vec2(b.w * 2., b.h + 8.),
                    aqua.with_alpha(0.45),
                );
                self.tile(
                    art,
                    fixtures::CASCADE.frame(tick),
                    x,
                    y,
                    b.w * 1.27,
                    // The painted column occupies rows 3 through 61 in a 64-unit tile.
                    b.h * 64. / 58.,
                );
                if b.y <= h.y {
                    self.tile(
                        art,
                        fixtures::SPLASH.frame(tick),
                        x,
                        h.y + 6.,
                        b.w * 1.8,
                        19.,
                    );
                }
            }
            HazardFrame::Dry => {}
        }
    }

    fn rail(&mut self, art: &Art, h: &Hazard, x: f32, tick: u64, travel: f32) {
        let y = h.y + h.h * 0.5;
        self.tile(
            art,
            fixtures::CONDUIT.frame(tick),
            x + travel * 0.5,
            y,
            h.w + travel,
            h.h,
        );
        if let Some(b) = h.frame(tick).contact() {
            let cx = x + b.x - h.x;
            let violet = Color::srgb(0.93, 0.36, 1.);
            self.glow(
                art,
                vec2(cx, y),
                vec2(b.w * 1.8, b.h + 19.),
                violet.with_alpha(0.72),
            );
            self.tile(
                art,
                fixtures::RAIL_SPARK.frame(tick),
                cx,
                y,
                b.w * 1.12,
                b.h * 1.12,
            );
        }
    }

    pub fn background(&mut self, art: &Art, s: &Session) {
        let tick = s.game.tick;
        let t = tick as f32 / 60.;
        for i in 0..12 {
            let k = i as f32;
            let x = (k * 83.7 - s.scroll * 0.8 + (t + k).sin() * 4.).rem_euclid(500.) - 10.;
            let y = 62. + (k * 49.3 + t * 3.).rem_euclid(159.);
            let pulse = ((k * 19. + t * 2.2).cos() + 1.) * 0.5;
            let size = 1. + 3. * pulse;
            self.tile(
                art,
                if i % 3 == 0 { prop::DISC } else { prop::SPARK },
                x,
                y,
                size,
                size,
            )
            .color = Color::srgba(1., 0.91, 0.62, pulse * 0.41);
        }
    }

    /// Keep the lit rim on the exact surface carrying the player. Dream
    /// platforms shed sparks, while hanging baskets swing on fixed ropes.
    fn moving_platforms(&mut self, art: &Art, s: &Session) {
        let tick = s.game.tick;
        for platform in &s.game.room.platforms {
            let PlatformKind::Planter { .. } = platform.kind else {
                continue;
            };
            let b = platform.at(tick);
            let x = b.x + b.w * 0.5 - s.scroll;
            if !visible(x, b.w) {
                continue;
            }
            if let Some(ride) = RIDES[s.game.room_index] {
                let middle = b.y + b.h * 0.5;
                self.glow(
                    art,
                    vec2(x, middle),
                    vec2(b.w * 1.35, b.h * 2.2),
                    MINT.with_alpha(0.42),
                );
                self.tile(art, ride, x, middle, b.w, b.h);
                for (index, side) in [-1., 1.].into_iter().enumerate() {
                    let phase = ((tick + platform.x as u64 + index as u64 * 29) % 64) as f32 / 64.;
                    let scale = (phase * std::f32::consts::PI).sin() * 5.;
                    let pos = vec2(
                        x + b.w * side * (0.31 + phase * 0.12),
                        b.y + 2. - phase * 13.,
                    );
                    self.turned(
                        art,
                        prop::SPARK,
                        pos,
                        vec2(scale, scale * 1.4),
                        side * phase,
                    )
                    .color = MINT;
                }
                continue;
            }
            let centre = platform.x + platform.w * 0.5 - s.scroll;
            let top = b.top();
            let lag = platform.at(tick.saturating_sub(7)).x - b.x;
            for side in [-1., 1.] {
                let hook = vec2(centre + side * b.w * 0.28, top + 102.);
                let rim = vec2(x + side * b.w * 0.405, top - 3.);
                let cord = hook - rim;
                let a = (-cord.x).atan2(cord.y);
                self.scrap(
                    (hook + rim) * 0.5,
                    vec2(1.5, cord.length()),
                    a,
                    Color::srgba(0.13, 0.08, 0.19, 0.80),
                );
                self.scrap(
                    (hook + rim) * 0.5,
                    vec2(0.65, cord.length()),
                    a,
                    Color::srgba(1., 0.78, 0.49, 0.82),
                );
                self.tile(art, prop::GEM, hook.x, hook.y, 5.5, 6.5);
                let tip = vec2(x + side * b.w * 0.36, b.y - 5.);
                self.turned(
                    art,
                    prop::VINE,
                    tip,
                    vec2(12., 24.),
                    lag * 0.05 + side * 0.19,
                );
            }
            self.tile(art, prop::PLANTER, x, b.y + 0.5 * b.h, b.w, b.h);
        }
    }

    pub fn fixtures(&mut self, art: &Art, s: &Session) {
        let g = &s.game;
        let room = &g.room;
        let tick = g.tick;
        self.moving_platforms(art, s);
        let door = room.exit - s.scroll;
        if visible(door, 58.) {
            let y = room.floor + 34.;
            let image = if let Some(seen) = s.door_seen {
                let age = tick.saturating_sub(seen);
                self.glow(art, vec2(door, y), vec2(103., 116.), MINT.with_alpha(0.58));
                if age < fixtures::UNLOCK.duration {
                    fixtures::UNLOCK.once(age)
                } else {
                    self.tile(
                        art,
                        prop::ARROW,
                        door + (tick as f32 * 0.08).sin() * 2.,
                        y + 49.,
                        17.,
                        17.,
                    );
                    fixtures::PORTAL.frame(age - fixtures::UNLOCK.duration)
                }
            } else {
                self.tile(art, prop::BADGE, door, y + 49., 45., 16.);
                for i in 0..flatspell::STARS_PER_ROOM {
                    let star = if i < g.stars {
                        prop::STAR
                    } else {
                        prop::EMPTY_STAR
                    };
                    self.tile(art, star, door - 11. + i as f32 * 11., y + 49., 10., 10.);
                }
                fixtures::SEALED.frame(tick)
            };
            self.tile(art, image, door, y, 65., 74.);
        }
        for h in &room.hazards {
            let x = h.x + h.w * 0.5 - s.scroll;
            let reach = if let HazardKind::Rail { travel, .. } = h.kind {
                f32::from(travel)
            } else {
                0.
            };
            if !visible(x, (h.w * 0.85 + reach).max(32.)) {
                continue;
            }
            let (clip, tint, scale) = match h.kind {
                HazardKind::Tap { .. } => {
                    self.tap(art, h, x, tick);
                    continue;
                }
                HazardKind::Rail { .. } => {
                    self.rail(art, h, x, tick, reach);
                    continue;
                }
                HazardKind::Spill => (fixtures::SPILL, Color::srgb(0.66, 1., 0.17), 1.50),
                HazardKind::Steam => (fixtures::STEAM, FIRE, 1.12),
                HazardKind::Arc => (fixtures::ARC, Color::srgb(0.93, 0.36, 1.), 1.07),
            };
            let height = h.h * scale;
            let y = h.y + height * 0.46;
            self.glow(
                art,
                vec2(x, y),
                vec2(h.w * 1.6, height + 19.),
                tint.with_alpha(0.47),
            );
            self.tile(art, clip.frame(tick + h.x as u64), x, y, h.w * 1.09, height);
        }
        for b in &room.platforms {
            let x = b.x + b.w * 0.5 - s.scroll;
            if b.kind != PlatformKind::Spring || !visible(x, b.w) {
                continue;
            }
            let hit = g.impacts.iter().rev().find(|impact| {
                impact.kind == Effect::Spring
                    && (impact.y - b.top()).abs() < 1.
                    && (impact.x - b.x - b.w * 0.5).abs() < b.w * 0.5 + 8.
            });
            let cap = hit.map_or_else(
                || fixtures::CAP.frame(tick + b.x as u64),
                |impact| fixtures::SPRING.once(impact.age.into()),
            );
            self.tile(art, cap, x, b.y + b.h * 0.54, b.w * 1.10, b.h * 1.17);
        }
    }

    pub fn treasure(&mut self, art: &Art, s: &Session) {
        let g = &s.game;
        for item in &g.pickups {
            let x = item.x - s.scroll;
            if !visible(x, 33.) {
                continue;
            }
            let tick = g.tick + (item.x * 0.32) as u64;
            let (clip, tint, size) = match item.kind {
                PickupKind::Star => (loot::STAR, GOLD, 24.),
                PickupKind::Heart => (loot::HEART, Color::srgb(1., 0.34, 0.52), 17.),
                PickupKind::Magnet => (loot::MAGNET, MINT, 20.),
                PickupKind::Chest => (loot::CHEST, GOLD, 28.),
                PickupKind::Nug => (loot::NUG, Color::srgb(0.72, 1., 0.26), 12.),
            };
            let phase = tick as f32 * 0.055;
            let y = if item.kind == PickupKind::Chest {
                item.y
            } else {
                item.y + phase.sin() * 1.6
            };
            let solid = item.kind != PickupKind::Nug;
            self.glow(
                art,
                vec2(x, y),
                Vec2::splat(size * 2.4),
                tint.with_alpha(if solid { 0.64 } else { 0.34 }),
            );
            self.tile(art, clip.frame(tick), x, y, size, size);
            if solid {
                self.tile(
                    art,
                    prop::SPARK,
                    x + size * 0.45,
                    y + size * 0.39,
                    3.4,
                    4. + phase.cos() * 2.,
                );
            }
        }
        for b in &g.opened {
            let x = b.x - s.scroll;
            if visible(x, 17.) {
                self.tile(
                    art,
                    loot::OPENING.once(g.tick - b.opened_at),
                    x,
                    b.y,
                    28.,
                    28.,
                );
            }
        }
        for n in &g.drops {
            let x = n.x - s.scroll;
            if !visible(x, 10.) {
                continue;
            }
            let size = if n.value > 1 { 15. } else { 12. };
            let dim = n.age < LOCKOUT_TICKS || (n.age > DROP_TICKS - 90 && n.age % 12 < 6);
            self.tile(
                art,
                loot::NUG.frame(g.tick * 2 + n.age as u64),
                x,
                n.y,
                size,
                size,
            )
            .color = Color::WHITE.with_alpha(if dim { 0.58 } else { 1. });
        }
    }

    pub fn spells(&mut self, art: &Art, s: &Session) {
        let g = &s.game;
        for shot in &g.projectiles {
            let at = vec2(shot.x - s.scroll, shot.y);
            if !visible(at.x, 66.) {
                continue;
            }
            let age = u64::from(shot.age);
            let warm = shot.spell == Spell::Die;
            let tint = if warm { GOLD } else { MINT };
            let size = if shot.powered { 1.29 } else { 1. };
            for (i, &(x, y)) in shot.trail.iter().enumerate().rev() {
                if i >= shot.age as usize {
                    continue;
                }
                let fade = 1. - i as f32 / 7.;
                let dim = size * (1. + fade * 6.);
                self.tile(art, prop::DISC, x - s.scroll, y, dim, dim).color =
                    tint.with_alpha(fade * 0.72);
                if i % 2 == 1 {
                    let wobble = (age as f32 * 0.21 + i as f32).sin() * 5.;
                    self.tile(
                        art,
                        prop::SPARK,
                        x - s.scroll + wobble,
                        y + wobble,
                        dim,
                        dim * 1.2,
                    )
                    .color = Color::WHITE.with_alpha(fade);
                }
            }
            self.glow(art, at, Vec2::splat(37. * size), tint.with_alpha(0.84));
            if warm {
                let d = 19. * size;
                self.tile(art, magic::ROLL.frame(age), at.x, at.y, d, d)
                    .flip_x = shot.vx < 0.;
            } else {
                // The flower's bright core is nine drawing units ahead of centre.
                let direction = vec2(shot.vx, shot.vy).normalize_or_zero();
                let width = 25. * size;
                self.turned(
                    art,
                    magic::MISSILE.frame(age),
                    at - direction * (width * 9. / 64.),
                    Vec2::splat(width),
                    direction.to_angle(),
                );
            }
            if shot.powered {
                for side in [-1., 1.] {
                    let orb = at + Vec2::from_angle(age as f32 * 0.28) * side * 14.;
                    self.tile(art, prop::SPARK, orb.x, orb.y, 5., 7.).color = tint;
                }
            }
        }
    }

    pub fn impacts(&mut self, art: &Art, s: &Session) {
        let g = &s.game;
        for impact in &g.impacts {
            let x = impact.x - s.scroll;
            if !visible(x, impact.radius * 1.4) {
                continue;
            }
            let (clip, tint) = match impact.kind {
                Effect::Ember | Effect::Bounce => (magic::EMBER, FIRE),
                Effect::Slam => (magic::SLAM, FIRE),
                Effect::Bloom => (magic::BLOOM, MINT),
                Effect::Strike => (melee::HIT, GOLD),
                Effect::Pickup | Effect::Treasure | Effect::Spring => (magic::SHIMMER, GOLD),
            };
            let age = if impact.kind == Effect::Strike {
                s.flash_age(impact.age)
            } else {
                u64::from(impact.age)
            };
            let width = impact.radius * 2.38;
            let slam = impact.kind == Effect::Slam;
            let height = if slam { width * 0.72 } else { width };
            let y = impact.y + if slam { height * 0.25 } else { 0. };
            let fade = (1. - age as f32 / clip.duration as f32).max(0.);
            self.glow(
                art,
                vec2(x, impact.y),
                vec2(width * 1.6, height * 1.4),
                tint.with_alpha(fade * 0.8),
            );
            self.tile(art, clip.once(age), x, y, width, height).color =
                Color::WHITE.with_alpha((fade * 3.).min(1.));
        }
    }
}
