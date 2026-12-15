//! An illustrated bedroom set. All one-shots are cued by the current line,
//! never by wall time, so the reader can linger or pause on any punchline.
use super::{Art, CREAM, Frame, GOLD, INK, LILAC, MINT, Session, button};
use crate::{
    atlas::{actor, ambient, bedtime, fixtures, loot, magic, prop},
    opening::{Beat, Pose, Shot, script},
};
use bevy::prelude::*;

const FLOOR: f32 = 105.;

fn smooth(u: f32) -> f32 {
    let x = u.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

struct ShotTime {
    age: u64,
    t: f32,
    u: f32,
    ease: f32,
    still: bool,
}

impl ShotTime {
    fn at(age: u64, duration: u64, still: bool) -> Self {
        let age = if still { 0 } else { age };
        let u = if still {
            1.
        } else {
            (age as f32 / duration as f32).min(1.)
        };
        Self {
            age,
            t: age as f32 / flatspell::TICKS_PER_SECOND as f32,
            u,
            ease: smooth(u),
            still,
        }
    }

    fn burst(&self, impact: u64, length: u64) -> Option<u64> {
        let elapsed = self.age.checked_sub(impact)?;
        (!self.still && elapsed < length).then_some(elapsed)
    }

    // Resolve holds in the book's tick units. A still is the payoff, even
    // when the prop only starts moving halfway through the shot.
    fn since(&self, delay: u64) -> u64 {
        if self.still {
            u64::MAX
        } else {
            self.age.saturating_sub(delay)
        }
    }
}

pub(super) fn paint(f: &mut Frame, a: &Art, s: &Session) {
    let intro = &s.menu.intro;
    let script = script();
    let beat = intro.current();
    let speaker = crate::NAMES
        .iter()
        .position(|p| *p == beat.line.speaker)
        .unwrap();
    let accent = [GOLD, MINT][speaker];
    let clock = ShotTime::at(intro.elapsed, beat.ticks, intro.still);
    let ShotTime {
        age, t, u, ease, ..
    } = clock;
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
    let dark = match beat.shot {
        Shot::Bedside => 0.,
        Shot::Snooze => smooth((u - 0.4) * 8.),
        Shot::Melt => 1.,
        Shot::Roll => 1. - ease,
        _ => 0.,
    };
    f.rect(
        Vec2::ZERO,
        vec2(480., 270.),
        INK.with_alpha(0.16 + 0.56 * dark),
    );
    f.tile(a, prop::SHADE, 240., 245., 480., 50.).color = Color::WHITE.with_alpha(0.54);
    moon(f, a, beat.shot, &clock, zoom, side);
    for i in 0..8 {
        let q = i as f32;
        let x = 22. + (q * 83.).rem_euclid(438.) + (t + q).sin() * 6.;
        let y = 123. + (q * 47.).rem_euclid(136.) + (t * 0.8 + q).cos() * 7.;
        f.tile(a, ambient::FIREFLY.frame(age + 9 * i), x, y, 8., 8.);
    }
    f.tile(a, prop::FLOOR, 240., FLOOR - 16., 490., 32.);
    f.tile(a, prop::TOP, 240., FLOOR - 1., 486., 8.);
    match beat.shot {
        Shot::Bedside | Shot::Snooze | Shot::Melt => sleepover(f, a, beat, &clock),
        Shot::Roll | Shot::Wish => {
            let wish = beat.shot == Shot::Wish;
            if !wish {
                // Let the close-up carry the foreground objects out of frame.
                let dx = 110. * ease;
                f.tile(a, prop::SHADOW, 74. - dx, FLOOR + 3., 74., 9.);
                f.tile(
                    a,
                    bedtime::QUILT.once(u64::MAX),
                    74. - dx,
                    FLOOR + 29.,
                    65.,
                    65.,
                );
                f.tile(a, prop::SHADOW, 419. + dx, FLOOR + 3., 56., 7.);
                f.tile(
                    a,
                    bedtime::MELT.once(u64::MAX),
                    419. + dx,
                    FLOOR + 26.,
                    56.,
                    56.,
                );
            }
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
                let impact = ember_contact(beat.ticks);
                let progress = if clock.still {
                    1.
                } else {
                    (age as f32 / impact as f32).min(1.)
                };
                let at = ember(progress, y + bob + die * 0.38);
                let d = 10. + 1.4 * (t * 13.).sin();
                f.tile(a, prop::GLOW, at.x, at.y, 4. * d, 4. * d).color = GOLD;
                f.tile(a, prop::SPARK, at.x, at.y, d, d).color = CREAM;
                if let Some(hit) = clock.burst(impact, magic::EMBER.duration) {
                    f.tile(a, magic::EMBER.once(hit), at.x, at.y, 60., 60.);
                }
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
            if let Some(hit) = clock.burst(beat.ticks, magic::SHIMMER.duration) {
                f.tile(a, magic::SHIMMER.once(hit), 348., FLOOR + 38., 108., 108.);
            }
        }
        Shot::Duck | Shot::Ceiling => ceiling(f, a, beat, &clock),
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
                    // Each star spins once, then holds its broad face so
                    // the reader can count all three, including in stills.
                    let spin = clock.since(i * beat.ticks * 19 / 100);
                    f.tile(a, loot::STAR.once(spin), x, y, size, size);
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
        let age = if intro.still {
            clip.duration / 2
        } else if i == speaker {
            age
        } else {
            age.saturating_sub(10)
        };
        let sprite = if i == speaker && matches!(pose, Pose::Idle) && !intro.still {
            crate::animation::speaker_frame(i, age, false)
        } else if age < clip.duration || clip.looping {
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
        let angle = match beat.shot {
            Shot::Snooze => -0.09 * ease,
            Shot::Tiny => 0.15 * (std::f32::consts::PI * u).sin(),
            Shot::Duck => 0.17 * ease,
            Shot::Ceiling => 0.17,
            _ => 0.,
        };
        let jump = if beat.shot == Shot::Tiny {
            27. * (std::f32::consts::PI * u).sin()
        } else {
            0.
        };
        let right = match beat.shot {
            Shot::Duck | Shot::Stars => true,
            Shot::Ceiling => duck_x(ease) >= x,
            _ => i == 0,
        };
        let lean = if right { angle } else { -angle };
        f.turned(
            a,
            sprite,
            vec2(x - size * 0.4 * lean.sin(), FLOOR + 2. + size * 0.45 + jump),
            Vec2::splat(size),
            lean,
        )
        .flip_x = !right;
        if i == speaker {
            f.tile(
                a,
                prop::MARKER,
                x,
                (FLOOR + size * 0.94 + 12. + jump + (t * 2.).sin()).min(252.),
                12.,
                10.,
            )
            .color = accent;
        }
    }
    if beat.shot == Shot::Snooze && u > 0.5 {
        let d = 16. * smooth(4. * (u - 0.5));
        f.tile(
            a,
            prop::HEART,
            261.,
            161. + 12. * ease + 2. * (t * 3.).sin(),
            d,
            d,
        );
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

fn ember_contact(ticks: u64) -> u64 {
    (ticks * 3).div_ceil(4)
}

// The ash drifts from the right. Its final point tracks the top of
// the rising die even when the reader waits on the question.
fn ember(u: f32, target: f32) -> Vec2 {
    let x = 264. + 55. * (1. - u) + 8. * (u * std::f32::consts::TAU).sin();
    vec2(x, 239. + (target - 239.) * u * u)
}

// The original crescent is at (260, 110) from the shelf in the wide
// panorama. Cover it with the actor so there's only ever one moon.
fn moon(f: &mut Frame, a: &Art, shot: Shot, time: &ShotTime, zoom: f32, side: f32) {
    let asleep = match shot {
        Shot::Bedside => 0,
        Shot::Snooze => time.since(0),
        _ => u64::MAX,
    };
    let x = 260. * zoom - side;
    let y = FLOOR + 110. * zoom;
    let d = 66. * zoom;
    f.tile(a, prop::GLOW, x, y, d * 1.6, d * 1.6).color =
        GOLD.with_alpha(if asleep > 27 { 0.17 } else { 0.7 });
    f.tile(
        a,
        bedtime::MOON.once(asleep),
        x + 3. * zoom,
        y + 5. * zoom,
        d,
        d,
    );
}

fn sleepover(f: &mut Frame, a: &Art, beat: &Beat, time: &ShotTime) {
    let ShotTime { t, u, .. } = *time;
    let quiet = beat.shot != Shot::Bedside;
    let melting = beat.shot == Shot::Melt;
    // A beat for the power to go out. The blanket moves after the bell.
    let sag = if melting { time.since(0) } else { 0 };
    let tuck = if melting { time.since(23) } else { 0 };
    let ringing = if !quiet {
        1.
    } else if melting {
        0.
    } else {
        1. - smooth(u * 3.)
    };
    let squish = if beat.shot == Shot::Snooze {
        (1. - (u - 0.34).abs() * 7.).max(0.)
    } else {
        0.
    };
    f.tile(a, prop::SHADOW, 419., FLOOR + 3., 56., 7.);
    f.turned(
        a,
        bedtime::MELT.once(sag),
        vec2(419., FLOOR + 26. - squish * 3.),
        vec2(56. + squish * 5., 56. - squish * 7.),
        (t * 32.).sin() * 0.09 * ringing,
    );
    if ringing > 0. {
        for d in [-1., 1.] {
            let at = vec2(419. + 29. * d, FLOOR + 48. + (t * 24.).sin() * 2.);
            f.scrap(at, vec2(8., 2.5), d * 0.42, GOLD.with_alpha(ringing));
            f.scrap(
                at + vec2(-4. * d, 7.),
                vec2(7., 2.),
                d * 0.8,
                CREAM.with_alpha(ringing),
            );
        }
    }
    if beat.shot == Shot::Snooze && u < 0.6 {
        // His snooze spell travels over their heads, then pings off the button.
        let travel = (u / 0.34).min(1.);
        let y = 196. - 44. * travel + 65. * (travel * std::f32::consts::PI).sin();
        let x = 208. + 211. * travel;
        let size = 15. * (1. - smooth((u - 0.34) / 0.26));
        f.tile(a, prop::GLOW, x, y, size * 3., size * 3.).color = GOLD;
        f.tile(a, prop::SPARK, x, y, size, size).color = CREAM;
    }
    f.tile(a, prop::SHADOW, 74., FLOOR + 3., 74., 9.);
    f.tile(a, bedtime::QUILT.once(tuck), 74., FLOOR + 29., 65., 65.);
    f.tile(a, prop::SHADOW, 264., FLOOR + 3., 34., 6.);
    f.tile(a, magic::ROLL.frame(0), 264., FLOOR + 16., 35., 35.);
}

fn duck_x(progress: f32) -> f32 {
    334. - 270. * progress
}

fn ceiling(f: &mut Frame, a: &Art, beat: &Beat, time: &ShotTime) {
    let reply = beat.shot == Shot::Ceiling;
    let u = if reply {
        time.ease
    } else {
        smooth((time.u - 0.24) / 0.76)
    };
    // Hang the rail from the upper edge. Hold the duck in frame as long
    // as the reader likes, then let the gaze and punchline travel together.
    f.tile(a, prop::FLOOR, 240., 275., 495., 26.).flip_y = true;
    f.tile(a, prop::TOP, 240., 262., 490., 8.).flip_y = true;
    let x = if reply { duck_x(u) } else { 514. - 180. * u };
    let age = time.age;
    let step = (age % bedtime::WADDLE.duration) as f32 / bedtime::WADDLE.duration as f32;
    let walking = u > 0. && u < 1.;
    let dip = if walking {
        (step * std::f32::consts::TAU).sin().abs() * 2.
    } else {
        0.
    };
    let size = 64.;
    let y = 258. - size * 28. / 64. - dip;
    f.tile(a, prop::SHADOW, x, 258., 54., 5.);
    let frame = bedtime::WADDLE.frame(if walking { age } else { 0 });
    f.turned(
        a,
        frame,
        vec2(x, y),
        Vec2::splat(size),
        std::f32::consts::PI,
    );
    if reply {
        // An approving heart, also upside down.
        let at = vec2(x + 31., 214. - time.t.sin() * 1.5);
        f.tile(a, prop::HEART, at.x, at.y, 14., 14.).flip_y = true;
    }
    let shrink = if reply { 1. - u } else { 1. };
    if shrink > 0. {
        let x = 348. + (1. - shrink) * 164.;
        f.tile(a, prop::SHADOW, x, FLOOR + 4., 73., 11.);
        f.turned(
            a,
            magic::ROLL.frame(0),
            vec2(x, FLOOR + 38.),
            Vec2::splat(93.),
            (shrink - 1.) * 3.3,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stills_show_the_payoff_and_have_no_idle_drift() {
        for beat in &script().beats {
            for age in [0, beat.ticks / 2, beat.ticks * 2] {
                let still = ShotTime::at(age, beat.ticks, true);
                assert_eq!((still.age, still.t, still.u, still.ease), (0, 0., 1., 1.));
                assert_eq!(still.since(23), u64::MAX);
            }
            let moving = ShotTime::at(beat.ticks, beat.ticks, false);
            assert_eq!(moving.ease, 1.);
        }
    }

    #[test]
    fn sparks_start_at_contact_and_end_on_the_clip_boundary() {
        assert!(ember(1., 181.).distance(vec2(264., 181.)) < 0.01);
        assert!(ember(0.5, 181.).y > 181.);
        for (shot, clip) in [(Shot::Roll, magic::EMBER), (Shot::Tiny, magic::SHIMMER)] {
            let ticks = script()
                .beats
                .iter()
                .find(|b| b.shot == shot)
                .unwrap()
                .ticks;
            let impact = if shot == Shot::Roll {
                ember_contact(ticks)
            } else {
                ticks
            };
            let flash = |age| ShotTime::at(age, ticks, false).burst(impact, clip.duration);
            assert_eq!(flash(impact - 1), None);
            assert_eq!(flash(impact), Some(0));
            assert_eq!(flash(impact + clip.duration), None);
            assert_eq!(
                ShotTime::at(impact, ticks, true).burst(impact, clip.duration),
                None
            );
        }
    }

    #[test]
    fn the_quilt_follows_the_clock_and_stays_tucked() {
        let beat = script()
            .beats
            .iter()
            .find(|b| b.shot == Shot::Melt)
            .unwrap();
        let frame = |age| bedtime::QUILT.once(ShotTime::at(age, beat.ticks, false).since(23));
        assert_eq!(frame(23), frame(0));
        assert_ne!(frame(0), frame(beat.ticks));
        assert_eq!(frame(beat.ticks), frame(1000));
    }
}
