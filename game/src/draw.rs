//! Compose one illustrated frame. The small pools below reuse Bevy sprite and
//! text entities, so the simulation does not need to own rendering state.
use crate::{Session, debug::Stats, hud, stage::Art};
use bevy::{camera::visibility::RenderLayers, prelude::*, text::FontWeight};
use flatspell::{EnemyKind, Player, Room};

use crate::atlas::{Region, actor, bunny, magic, moth, prop, wisp};
const FONT: f32 = 36.;
const MINT: Color = Color::srgb(0.54, 1., 0.87);

struct Label {
    text: String,
    colour: Color,
    font_px: f32,
    transform: Transform,
}

#[derive(Default)]
pub struct Frame {
    pictures: Vec<(Sprite, Transform)>,
    labels: Vec<Label>,
}

impl Frame {
    fn depth(&self) -> f32 {
        (self.labels.len() + self.pictures.len()) as f32 * 0.25 + 1.
    }

    pub fn text(&mut self, text: impl Into<String>, x: f32, y: f32, size: f32, colour: Color) {
        let font_px = if size >= 18. { 144. } else { FONT };
        self.labels.push(Label {
            font_px,
            text: text.into(),
            colour,
            transform: Transform::from_xyz(x, y, self.depth())
                .with_scale(Vec3::splat(size / font_px)),
        });
    }

    pub fn backdrop(&mut self, texture: Handle<Image>, source: Vec2, at: Vec2, size: Vec2) {
        // Crop a wide panorama to the room card at its native aspect ratio.
        let crop = size * (source / size).min_element();
        let origin = (source - crop) * vec2(0.26, 0.5);
        self.pictures.push((
            Sprite {
                image: texture,
                rect: Some(Rect::from_corners(origin, origin + crop)),
                custom_size: Some(size),
                ..default()
            },
            Transform::from_translation(at.extend(self.depth())),
        ));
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

    pub fn turned(
        &mut self,
        art: &Art,
        tile: Region,
        at: Vec2,
        size: Vec2,
        angle: f32,
    ) -> &mut Sprite {
        self.image(art, tile, at, size);
        let (sprite, pose) = self.pictures.last_mut().unwrap();
        pose.rotation = Quat::from_rotation_z(angle);
        sprite
    }

    pub fn portrait(&mut self, art: &Art, active: usize, centre: Vec2, size: f32, tick: u64) {
        let tile = actor::IDLE[active].frame(tick);
        let sprite = self.image(art, tile, centre, Vec2::splat(size));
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
        self.background(art, s);
        self.fixtures(art, s);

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
        self.treasure(art, s);
        for e in &g.enemies {
            let x = e.x - scroll;
            if !crate::effects::visible(x, 24.) {
                continue;
            }
            let tile = match e.kind {
                EnemyKind::Bunny => bunny::HOP.frame(g.tick),
                EnemyKind::Moth => moth::FLY.frame(g.tick),
                EnemyKind::Wisp => wisp::FLICKER.frame(g.tick),
            };
            self.floor_shadow(art, room, vec2(e.x, e.y), scroll, 21.);
            self.image(art, tile, vec2(x, e.y + 18.7), Vec2::splat(40.))
                .flip_x = e.facing < 0.;
        }
        // Keep the heroes readable inside every landing and pickup flash.
        self.impacts(art, s);
        self.person(art, s, s.companion, false);
        if g.player.slamming {
            let p = g.player;
            self.tile(art, prop::GLOW, p.x - scroll, p.y + 13., 66., 62.)
                .color = Color::srgb(1., 0.38, 0.12);
            self.tile(
                art,
                magic::DIVE.frame(g.tick),
                p.x - scroll,
                p.y + 25.,
                53.,
                62.,
            );
        }
        self.person(art, s, g.player, true);
        self.spells(art, s);
        self.foreground(art, s);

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
        let height = size
            * if p.crouching || (leader && p.slamming) {
                0.69
            } else {
                1.
            };
        let y = p.y + height * (22. / 48.);
        let animator = s.animation[usize::from(!leader)];
        let sprite = self.image(art, animator.frame(actor), vec2(x, y), vec2(size, height));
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
            p.y + if p.crouching { 26. } else { 42. } + (g.tick as f32 * 0.09).sin(),
            10.,
            10.,
        );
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
        &'static mut TextFont,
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
    if !session.menu.title_scene() {
        frame.room(&art, &session);
        if !session.paused() || session.inspecting {
            hud::draw(&mut frame, &art, &session, &stats);
        }
    }
    if !session.inspecting
        && let Some(page) = session.menu.page
    {
        crate::menu_view::paint(&mut frame, &art, &session, page);
    }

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
        if let Some((mut text, mut font, mut transform, mut colour, mut visibility)) = pool.next() {
            if font.font_size != FontSize::Px(label.font_px) {
                font.font_size = FontSize::Px(label.font_px);
            }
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
                    font_size: FontSize::Px(label.font_px),
                    weight: FontWeight::SEMIBOLD,
                    ..default()
                },
                TextColor(label.colour),
                label.transform,
                RenderLayers::layer(1),
            ));
        }
    }
    for (_, _, _, _, mut visibility) in pool {
        visibility.set_if_neq(Visibility::Hidden);
    }
}
