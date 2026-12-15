//! All cosmetics use the game clock. Nothing in this module can modify the
//! simulation, including the little creatures that react to a passing player.
use crate::{
    Session, WIDTH,
    atlas::{ambient, fixtures, loot, magic, melee, prop},
    draw::Frame,
    stage::Art,
};
use bevy::prelude::*;
use flatspell::{DROP_TICKS, Effect, HazardKind, LOCKOUT_TICKS, PickupKind, PlatformKind, Spell};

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

    pub fn background(&mut self, art: &Art, s: &Session) {
        let tick = s.game.tick;
        let t = tick as f32 / 60.;
        for i in 0..21 {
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
            .color = Color::srgba(1., 0.91, 0.62, pulse * 0.68);
        }
        for i in 0..5 {
            let k = i as f32;
            let x = (120. + k * 219. + t * (k - 2.) * 4. - s.scroll * 0.92).rem_euclid(704.) - 46.;
            let y = 170. + (t * 1.2 + k * 35.).sin() * 32. + (k * 17.).cos() * 23.;
            self.tile(art, ambient::FIREFLY.frame(tick + 13 * i), x, y, 12., 12.)
                .color = Color::WHITE.with_alpha(0.78);
        }
        for i in 0..3 {
            let k = i as f32;
            let u = (t * 0.057 + k * 0.35).fract();
            let x = (96. + k * 285. + (u * 17. + k).sin() * 28. - s.scroll * 0.87).rem_euclid(785.)
                - 30.;
            let y = 258. - u * 204.;
            let alpha = (0.5 - (0.5 * (u * std::f32::consts::TAU).cos())) * 0.56;
            self.turned(
                art,
                ambient::LEAF.frame(tick + 8 * i),
                vec2(x, y),
                vec2(16., 16.),
                (t + k).sin() * 0.6,
            )
            .color = Color::WHITE.with_alpha(alpha);
        }
    }

    pub fn foreground(&mut self, art: &Art, s: &Session) {
        let g = &s.game;
        let p = g.player;
        // Foreground sprigs bend away when brushed. Pages, ducks and sprouts
        // hop as the player passes. They are never part of the collision map.
        let start = (s.scroll / 149.) as u64;
        for i in start..start + 5 {
            let anchor = 94. + i as f32 * 149. + (i as f32 * 1.85).sin() * 31.;
            let x = anchor - s.scroll;
            if !visible(x, 32.) {
                continue;
            }
            let near = (1. - (anchor - p.x).abs() / 43.).max(0.)
                * (1. - (p.y - g.room.floor).abs() / 38.).max(0.);
            let wave = (near * std::f32::consts::FRAC_PI_2).sin();
            let away = (anchor - p.x) / 43.;
            let clock = g.tick + i * 13;
            let tick = clock as f32;
            if i % 3 != 1 {
                let dx = wave * away * 7.;
                let pos = vec2(x + dx, g.room.floor - 7. - wave * 2.);
                self.turned(
                    art,
                    ambient::SPRIG.frame(clock),
                    pos,
                    vec2(20., 17.),
                    -dx * 0.18,
                )
                .color = Color::srgba(0.86, 0.84, 0.93, 0.84);
            } else {
                let clip = match (g.room_index + i as usize / 3) % 3 {
                    0 => ambient::PAGE,
                    1 => ambient::SPROUT,
                    _ => ambient::DUCK,
                };
                let dx = (tick * 0.046).sin() * 3. + away * wave * 17.;
                let pos = vec2(x + dx, g.room.floor - 6. + wave * 11.);
                self.turned(art, clip.frame(clock), pos, Vec2::splat(18.), dx * 0.04)
                    .flip_x = i % 2 == 1;
            }
        }
    }

    pub fn fixtures(&mut self, art: &Art, s: &Session) {
        let g = &s.game;
        let room = &g.room;
        let tick = g.tick;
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
            if !visible(x, h.w * 0.85) {
                continue;
            }
            let (clip, tint, scale) = match h.kind {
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
