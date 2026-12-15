//! Compose one illustrated frame. The small pools below reuse Bevy sprite and
//! text entities, so the simulation does not need to own rendering state.
use crate::{Session, debug::Stats, hud, stage::Art};
use bevy::{camera::visibility::RenderLayers, prelude::*, text::FontWeight};
use flatspell::{Direction, Enemy, EnemyKind, Player, Room, behaviour::Mode};

use crate::atlas::{ANCHORS, PORTRAIT, Region, actor, bunny, magic, melee, moth, prop, wisp};
const MINT: Color = Color::srgb(0.54, 1., 0.87);

// Choose the side of the enemy in the viewport. World sprites receive the
// camera offset together at the end of Frame::room.
fn alert_offset(feet: f32, camera: f32, rise: f32) -> f32 {
    if feet - camera + rise > 211. {
        -19.
    } else {
        rise
    }
}

struct Label {
    text: String,
    colour: Color,
    font_px: f32,
    transform: Transform,
}

#[derive(Default)]
pub struct Frame {
    display_scale: Option<f32>,
    pictures: Vec<(Sprite, Transform)>,
    labels: Vec<Label>,
}

impl Frame {
    fn depth(&self) -> f32 {
        (self.labels.len() + self.pictures.len()) as f32 * 0.25 + 1.
    }

    pub fn text(&mut self, text: impl Into<String>, x: f32, y: f32, size: f32, colour: Color) {
        // Text2d multiplies this request by the window scale during rasterization.
        // Target three physical glyph sizes across resizes and monitor changes.
        let physical = if size <= 12. {
            48.
        } else if size <= 28. {
            112.
        } else {
            208.
        };
        let font_px = physical / self.display_scale.unwrap_or(1.);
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

    pub fn scrap(&mut self, at: Vec2, size: Vec2, angle: f32, colour: Color) {
        self.pictures.push((
            Sprite::from_color(colour, size),
            Transform::from_translation(at.extend(self.depth()))
                .with_rotation(Quat::from_rotation_z(angle)),
        ));
    }

    fn image(&mut self, art: &Art, tile: Region, at: Vec2, size: Vec2) -> &mut Sprite {
        self.pictures.push((
            Sprite {
                image: art.sheets[tile.page].clone(),
                custom_size: Some(size),
                rect: Some(tile.crop(art.detail.scale())),
                ..default()
            },
            Transform::from_translation(at.extend(self.depth())),
        ));
        &mut self.pictures.last_mut().unwrap().0
    }

    pub fn tile(&mut self, art: &Art, tile: Region, x: f32, y: f32, w: f32, h: f32) -> &mut Sprite {
        let sprite = self.image(art, tile, vec2(x, y), vec2(w, h));
        // Keep the outline and corner radius constant on very wide labels.
        // Insets are measured in the selected profile's actual crop pixels.
        let inset = match tile {
            prop::PILL | prop::BADGE => 31.,
            prop::PANEL => 9.,
            prop::KEY => 17.,
            _ => return sprite,
        };
        let side = sprite.rect.unwrap().width();
        sprite.image_mode = SpriteImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(side * inset / 64.),
            max_corner_scale: if tile == prop::PANEL { 72. / side } else { 1. },
            ..default()
        });
        sprite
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
        let [x, y, w, h] = tile.rect.map(|v| v as f32 * art.detail.scale());
        let [left, top, width, height] = PORTRAIT;
        let origin = vec2(x + w * left, y + h * top);
        sprite.rect = Some(Rect::from_corners(
            origin,
            origin + vec2(w * width, h * height),
        ));
    }

    fn floor_shadow(&mut self, art: &Art, room: &Room, tick: u64, p: Vec2, scroll: f32, size: f32) {
        let floor = room
            .platforms_at(tick)
            .filter(|b| p.x >= b.x && p.x <= b.x + b.w && p.y >= b.top())
            .fold(room.floor, |f, b| f.max(b.top()));
        let opacity = 1. - ((p.y - floor) / 135.).min(0.84);
        self.tile(art, prop::SHADOW, p.x - scroll, floor + 0.9, size, 4.6)
            .color = Color::WHITE.with_alpha(opacity);
    }

    // An inked exclamation mark stays readable without colour or sound.
    // High flyers wear it below their feet to leave the HUD clear.
    fn warning(
        &mut self,
        art: &Art,
        feet: Vec2,
        lift: f32,
        facing: f32,
        colour: Color,
        progress: f32,
    ) {
        let pop = (std::f32::consts::PI * (progress * 3.).min(1.)).sin();
        let base = feet + Vec2::Y * (lift + 1.6 * pop);
        let scale = 0.94 + 0.22 * pop + 0.13 * progress;
        let lean = 0.14 * facing;
        let centre = base + vec2(lean, 1.) * (7. * scale);
        self.tile(art, prop::GLOW, centre.x, centre.y, 25., 25.)
            .color = colour.with_alpha(0.42 + 0.38 * progress);
        for (width, paint) in [(2.6, Color::srgb(0.14, 0.07, 0.22)), (0., colour)] {
            self.turned(
                art,
                prop::DISC,
                base,
                Vec2::splat((3.9 + width) * scale),
                0.,
            )
            .color = paint;
            let stroke = vec2(4.3 + width, 9.2 + width) * scale;
            self.turned(art, prop::DISC, centre, stroke, -lean).color = paint;
        }
        self.tile(art, prop::DISC, centre.x - 0.35, centre.y + 2., 1.6, 2.5)
            .color = Color::srgb(1., 0.99, 0.87);
        for side in [-1., 1.] {
            let ray = centre + vec2(side * (6.7 + pop), 0.8);
            self.turned(art, prop::DISC, ray, vec2(1.9, 5. + pop), -0.93 * side)
                .color = colour;
        }
    }

    fn enemy(&mut self, art: &Art, e: &Enemy, x: f32, tick: u64, camera: f32) {
        let (clip, accent, rise) = match e.kind {
            EnemyKind::Bunny => (bunny::HOP, Color::srgb(1., 0.77, 0.22), 22.),
            EnemyKind::Moth => (moth::FLY, Color::srgb(0.43, 1., 0.93), 23.),
            EnemyKind::Wisp => (wisp::FLICKER, Color::srgb(1., 0.43, 0.54), 30.),
        };
        let mut tile = clip.frame(tick);
        let mut squash = 0.;
        let mut lean: f32 = 0.;
        if e.has_brain() {
            match e.mode() {
                Mode::Warning => {
                    let progress = e.progress();
                    let offset = alert_offset(e.y, camera, rise);
                    self.warning(art, vec2(x, e.y), offset, e.facing, accent, progress);
                    // Settle into the hop's planted poses as the ears fold back.
                    let load = progress * progress;
                    squash = 0.04 + 0.10 * load;
                    match e.kind {
                        EnemyKind::Bunny => {
                            let cel = if progress < 0.28 {
                                5
                            } else if progress < 0.68 {
                                6
                            } else {
                                4
                            };
                            tile = clip.frames.get(cel).copied().unwrap_or(tile);
                        }
                        EnemyKind::Moth => {
                            tile = clip.frame(tick.wrapping_mul(2));
                            lean = 0.14 * e.facing * load;
                        }
                        EnemyKind::Wisp => lean = 0.21 * e.facing * load,
                    }
                }
                Mode::Pursuit | Mode::Dodge => {
                    // Streaks follow the intended flight, including a vertical dodge.
                    let forward = vec2(e.facing, 0.);
                    let flight = e.kind != EnemyKind::Bunny;
                    let direction = if flight {
                        e.target()
                            .and_then(|p| vec2(p.x - e.x, p.y - e.y).try_normalize())
                            .unwrap_or(forward)
                    } else {
                        forward
                    };
                    let dodge = matches!(e.mode(), Mode::Dodge);
                    let speed = if dodge {
                        (std::f32::consts::PI * e.progress()).sin()
                    } else {
                        0.64
                    };
                    let centre = vec2(x, e.y + e.height() * 0.5);
                    for side in [-1., 1.] {
                        let trail = centre - direction * (13. + 3. * speed + side)
                            + direction.perp() * (3.6 * side);
                        let size = vec2(4. + 8. * speed + 2. * side, 1.8);
                        self.turned(art, prop::DISC, trail, size, direction.to_angle())
                            .color = accent.with_alpha(0.3 + 0.55 * speed);
                    }
                    if flight {
                        lean = -e.facing * speed * if dodge { 0.26 } else { 0.16 };
                        tile = clip.frame(tick.wrapping_mul(2));
                    }
                    squash = -0.08 * speed;
                }
                Mode::Recover => squash = 0.13 * (1. - e.progress()).powi(2),
                Mode::Patrol | Mode::Return => {}
            }
        }
        // Anchor the vertical stretch at the feet. Banking pivots about
        // the creature's body, low in the transparent 40-unit frame.
        let scale = vec2(1. + squash * 0.6, 1. - squash);
        let at = vec2(x, e.y + 18.7 * scale.y);
        let sprite = if lean == 0. {
            self.image(art, tile, at, scale * 40.)
        } else {
            let (sin, cos) = lean.sin_cos();
            let arm = (18.7 - e.height() * 0.5) * scale.y;
            self.turned(
                art,
                tile,
                at + vec2(-sin, cos - 1.) * arm,
                scale * 40.,
                lean,
            )
        };
        sprite.flip_x = e.facing < 0.;
    }

    // Pull the caption panel colours off the screen in two short arcs.
    // The centre stays visible and the HUD always paints above the wipe.
    fn open_curtain(&mut self, art: &Art, left: f32) {
        let height = 99. * left * left;
        for (edge, sign) in [(0., 1.), (270., -1.)] {
            let lip = edge + height * sign;
            self.rect(
                vec2(0., lip.min(edge)),
                vec2(480., height),
                Color::srgba(0.13, 0.074, 0.196, left),
            );
            self.rect(vec2(0., lip), vec2(480., left * 2.), MINT.with_alpha(left));
            for i in 0..7 {
                let x = 24. + 72. * i as f32;
                let size = (9. + 5. * (i % 2) as f32) * left;
                self.turned(
                    art,
                    prop::SPARK,
                    vec2(x, lip),
                    Vec2::splat(size),
                    sign * left * 1.5,
                );
            }
        }
    }

    fn room(&mut self, art: &Art, s: &Session) {
        let g = &s.game;
        let room = &g.room;
        let scroll = s.scroll;
        self.background(art, s);
        // Only the particles on the painted wall stay in the viewport.
        let first = self.pictures.len();
        self.visitors(art, s);
        self.fixtures(art, s);
        for route in &room.routes {
            let at = route.entry;
            if crate::effects::visible(at.x - scroll, 28.) {
                self.tile(art, prop::TRAIL, at.x - scroll + 12., at.y + 11.5, 23., 23.);
            }
            let c = route.checkpoint;
            if crate::effects::visible(c.x - scroll, 56.) {
                let live = g.checkpoint() == Some(c);
                if live {
                    let pulse = 0.52 + 0.14 * (g.tick as f32 * 0.09).sin();
                    self.tile(art, prop::GLOW, c.x - scroll - 27., c.y + 17., 46., 46.)
                        .color = MINT.with_alpha(pulse);
                }
                self.tile(
                    art,
                    if live { prop::CHECKPOINT } else { prop::FURLED },
                    c.x - scroll - 27.,
                    c.y + 14.,
                    28.,
                    28.,
                );
            }
        }

        if g.buddy || room.buddy.is_some() {
            let buddy = s.buddy;
            let mut centre = buddy.centre - vec2(scroll, 0.);
            centre.y = centre.y.min(s.lift + 209.);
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
            self.floor_shadow(art, room, g.tick, vec2(e.x, e.y), scroll, 21.);
            self.enemy(art, e, x, g.tick, s.lift);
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
        self.person(art, s, s.leader_for_display(), true);
        self.spells(art, s);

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
        for (_, transform) in &mut self.pictures[first..] {
            transform.translation.y -= s.lift;
        }
    }

    fn person(&mut self, art: &Art, s: &Session, p: Player, leader: bool) {
        let g = &s.game;
        let actor = if leader { g.active } else { g.active ^ 1 };
        let x = p.x - s.scroll;
        let size = crate::animation::actor_size(leader);
        self.floor_shadow(art, &g.room, g.tick, vec2(p.x, p.y), s.scroll, 19.);
        let height = size
            * if p.crouching || (leader && p.slamming) {
                0.69
            } else {
                1.
            };
        let width = if p.crouching && p.slide_ticks == 0 {
            crate::animation::low_width(leader)
        } else {
            size
        };
        let animator = s.animation[usize::from(!leader)];
        // A delayed companion never attacks. Read age from the saved swing so
        // a fresh tap or a mid-swing Continue selects exactly the right cel.
        let swing = p.swing.filter(|_| leader);
        let (tile, flip) = if let Some(swing) = swing {
            let motion = match swing.direction {
                Direction::Forward => actor::SWING,
                Direction::Up => actor::SWING_UP,
                Direction::Down => actor::SWING_DOWN,
            };
            (motion[actor].once(swing.age.into()), swing.facing < 0.)
        } else {
            (animator.frame(actor), animator.facing_left(p))
        };
        let [ax, ay] = ANCHORS[tile.page];
        let at = vec2(
            x + width * if flip { ax - 0.5 } else { 0.5 - ax },
            p.y + height * (ay - 0.5),
        );
        let sprite = self.image(art, tile, at, vec2(width, height));
        sprite.flip_x = flip;
        if !leader {
            sprite.color = Color::srgb(0.92, 0.89, 0.99);
            return;
        }
        if p.hurt > 0 && p.hurt % 10 < 5 {
            sprite.color = Color::srgba(1., 0.77, 0.77, 0.62);
        }
        if let Some(swing) = swing {
            use std::f32::consts::FRAC_PI_2;
            let (cx, cy) = p.strike_center().unwrap();
            let arc = [melee::EMBER, melee::PETAL][actor];
            let turn = match swing.direction {
                Direction::Forward => 0.,
                Direction::Up => FRAC_PI_2,
                Direction::Down => -FRAC_PI_2,
            };
            self.turned(
                art,
                arc.once(swing.age.into()),
                vec2(cx - s.scroll, cy),
                Vec2::splat(40.),
                turn * swing.facing,
            )
            .flip_x = flip;
            if swing.direction == Direction::Up {
                return;
            }
        }
        self.tile(
            art,
            prop::MARKER,
            x,
            // Keep the pointer clear of the spark when walking or sliding below it.
            p.y + 42. + (g.tick as f32 * 0.09).sin(),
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
    windows: Query<&Window>,
    (mut pictures, mut captions): (PicturePool, CaptionPool),
) {
    frame.display_scale = windows.single().ok().map(Window::scale_factor);
    if !session.menu.title_scene() {
        frame.room(&art, &session);
        let curtain = session.menu.intro.curtain();
        if curtain > 0. {
            frame.open_curtain(&art, curtain);
        }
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
    for (mut image, _, mut visibility) in pool {
        // Hidden cards must release old scenery on a stage change.
        image.image = Handle::default();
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
    for (mut text, _, _, _, mut visibility) in pool {
        // Text2d lays out even hidden labels on a DPI change. Don't rasterize
        // stale strings in the pool at the previous monitor's font sizes.
        if !text.0.is_empty() {
            text.0.clear();
        }
        visibility.set_if_neq(Visibility::Hidden);
    }
}

#[test]
fn labels_keep_logical_size_and_bound_the_glyph_cache_across_scales() {
    let mut frame = Frame::default();
    for scale in [None, Some(1.), Some(1.25), Some(2.), Some(3.)] {
        frame.display_scale = scale;
        for (size, physical) in [(9.5, 48.), (18., 112.), (52., 208.)] {
            frame.text("Flatspell", 10., 10., size, Color::WHITE);
            let label = frame.labels.pop().unwrap();
            assert!((label.font_px * scale.unwrap_or(1.) - physical).abs() < 0.001);
            assert!((label.font_px * label.transform.scale.y - size).abs() < 0.001);
        }
    }
}

#[test]
fn warning_ink_clears_the_enemy_and_hud_throughout_the_pop() {
    use crate::{atlas::SHEETS, stage::Detail};

    let art = Art {
        detail: Detail::Lite,
        font: default(),
        sheets: vec![default(); SHEETS.len()],
        previews: vec![],
    };
    let mut frame = Frame::default();
    for (feet, camera, rise) in [
        (36., 0., 22.),
        (188., 0., 23.),
        (203., 0., 30.),
        (200., 170., 30.),
        (311., 110., 23.),
    ] {
        let offset = alert_offset(feet, camera, rise);
        for tick in 0..=24 {
            frame.warning(&art, vec2(120., feet), offset, -1., MINT, tick as f32 / 24.);
            // Only the soft halo can touch the silhouette.
            assert!(frame.pictures.len() > 1);
            for (sprite, pose) in frame.pictures.drain(..).skip(1) {
                let y = pose.translation.y;
                let radius = sprite.custom_size.unwrap().length() * 0.5;
                assert!(y + radius - camera < 231.);
                assert!(y - radius - camera > 26.);
                assert!(y + radius < feet || y - radius > feet + rise - 6.);
            }
        }
    }
}

#[test]
fn every_ground_clip_projects_onto_its_support_in_full_and_lite() {
    use crate::{
        atlas::{SHEETS, ambient},
        stage::Detail,
    };
    use flatspell::visitors::Kind;

    for detail in [Detail::Full, Detail::Lite] {
        let art = Art {
            detail,
            font: default(),
            sheets: vec![default(); SHEETS.len()],
            previews: vec![],
        };
        let mut s = Session::default();
        for room in 0..flatspell::ROOM_COUNT {
            s.game = flatspell::Game::practice(room).unwrap();
            s.reset_view();
            let batch = std::mem::take(&mut s.visitors);
            for v in batch.actors {
                let clip = match v.kind {
                    Kind::Page => ambient::PAGE,
                    Kind::Sprout => ambient::SPROUT,
                    Kind::Sprig => ambient::SPRIG,
                    Kind::Duck => ambient::DUCK,
                    _ => continue,
                };
                s.visitors.actors.clear();
                s.visitors.actors.push(v);
                for age in 0..clip.duration {
                    s.game.tick = 1200 + age;
                    s.scroll = (v.x - 85.75 - age as f32 * 0.25)
                        .clamp(0., s.game.room.width - crate::WIDTH);
                    let mut frame = Frame::default();
                    frame.visitors(&art, &s);
                    let region = clip.frame(v.at(s.game.tick).unwrap().clock);
                    let (sprite, pose) = &frame.pictures[1]; // shadow first
                    let crop = sprite.rect.unwrap();
                    assert_eq!(crop, region.crop(detail.scale()));
                    let y = (region.rect[1] as f32 + region.rect[3] as f32 * 60. / 64.)
                        * detail.scale();
                    let offset = (y - crop.center().y) / crop.height();
                    let contact = pose.translation.y - offset * sprite.custom_size.unwrap().y;
                    assert!((contact - v.base).abs() < 0.001, "{detail:?} {v:?} {age}");
                    assert!((pose.translation.x + s.scroll - v.x).abs() < 0.001);
                }
            }
        }
    }
}
