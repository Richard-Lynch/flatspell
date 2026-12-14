//! A two-layer bedroom set. Anchor the lamp's base to the shelf as the lens
//! pushes in. The actors and die change size independently of the background.
use super::{Art, CREAM, Frame, GOLD, INK, LILAC, MINT, Session, button};
use crate::{
    atlas::{actor, ambient, fixtures, loot, magic, prop},
    opening::{Pose, Shot, script},
};
use bevy::prelude::*;

const FLOOR: f32 = 105.;

pub(super) fn paint(f: &mut Frame, a: &Art, s: &Session) {
    let intro = &s.menu.intro;
    let script = script();
    let beat = intro.current();
    let speaker = crate::NAMES
        .iter()
        .position(|p| *p == beat.line.speaker)
        .unwrap();
    let accent = [GOLD, MINT][speaker];
    let age = if intro.still { 0 } else { intro.elapsed };
    let t = age as f32 / flatspell::TICKS_PER_SECOND as f32;
    let u = if intro.still {
        1.
    } else {
        (age as f32 / beat.ticks as f32).min(1.)
    };
    let ease = u * u * (3. - 2. * u);
    let prev = &script.beats[intro.beat.saturating_sub(1)].stage;
    let now = &beat.stage;
    let mix = |from: f32, to: f32| from + (to - from) * ease;
    let zoom = mix(prev.zoom, now.zoom);
    let side = mix(prev.pan, now.pan);
    let size = mix(prev.size, now.size);
    let (_, image, source) = &a.previews[0];
    let span = 270. * source.x / source.y * zoom;
    f.backdrop(
        image.clone(),
        *source,
        vec2(span * 0.5 - side, FLOOR + 27. * zoom),
        vec2(span, 270. * zoom),
    );
    f.rect(Vec2::ZERO, vec2(480., 270.), INK.with_alpha(0.16));
    f.tile(a, prop::SHADE, 240., 245., 480., 50.).color = Color::WHITE.with_alpha(0.54);
    for i in 0..8 {
        let q = i as f32;
        let x = 22. + (q * 83.).rem_euclid(438.) + (t + q).sin() * 6.;
        let y = 123. + (q * 47.).rem_euclid(136.) + (t * 0.8 + q).cos() * 7.;
        f.tile(a, ambient::FIREFLY.frame(age + 9 * i), x, y, 8., 8.);
    }
    f.tile(a, prop::FLOOR, 240., FLOOR - 16., 490., 32.);
    f.tile(a, prop::TOP, 240., FLOOR - 1., 486., 8.);
    match beat.shot {
        Shot::Bedside => {
            f.tile(a, prop::SHADOW, 264., FLOOR + 3., 34., 6.);
            f.tile(a, magic::ROLL.frame(0), 264., FLOOR + 16., 35., 35.);
        }
        Shot::Roll | Shot::Wish => {
            let wish = beat.shot == Shot::Wish;
            let die = if wish {
                40. + ease * 16.
            } else {
                35. + ease * 5.
            };
            let y = FLOOR
                + if wish {
                    58. + 30. * ease
                } else {
                    16. + 42. * ease
                };
            let bob = (t * 3.).sin() * 2.;
            f.tile(a, prop::SHADOW, 264., FLOOR + 3., 34., 6.);
            f.tile(a, prop::GLOW, 264., y, 130., 130.).color = GOLD.with_alpha(0.82);
            f.tile(a, magic::ROLL.frame(age), 264., y + bob, die, die);
            if wish {
                f.tile(a, magic::SHIMMER.frame(age), 264., y, 111., 111.);
                for i in 0..12 {
                    let angle = i as f32 * std::f32::consts::TAU / 12. + t * 0.36;
                    let p = Vec2::from_angle(angle);
                    let r = 19. + 43. * ease;
                    let d = 4. + (i % 3) as f32 * 2.5;
                    f.tile(a, prop::SPARK, 264. + p.x * r, y + p.y * r * 0.83, d, d)
                        .color = if i % 2 == 0 { MINT } else { GOLD };
                }
            } else {
                let x = 319. - 55. * u;
                f.tile(a, magic::EMBER.frame(age), x, 224. - 45. * u * u, 13., 13.);
            }
        }
        Shot::Tiny => {
            let d = 56. + ease * 37.;
            f.tile(a, prop::SHADOW, 348., FLOOR + 4., 73., 11.);
            f.turned(
                a,
                magic::ROLL.frame(0),
                vec2(264. + 84. * ease, FLOOR + 88. - 50. * u * u),
                Vec2::splat(d),
                (1. - ease) * 2.3,
            );
            f.tile(a, magic::SHIMMER.frame(age), 349., FLOOR + 54., 108., 108.);
        }
        Shot::Kitchen => {
            let (_, kitchen, source) = a.previews.iter().find(|(n, _, _)| n == "Kitchen").unwrap();
            let at = vec2(350., 185.);
            f.tile(a, prop::PANEL, at.x, at.y, 213., 116.);
            f.backdrop(kitchen.clone(), *source, at, vec2(190., 90.));
            f.tile(a, prop::GLOW, at.x, at.y, 128., 108.).color = GOLD;
            f.tile(
                a,
                magic::ROLL.frame(age),
                at.x,
                at.y + (t * 2.).sin() * 3.,
                54.,
                54.,
            );
            for (x, y, d) in [(217., 177., 7.), (232., 186., 12.), (248., 191., 17.)] {
                f.tile(a, prop::DISC, x, y, d, d).color = CREAM;
            }
        }
        Shot::Stars => {
            f.tile(a, prop::SHADOW, 416., FLOOR + 2., 80., 9.);
            let door = if u < 0.7 {
                fixtures::SEALED.frame(age)
            } else if age < beat.ticks + 25 && !intro.still {
                fixtures::UNLOCK.once(age.saturating_sub(beat.ticks * 7 / 10))
            } else {
                fixtures::PORTAL.frame(age)
            };
            f.tile(a, door, 416., FLOOR + 53., 94., 118.);
            for i in 0..3 {
                let q = i as f32;
                let y = FLOOR + 57. + [0., 27., 12.][i as usize] + 3. * (t * 2. + q).sin();
                let x = 218. + 65. * q;
                let size = 38. * ((u - q * 0.19) * 4.).clamp(0., 1.);
                if size > 0. {
                    f.tile(a, prop::GLOW, x, y, size * 2., size * 2.).color = GOLD;
                    f.tile(a, loot::STAR.frame(age + 17 * i), x, y, size, size);
                }
            }
        }
    }

    for (i, pose) in beat.poses.iter().enumerate() {
        let x = mix(prev.centres[i], now.centres[i]);
        let clip = match pose {
            Pose::Idle => actor::IDLE[i],
            Pose::Look => actor::LOOK[i],
            Pose::Wave => actor::WAVE[i],
            Pose::Cheer => actor::CHEER[i],
        };
        let sprite = if age < clip.duration || clip.looping {
            clip.frame(age)
        } else {
            actor::IDLE[i].frame(age - clip.duration)
        };
        if i == speaker {
            f.tile(
                a,
                prop::GLOW,
                x,
                FLOOR + size * 0.46,
                size * 1.5,
                size * 1.4,
            )
            .color = accent.with_alpha(0.5);
        }
        f.tile(a, prop::SHADOW, x, FLOOR + 3., size * 0.65, size * 0.1);
        f.tile(a, sprite, x, FLOOR + 2. + size * 0.45, size, size)
            .flip_x = i == 1 && beat.shot != Shot::Stars;
        if i == speaker {
            f.tile(
                a,
                prop::MARKER,
                x,
                FLOOR + size * 0.94 + 12. + (t * 2.).sin(),
                12.,
                10.,
            )
            .color = accent;
        }
    }
    f.rect(Vec2::ZERO, vec2(480., 98.), INK);
    f.tile(a, prop::PANEL, 240., 67., 462., 63.);
    f.text(&beat.line.speaker, 68., 74., 14., accent);
    f.rect(vec2(122., 49.), vec2(0.8, 36.), GOLD.with_alpha(0.45));
    let first = 68. - (script.beats.len() - 1) as f32 * 4.;
    for i in 0..script.beats.len() {
        let x = first + i as f32 * 8.;
        if i == intro.beat {
            f.tile(a, prop::SPARK, x, 55., 8., 8.).color = accent;
        } else {
            f.tile(a, prop::DISC, x, 55., 4., 4.).color = if i < intro.beat {
                accent
            } else {
                LILAC.with_alpha(0.4)
            };
        }
    }
    for (i, row) in beat.line.text.iter().enumerate() {
        let y = 67. + (beat.line.text.len() - 1) as f32 * 8.5;
        f.text(row, 292., y - 17. * i as f32, 11.8, CREAM);
    }
    if intro.paused {
        f.rect(vec2(0., 100.), vec2(480., 170.), INK.with_alpha(0.42));
        f.tile(a, prop::PILL, 240., 185., 95., 25.);
        f.text("Paused", 240., 185., 12., CREAM);
    }
    for (i, b) in s.menu.buttons().iter().enumerate() {
        button(f, a, s, b, s.menu.focus == i, t);
    }
}
