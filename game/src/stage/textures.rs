//! Stream all panoramas, including each room's first panel. Visible practice
//! cards and opening shots reuse the same texture as the illustrated wall.
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureDimension, TextureFormat},
        renderer::RenderDevice,
    },
};

use super::{Art, PARALLAX};
use crate::{
    Session, WIDTH,
    atlas::{MAX_EDGE, Panel, QUALITY},
    menu::Page,
    opening::Shot,
};
use flatspell::{Location, ROOM_KEYS};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Detail {
    Full,
    Lite,
}

fn preference() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::prelude::*;
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(catch, js_name = flatspellQuality)]
            fn requested() -> Result<String, JsValue>;
        }
        requested().unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("FLATSPELL_QUALITY").unwrap_or_default()
    }
}

impl Detail {
    fn select(request: &str, limit: u32) -> Self {
        let lite = match request {
            "lite" => true,
            "full" => false,
            _ => QUALITY == "lite",
        };
        if lite || limit < MAX_EDGE {
            Self::Lite
        } else {
            Self::Full
        }
    }

    pub fn detect(device: &RenderDevice) -> Self {
        let limit = device.limits().max_texture_dimension_2d;
        let profile = Self::select(&preference(), limit);
        info!("FLATSPELL quality={profile:?} max_dimension={limit} atlas_max={MAX_EDGE}");
        profile
    }

    pub fn scale(self) -> f32 {
        match self {
            Self::Full => 1.,
            Self::Lite => 0.5,
        }
    }

    pub fn image(self, bytes: &[u8]) -> Image {
        let mut image = Image::from_buffer(
            bytes,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::linear(),
            RenderAssetUsages::RENDER_WORLD,
        )
        .expect("embedded game art");
        debug_assert_eq!(
            image.texture_descriptor.format,
            TextureFormat::Rgba8UnormSrgb
        );
        if self == Self::Lite {
            let [width, height] = image.size().to_array();
            let data = image.data.as_mut().unwrap();
            halve(data, width as usize);
            image.texture_descriptor.size.width = width / 2;
            image.texture_descriptor.size.height = height / 2;
        }
        image
    }
}

// Average a 2×2 block in place. Weight colour by coverage or a transparent
// neighbour would leave a dark fringe around pale sprites.
// All scenery and most of a cel are either opaque or clear. Handle those
// blocks without alpha multiplications or division by variable coverage.
fn halve(data: &mut Vec<u8>, width: usize) {
    let pitch = width * 4;
    let mut next = 0;
    let pixels = data.as_mut_slice();
    for row in (0..pixels.len()).step_by(2 * pitch) {
        let mut i = row;
        while i < row + pitch {
            let j = i + pitch;
            let a = u32::from(pixels[i + 3]);
            let b = u32::from(pixels[i + 7]);
            let c = u32::from(pixels[j + 3]);
            let d = u32::from(pixels[j + 7]);
            let sum = a + b + c + d;
            if sum == 0 {
                pixels[next..next + 4].fill(0);
            } else {
                for channel in 0..3 {
                    let top = i + channel;
                    let bottom = j + channel;
                    let tl = u32::from(pixels[top]);
                    let tr = u32::from(pixels[top + 4]);
                    let bl = u32::from(pixels[bottom]);
                    let br = u32::from(pixels[bottom + 4]);
                    let value = if sum == 4 * 255 {
                        (tl + tr + bl + br + 2) / 4
                    } else {
                        (tl * a + tr * b + bl * c + br * d + sum / 2) / sum
                    };
                    pixels[next + channel] = value as u8;
                }
                pixels[next + 3] = ((sum + 2) / 4) as u8;
            }
            next += 4;
            i += 8;
        }
    }
    data.truncate(next);
}

#[derive(Default)]
struct Assembling {
    index: usize,
    pixels: Vec<u8>,
}

impl Assembling {
    fn new() -> Self {
        Self::default()
    }

    // Join before upload. Filtering at a storage boundary samples the same
    // neighbours as a single, unsplit rendering of the original SVG.
    fn append(&mut self, detail: Detail, strips: Panel) -> Option<Image> {
        let piece = detail.image(strips[self.index]);
        let width = piece.width() * strips.len() as u32;
        let height = piece.height();
        let pitch = piece.width() as usize * 4;
        let line = width as usize * 4;
        if self.index == 0 {
            self.pixels.resize(line * height as usize, 0);
        }
        for (y, row) in piece.data.as_ref().unwrap().chunks_exact(pitch).enumerate() {
            let start = y * line + self.index * pitch;
            self.pixels[start..start + pitch].copy_from_slice(row);
        }
        self.index += 1;
        if self.index < strips.len() {
            return None;
        }
        let mut image = Image::new(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            std::mem::take(&mut self.pixels),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::linear();
        self.index = 0;
        Some(image)
    }
}

#[derive(Component)]
pub struct Scenery {
    room: usize,
    first: bool,
    centre: f32,
    span: f32,
    strips: Panel,
    pending: Assembling,
}

impl Scenery {
    pub fn new(room: usize, number: usize, centre: f32, span: f32, strips: Panel) -> Self {
        Self {
            room,
            first: number == 0,
            centre,
            span,
            strips,
            pending: Assembling::new(),
        }
    }

    // Signed distance to the nearest screen edge, including parallax.
    fn distance(&self, scroll: f32) -> f32 {
        (self.centre - (scroll * (1. - PARALLAX) + WIDTH * 0.5)).abs() - (self.span + WIDTH) * 0.5
    }

    // A title always looks at the beginning of the Bedroom, even if the
    // last played camera stopped far down another room. A picker over a
    // paused game still needs the real scene behind the selected cards.
    fn gap(&self, session: &Session) -> f32 {
        if self.first {
            match session.menu.page {
                Some(Page::Rooms) if Location::at(self.room).stage == session.menu.stage => {
                    return 0.;
                }
                Some(Page::Intro) if ROOM_KEYS[self.room] == "Kitchen" => {
                    // Warm the thought bubble one strip per frame. Advancing
                    // rapidly still completes it in time for the actual shot.
                    return if session.menu.intro.current().shot == Shot::Kitchen {
                        0.
                    } else {
                        WIDTH * 0.25
                    };
                }
                _ => {}
            }
        }
        let (room, scroll) = if session.menu.title_scene() {
            (0, 0.)
        } else {
            (session.game.room_index, session.scroll)
        };
        if self.room == room {
            self.distance(scroll)
        } else {
            f32::INFINITY
        }
    }
}

pub fn stream(
    session: Res<Session>,
    mut art: ResMut<Art>,
    mut scenery: Query<(&mut Scenery, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    for (mut panel, material) in &mut scenery {
        let loaded = materials
            .get(material.id())
            .unwrap()
            .base_color_texture
            .is_some();
        let gap = panel.gap(&session);
        // Different load and eviction distances prevent thrashing on turns.
        if gap > WIDTH * 0.75 {
            if loaded {
                materials.get_mut(material.id()).unwrap().base_color_texture = None;
                if panel.first {
                    let (_, texture, size) = &mut art.previews[panel.room];
                    *texture = Handle::default();
                    *size = Vec2::ZERO;
                }
            }
            if panel.pending.index > 0 {
                panel.pending = Assembling::new();
            }
            continue;
        }
        if loaded || gap > WIDTH * 0.5 {
            continue;
        }
        // Prefetch one strip per render. A distant save can arrive in the
        // middle of a panel, in which case finish it on this frame.
        let strips = panel.strips;
        loop {
            if let Some(image) = panel.pending.append(art.detail, strips) {
                let size = image.size_f32();
                let texture = images.add(image);
                if panel.first {
                    let (_, preview, dimensions) = &mut art.previews[panel.room];
                    *preview = texture.clone();
                    *dimensions = size;
                }
                materials.get_mut(material.id()).unwrap().base_color_texture = Some(texture);
                break;
            }
            if gap > 1. {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::ROOMS;
    #[test]
    fn limits_override_explicit_full_quality() {
        assert_eq!(Detail::select("full", MAX_EDGE - 1), Detail::Lite);
        assert_eq!(Detail::select("full", MAX_EDGE), Detail::Full);
        assert_eq!(Detail::select("lite", 16384), Detail::Lite);
    }
    #[test]
    fn half_size_respects_alpha_and_gutters() {
        let mut pixels = [
            255, 248, 230, 255, 0, 0, 0, 0, 30, 100, 0, 255, 10, 80, 0, 255, 0, 0, 0, 0, 0, 0, 0,
            0, 20, 90, 0, 255, 20, 90, 0, 255,
        ]
        .to_vec();
        halve(&mut pixels, 4);
        assert_eq!(pixels, [255, 248, 230, 64, 20, 90, 0, 255]);
    }
    #[test]
    fn streamed_panel_retains_both_sides_of_every_strip_boundary() {
        let strips = ROOMS[0][0];
        for detail in [Detail::Full, Detail::Lite] {
            let mut joining = Assembling::new();
            for _ in 1..strips.len() {
                assert!(joining.append(detail, strips).is_none());
            }
            let image = joining.append(detail, strips).unwrap();
            assert_eq!(joining.index, 0);
            assert!(joining.pixels.is_empty());
            let row = image.width() as usize * 4;
            let pixels = image.data.as_ref().unwrap();
            for (column, encoded) in strips.iter().enumerate() {
                let part = detail.image(encoded);
                assert_eq!(part.height(), image.height());
                let pitch = part.width() as usize * 4;
                assert_eq!(pitch * strips.len(), row);
                for (y, source) in part.data.unwrap().chunks_exact(pitch).enumerate() {
                    let start = row * y + pitch * column;
                    assert!(
                        pixels[start..start + pitch] == *source,
                        "strip {column} row {y}"
                    );
                }
            }
        }
    }

    #[test]
    fn title_intro_and_pickers_do_not_pin_other_stages() {
        let first = (0..ROOMS.len())
            .map(|i| Scenery::new(i, 0, 440., 960., ROOMS[i][0]))
            .collect::<Vec<_>>();
        let mut s = Session::default();
        s.scroll = 3000.;
        s.menu.open(Page::Title);
        assert!(first[0].gap(&s) <= 0.);
        assert!(first[1..].iter().all(|p| p.gap(&s).is_infinite()));

        s.menu.open(Page::Intro);
        let kitchen = ROOM_KEYS.iter().position(|&key| key == "Kitchen").unwrap();
        s.menu.intro.beat = crate::opening::script()
            .beats
            .iter()
            .position(|b| b.shot == Shot::Kitchen)
            .unwrap();
        assert!(first[kitchen].gap(&s) <= 0.);

        s.menu.open(Page::Rooms);
        for stage in 0..flatspell::STAGE_NAMES.len() {
            s.menu.stage = stage;
            for panel in &first {
                let visible = panel.room == 0 || Location::at(panel.room).stage == stage;
                assert_eq!(panel.gap(&s) <= 0., visible);
            }
        }
    }

    #[test]
    fn leaving_the_first_panel_releases_both_texture_handles() {
        let mut materials = Assets::<StandardMaterial>::default();
        let wall = materials.add(StandardMaterial::default());
        let mut app = App::new();
        app.insert_resource(materials)
            .insert_resource(Assets::<Image>::default())
            .insert_resource(Session::default())
            .insert_resource(Art {
                detail: Detail::Lite,
                previews: vec![("Bedroom".into(), default(), Vec2::ZERO)],
                sheets: vec![],
                font: default(),
            })
            .add_systems(Update, stream);
        // One real strip is enough to exercise the upload and both owners.
        app.world_mut().spawn((
            Scenery::new(0, 0, 440., 960., &ROOMS[0][0][..1]),
            MeshMaterial3d(wall.clone()),
        ));
        app.update();
        let texture = |app: &App| {
            app.world()
                .resource::<Assets<StandardMaterial>>()
                .get(wall.id())
                .unwrap()
                .base_color_texture
                .as_ref()
                .map(Handle::id)
        };
        let preview = |app: &App| app.world().resource::<Art>().previews[0].1.id();
        assert_eq!(texture(&app), Some(preview(&app)));
        app.world_mut().resource_mut::<Session>().scroll = 2100.;
        app.update();
        assert_eq!(texture(&app), None);
        assert_eq!(preview(&app), Handle::<Image>::default().id());
    }

    #[test]
    fn prefetch_begins_before_the_panel_reaches_the_view() {
        let panel = Scenery::new(0, 1, 1440., 960., ROOMS[0][1]);
        assert!(panel.distance(0.) > WIDTH * 0.5);
        assert!(panel.distance(360.) > 0. && panel.distance(360.) < WIDTH * 0.5);
        assert!(panel.distance(760.) < 0.);
    }
}
