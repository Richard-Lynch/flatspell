//! Compose one illustrated frame. The small pools below reuse Bevy sprite and
//! text entities, so the simulation does not need to own rendering state.
use crate::{Session, debug::Stats, hud, stage::Art};
use bevy::{camera::visibility::RenderLayers, prelude::*, text::FontWeight};
use flatspell::{EnemyKind, HazardKind, PickupKind, Player, Room};

use crate::atlas::{Region, actor, bunny, moth, prop};
const FONT: f32 = 36.;
const GOLD: Color = Color::srgb(1., 0.8, 0.33);
const MINT: Color = Color::srgb(0.54, 1., 0.87);

struct Label {
    text: String,
    colour: Color,
    transform: Transform,
}

#[derive(Default)]
pub struct Frame {
    pictures: Vec<(Sprite, Transform)>,
    labels: Vec<Label>,
}

impl Frame {
    fn depth(&self) -> f32 {
        (self.labels.len() + self.pictures.len()) as f32 + 1.
    }

    pub fn text(&mut self, text: impl Into<String>, x: f32, y: f32, size: f32, colour: Color) {
        self.labels.push(Label {
            text: text.into(),
            colour,
            transform: Transform::from_xyz(x, y, self.depth()).with_scale(Vec3::splat(size / FONT)),
        });
    }

    pub fn rect(&mut self, origin: Vec2, size: Vec2, colour: Color) {
        self.pictures.push((
            Sprite::from_color(colour, size),
            Transform::from_translation((origin + size * 0.5).extend(self.depth())),
        ));
    }

    fn image(&mut self, art: &Art, tile: Region, at: Vec2, size: Vec2) -> &mut Sprite {
        self.pictures.push((
            Sprite {
                image: art.sheets[tile.page].clone(),
                custom_size: Some(size),
                rect: Some(tile.bounds()),
                ..default()
            },
            Transform::from_translation(at.extend(self.depth())),
        ));
        &mut self.pictures.last_mut().unwrap().0
    }

    pub fn tile(&mut self, art: &Art, tile: Region, x: f32, y: f32, w: f32, h: f32) -> &mut Sprite {
        self.image(art, tile, vec2(x, y), vec2(w, h))
    }

    pub fn portrait(&mut self, art: &Art, active: usize, centre: Vec2) {
        let tile = actor::IDLE[active].frames[0];
        let sprite = self.image(art, tile, centre, vec2(20., 20.));
        let [x, y, w, h] = tile.rect.map(|v| v as f32);
        let start = vec2(x, y);
        let scale = vec2(w, h) / 192.;
        sprite.rect = Some(Rect::from_corners(
            start + vec2(43., 18.) * scale,
            start + vec2(149., 124.) * scale,
        ));
    }

    fn floor_shadow(&mut self, art: &Art, room: &Room, p: Vec2, scroll: f32, size: f32) {
        let floor = room
            .platforms
            .iter()
            .filter(|b| p.x >= b.x && p.x <= b.x + b.w && p.y >= b.top())
            .fold(room.floor, |f, b| f.max(b.top()));
        let opacity = 1. - ((p.y - floor) / 135.).min(0.84);
        self.tile(art, prop::SHADOW, p.x - scroll, floor + 0.9, size, 4.6)
            .color = Color::WHITE.with_alpha(opacity);
    }

    fn room(&mut self, art: &Art, s: &Session) {
        let g = &s.game;
        let room = &g.room;
        let scroll = s.scroll;
        let t = g.tick as f32 / 60.;
        let door = room.exit - scroll;
        if g.unlocked() {
            self.tile(art, prop::GLOW, door, room.floor + 35., 107., 117.)
                .color = MINT.with_alpha(0.52);
        }
        self.tile(
            art,
            if g.unlocked() {
                prop::OPEN
            } else {
                prop::LOCKED
            },
            door,
            room.floor + 35.,
            61.,
            72.,
        );
        if g.unlocked() {
            self.tile(
                art,
                prop::ARROW,
                door + 2. * (t * 5.).sin(),
                room.floor + 83.,
                18.,
                18.,
            );
        } else if door < 460. {
            self.tile(art, prop::BADGE, door, room.floor + 82., 43., 16.);
            for i in 0..flatspell::STARS_PER_ROOM {
                self.tile(
                    art,
                    if i < g.stars {
                        prop::STAR
                    } else {
                        prop::EMPTY_STAR
                    },
                    door - 11. + i as f32 * 11.,
                    room.floor + 82.,
                    10.,
                    10.,
                );
            }
        }

        // Dust in shafts of moonlight. Move it more slowly than the furniture.
        for i in 0..29 {
            let k = i as f32;
            let x = (k * 83.7 - scroll * 0.72 + (t + k).sin() * 4.).rem_euclid(500.) - 10.;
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
            .color = Color::srgba(1., 0.91, 0.62, pulse * 0.7);
        }

        for h in &room.hazards {
            let mid = h.x - scroll + h.w * 0.5;
            match h.kind {
                HazardKind::Spill => {
                    self.tile(art, prop::GLOW, mid, h.y + 3., h.w * 1.5, 31.)
                        .color = Color::srgba(0.7, 1., 0.22, 0.4);
                    self.tile(
                        art,
                        prop::SPILL,
                        mid,
                        h.y + h.h * 0.42,
                        h.w + 3.,
                        h.h * 1.56 + (t * 5.).sin(),
                    );
                    for i in 0..5 {
                        let phase = (i as f32 * 0.73 + t * 0.91).fract();
                        let x = mid + h.w * (i as f32 - 2.) * 0.17;
                        let size = (1. - phase) * 4. + 1.;
                        self.tile(art, prop::BUBBLE, x, h.y + 5. + phase * 17., size, size)
                            .color = Color::WHITE.with_alpha(1. - phase);
                    }
                }
                HazardKind::Steam => {
                    let height = h.h + 3.0 + 2. * (t * 8.).sin();
                    self.tile(art, prop::GLOW, mid, h.y + 4., h.w * 1.8, 44.)
                        .color = Color::srgba(1., 0.3, 0.16, 0.52);
                    self.tile(art, prop::STEAM, mid, h.y + height * 0.5 - 1., h.w, height);
                }
            }
        }

        if g.buddy || room.buddy.is_some() {
            let buddy = s.buddy;
            let mut centre = buddy.centre - vec2(scroll, 0.);
            if buddy.perched() {
                // The sofa is part of the more slowly scrolling back wall.
                centre.x += scroll * crate::stage::PARALLAX;
                self.tile(art, prop::SHADOW, centre.x, centre.y - 23., 43., 5.);
            } else {
                self.tile(art, prop::GLOW, centre.x, centre.y, 54., 54.)
                    .color = MINT.with_alpha(0.4);
            }
            self.image(art, buddy.frame(), centre, Vec2::splat(buddy.size))
                .flip_x = buddy.centre.x > g.player.x;
        }
        for item in &g.pickups {
            let x = item.x - scroll;
            let phase = item.x + t * 3.;
            let y = item.y + phase.sin() * 2.;
            let (id, tint, size) = match item.kind {
                PickupKind::Star => (prop::STAR, GOLD, 19.),
                PickupKind::Heart => (prop::HEART, Color::srgb(1., 0.34, 0.52), 15.),
            };
            self.tile(art, prop::GLOW, x, y, size * 2.6, size * 2.6)
                .color = tint.with_alpha(0.68);
            self.tile(art, id, x, y, size, size);
            self.tile(art, prop::SPARK, x + 10., y + 7., 3., 5. + 2. * phase.cos())
                .color = GOLD;
            self.tile(art, prop::SPARK, x - 10., y - 4., 3., 3. - phase.cos());
        }

        for e in &g.enemies {
            let x = e.x - scroll;
            let tile = match e.kind {
                EnemyKind::Bunny => bunny::HOP.frame(g.tick),
                EnemyKind::Moth => moth::FLY.frame(g.tick),
            };
            self.floor_shadow(art, room, vec2(e.x, e.y), scroll, 21.);
            self.image(art, tile, vec2(x, e.y + 18.7), Vec2::splat(40.))
                .flip_x = e.facing < 0.;
        }
        self.person(art, s, s.companion, false);
        self.person(art, s, g.player, true);

        for b in &s.bursts {
            let u = f32::from(b.age) / 26.;
            for i in 0..8 {
                let ray = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4);
                let at = b.at + ray * (4. + u * 19.) + vec2(-scroll, 10. * u);
                let size = 6. * (1. - u);
                self.tile(art, prop::SPARK, at.x, at.y, size, size * 1.3)
                    .color = b.colour.with_alpha(b.colour.alpha() * (1. - u));
            }
        }
    }

    fn person(&mut self, art: &Art, s: &Session, p: Player, leader: bool) {
        let g = &s.game;
        let actor = if leader { g.active } else { g.active ^ 1 };
        let x = p.x - s.scroll;
        let size = if leader { 42. } else { 39. };
        self.floor_shadow(art, &g.room, vec2(p.x, p.y), s.scroll, 19.);
        let y = p.y + size * (22. / 48.);
        let animator = s.animation[usize::from(!leader)];
        let sprite = self.image(art, animator.frame(actor), vec2(x, y), Vec2::splat(size));
        sprite.flip_x = animator.facing_left(p);
        if !leader {
            sprite.color = Color::srgb(0.92, 0.89, 0.99);
            return;
        }
        if p.hurt > 0 && p.hurt % 10 < 5 {
            sprite.color = Color::srgba(1., 0.77, 0.77, 0.62);
        }
        self.tile(
            art,
            prop::MARKER,
            x,
            p.y + 42. + (g.tick as f32 * 0.09).sin(),
            10.,
            10.,
        );
        if p.attack > 0 {
            let reach = g.tuning.reach;
            let centre = x + p.facing * (reach + 8.) * 0.5;
            self.tile(art, prop::GLOW, centre, p.y + 15., reach + 10., 41.)
                .color = MINT.with_alpha(0.64);
            let slash = self.tile(art, prop::SPELL, centre, p.y + 15., reach - 5., 32.);
            slash.flip_x = p.facing < 0.;
            slash.color = Color::WHITE.with_alpha((f32::from(p.attack) * 0.4).min(1.));
        }
    }
}

#[derive(Component)]
pub struct Picture;

#[derive(Component)]
pub struct Caption;

type PicturePool<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Sprite,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    With<Picture>,
>;
type CaptionPool<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text2d,
        &'static mut Transform,
        &'static mut TextColor,
        &'static mut Visibility,
    ),
    (With<Caption>, Without<Picture>),
>;

pub fn paint(
    mut commands: Commands,
    art: Res<Art>,
    session: Res<Session>,
    stats: Res<Stats>,
    mut frame: Local<Frame>,
    mut pictures: PicturePool,
    mut captions: CaptionPool,
) {
    frame.room(&art, &session);
    hud::draw(&mut frame, &art, &session, &stats);

    let mut pool = pictures.iter_mut();
    for (sprite, transform) in frame.pictures.drain(..) {
        if let Some((mut image, mut pose, mut visibility)) = pool.next() {
            *image = sprite;
            *pose = transform;
            *visibility = Visibility::Visible;
        } else {
            commands.spawn((Picture, sprite, transform, RenderLayers::layer(1)));
        }
    }
    for (_, _, mut visibility) in pool {
        *visibility = Visibility::Hidden;
    }

    let mut pool = captions.iter_mut();
    for label in frame.labels.drain(..) {
        if let Some((mut text, mut transform, mut colour, mut visibility)) = pool.next() {
            if text.0 != label.text {
                text.0 = label.text;
            }
            transform.set_if_neq(label.transform);
            colour.set_if_neq(TextColor(label.colour));
            visibility.set_if_neq(Visibility::Visible);
        } else {
            commands.spawn((
                Caption,
                Text2d::new(label.text),
                TextFont {
                    font: art.font.clone().into(),
                    font_size: FontSize::Px(FONT),
                    weight: FontWeight::SEMIBOLD,
                    ..default()
                },
                TextColor(label.colour),
                label.transform,
                RenderLayers::layer(1),
            ));
        }
    }
    for (_, _, _, mut visibility) in pool {
        visibility.set_if_neq(Visibility::Hidden);
    }
}
