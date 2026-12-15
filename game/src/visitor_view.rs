//! Visitor art sits behind all actionable objects and both heroes.
use crate::{
    Session,
    atlas::{ambient, prop},
    draw::Frame,
    effects::visible,
    stage::Art,
};
use bevy::prelude::*;
use flatspell::visitors::{BOB_TICKS, Kind, Pose, SCATTER_TICKS};
use std::f32::consts::{PI, TAU};

impl Frame {
    pub fn visitors(&mut self, art: &Art, s: &Session) {
        for v in &s.visitors.actors {
            let x = v.x - s.scroll;
            if !visible(x, 52.) {
                continue;
            }
            let Some(a) = v.at(s.game.tick) else { continue };
            let t = (a.clock % 3600) as f32 * TAU / 3600.;
            let y = v.base;
            let size = v.size;
            let clip = match v.kind {
                Kind::Leaf => {
                    let u = a.cycle;
                    self.turned(
                        art,
                        ambient::LEAF.frame(a.clock),
                        vec2(x + 22. * (u * 13.).sin(), y + 20. - u * 106.),
                        Vec2::splat(size),
                        0.9 * (u * 17.).sin(),
                    )
                    .color = Color::WHITE.with_alpha(0.63 * a.alpha);
                    continue;
                }
                Kind::Firefly => {
                    let u = a.cycle * TAU;
                    self.tile(
                        art,
                        ambient::FIREFLY.frame(a.clock),
                        x + 19. * (u * 1.5).cos(),
                        y + 17. * (u * 2. + t * 2.).sin(),
                        size,
                        size,
                    )
                    .color = Color::WHITE.with_alpha(0.83 * a.alpha);
                    continue;
                }
                Kind::Duck => ambient::DUCK,
                Kind::Page => ambient::PAGE,
                Kind::Sprig => ambient::SPRIG,
                Kind::Sprout => ambient::SPROUT,
            };
            if let Pose::Scatter { age } = a.pose {
                self.paper_bits(vec2(x, y + size * 0.38), age as f32 / SCATTER_TICKS as f32);
                continue;
            }
            let (lift, squash) = match a.pose {
                Pose::Bob { age } => {
                    let u = age as f32 / BOB_TICKS as f32;
                    let hop = (PI * ((u - 0.10) / 0.66).clamp(0., 1.)).sin().max(0.);
                    let wobble = (u * 4. * PI).sin() * (1. - u);
                    (12. * hop, 0.20 * wobble)
                }
                _ => (0., 0.),
            };
            self.tile(
                art,
                prop::SHADOW,
                x,
                y + 0.4,
                size * (1. - lift * 0.025),
                2.8,
            )
            .color = Color::WHITE.with_alpha(0.65 * a.alpha);
            let tile = clip.frame(a.clock);
            let height = size * (1. - squash);
            // The source's y=60 baseline is 28/64 of the image below centre.
            // Region::crop samples between texel centres (one pixel shorter).
            let pixels = tile.rect[3] as f32 * art.detail.scale();
            let centre = y + lift + height * (28. / 64.) * pixels / (pixels - 1.);
            self.tile(art, tile, x, centre, size * (1. + squash), height)
                .color = Color::WHITE.with_alpha(a.alpha);
            if v.kind.responsive() {
                // Soft paired tick marks never use the collectible halo.
                let pulse = (t * 21.).sin().max(0.).powi(4);
                for i in 0..2 {
                    let j = i as f32;
                    self.turned(
                        art,
                        prop::DISC,
                        vec2(x + size * (0.36 + j * 0.13), centre + size * 0.31 - j * 2.6),
                        vec2(1.45, 3.3 + 1.4 * pulse),
                        -(0.37 + j * 0.65),
                    )
                    .color = Color::srgba(0.68, 1., 0.94, a.alpha * (0.55 + 0.42 * pulse));
                }
            }
        }
    }

    fn paper_bits(&mut self, origin: Vec2, u: f32) {
        // Staggered paper and sealing wax, all caught above the surface.
        let ink = [
            Color::srgb(1., 0.96, 0.73),
            Color::srgb(1., 0.71, 0.44),
            Color::srgb(1., 0.43, 0.42),
        ];
        for i in 0..11 {
            let n = i as f32;
            let side = n * 0.2 - 1.;
            let height = 11. + ((i * 7) % 13) as f32;
            let at = origin
                + vec2(
                    side * (4. + u * 25.),
                    height * 4. * u * (1. - u) + 1.8 * (n + u * 8.).sin(),
                );
            let width = 1.2 + 2.2 * (n + u * TAU).cos().abs();
            self.scrap(
                at,
                vec2(width, 4.3),
                n + side * u * 11.,
                ink[i % 3].with_alpha((1. - u) * 0.95),
            );
        }
    }
}
