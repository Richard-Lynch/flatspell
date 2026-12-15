//! A tilted orthographic camera looks onto textured 3D furniture. Its front
//! edges project onto the same coordinates as the second camera's sprites.
use bevy::render::renderer::RenderDevice;
use bevy::{
    asset::RenderAssetUsages,
    camera::{ScalingMode, Viewport, visibility::RenderLayers},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    mesh::Indices,
    prelude::*,
    render::render_resource::PrimitiveTopology,
};
use flatspell::{PlatformKind, Room};
mod textures;
use textures::Scenery;
pub use textures::{Detail, stream};

use crate::{
    HEIGHT, Session, WIDTH,
    atlas::{ROOMS, Region, SHEETS, SIZES, prop},
};

// Anchor panel one at the original camera crop. The last viewport still
// shows the landmark in the final panel, even on long maps.
pub const PARALLAX: f32 = 0.065;
const WALL_INSET: f32 = 38.4;
const TILT: f32 = 0.19;
const BACK: f32 = 135.;

#[derive(Resource)]
pub struct Art {
    pub detail: Detail,
    pub sheets: Vec<Handle<Image>>,
    pub previews: Vec<(String, Handle<Image>, Vec2)>,
    pub font: Handle<Font>,
}

#[derive(Component)]
pub struct Part {
    index: usize,
    panel_x: Option<f32>,
}

fn projection(mut lens: OrthographicProjection) -> Projection {
    lens.scaling_mode = ScalingMode::Fixed {
        width: WIDTH,
        height: HEIGHT,
    };
    Projection::Orthographic(lens)
}

fn camera_at(scroll: f32, lift: f32) -> Transform {
    let rotation = Quat::from_rotation_x(-TILT);
    let centre = vec3(scroll + WIDTH * 0.5, (HEIGHT * 0.5 + lift) / TILT.cos(), 0.);
    Transform::from_translation(centre + rotation * Vec3::Z * 400.).with_rotation(rotation)
}

pub fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    device: Res<RenderDevice>,
    mut fonts: ResMut<Assets<Font>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let detail = Detail::detect(&device);
    let sheets: Vec<_> = SHEETS
        .iter()
        .map(|bytes| images.add(detail.image(bytes)))
        .collect();
    let stage = materials.add(StandardMaterial {
        base_color_texture: Some(sheets[prop::FLOOR.page].clone()),
        unlit: true,
        ..default()
    });
    let mut art = Art {
        detail,
        previews: Vec::new(),
        sheets,
        font: fonts.add(Font::from_bytes(
            include_bytes!("../assets/Fredoka.ttf").to_vec(),
        )),
    };
    commands.spawn((
        Camera3d::default(),
        projection(OrthographicProjection::default_3d()),
        camera_at(0., 0.),
        DebandDither::Disabled,
        Msaa::Off,
        Tonemapping::None,
    ));
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        projection(OrthographicProjection::default_2d()),
        Transform::from_xyz(WIDTH * 0.5, HEIGHT * 0.5, 0.),
        RenderLayers::layer(1),
        Msaa::Off,
        Tonemapping::None,
        #[cfg(feature = "inspector")]
        bevy_inspector_egui::bevy_egui::PrimaryEguiContext,
    ));

    for (index, panels) in ROOMS.iter().enumerate() {
        let room = Room::load(index);
        let span = room.width / panels.len() as f32;
        for (number, bytes) in panels.iter().enumerate() {
            let centre = (number as f32 + 0.5) * span - WALL_INSET;
            let preview = (number == 0).then(|| {
                let picture = detail.panel(bytes);
                let size = picture.size_f32();
                let texture = images.add(picture);
                art.previews
                    .push((room.name.clone(), texture.clone(), size));
                texture
            });
            let wall = materials.add(StandardMaterial {
                base_color_texture: preview,
                unlit: true,
                ..default()
            });
            let mut part = commands.spawn((
                Part {
                    index,
                    panel_x: Some(centre),
                },
                Mesh3d(meshes.add(Rectangle::new(span + 0.15, HEIGHT / TILT.cos()))),
                MeshMaterial3d(wall),
                Transform::from_xyz(
                    centre,
                    (HEIGHT * 0.5 - BACK * TILT.sin()) / TILT.cos(),
                    -BACK,
                ),
                Visibility::Hidden,
            ));
            if number != 0 {
                part.insert(Scenery::new(index, centre, span, bytes));
            }
        }
        commands.spawn((
            Part {
                index,
                panel_x: None,
            },
            Mesh3d(meshes.add(furniture(&room))),
            MeshMaterial3d(stage.clone()),
            Visibility::Hidden,
        ));
    }
    commands.insert_resource(art);
    info!("FLATSPELL ready");
    info!("FLATSPELL room={}", Room::load(0).name);
}

pub fn follow(
    session: Res<Session>,
    mut camera: Single<&mut Transform, (With<Camera3d>, Without<Part>)>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
) {
    let title = session.menu.title_scene();
    let lift = if title { 0. } else { session.lift };
    **camera = camera_at(if title { 0. } else { session.scroll }, lift);
    for (part, mut transform, mut visibility) in &mut parts {
        let show = if title {
            part.index == 0 && part.panel_x.is_some()
        } else {
            part.index == session.game.room_index
        };
        if show {
            *visibility = Visibility::Visible;
            if let Some(x) = part.panel_x {
                // The painted wall fills one viewport at every height.
                transform.translation.y = (HEIGHT * 0.5 + lift - BACK * TILT.sin()) / TILT.cos();
                transform.translation.x = if title {
                    x
                } else {
                    x + session.scroll * PARALLAX
                };
            }
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

/// Physical origin and extent shared by both cameras and menu hit tests.
/// When a bar has an odd pixel left over it goes on the right or bottom.
pub fn viewport(size: UVec2) -> Option<(UVec2, UVec2)> {
    if size.min_element() == 0 {
        return None;
    }
    let logical = vec2(WIDTH, HEIGHT);
    let scale = (size.as_vec2() / logical).min_element();
    let view = (logical * scale).round().as_uvec2().clamp(UVec2::ONE, size);
    Some(((size - view) / 2, view))
}

pub fn fit(window: Single<&Window>, mut cameras: Query<&mut Camera>) {
    let size = window.physical_size();
    let Some((corner, view)) = viewport(size) else {
        return;
    };
    for mut camera in &mut cameras {
        if size == view {
            if camera.viewport.is_some() {
                camera.viewport = None;
            }
            continue;
        }
        // We already fitted a physical viewport for this monitor. Keep
        // Bevy's scale baseline in sync so its camera system won't apply
        // the monitor change a second time during PostUpdate.
        if let Some(info) = &camera.computed.target_info
            && info.scale_factor != window.scale_factor()
        {
            camera.computed.target_info.as_mut().unwrap().scale_factor = window.scale_factor();
        }
        if camera
            .viewport
            .as_ref()
            .is_none_or(|v| v.physical_size != view || v.physical_position != corner)
        {
            camera.viewport = Some(Viewport {
                physical_position: corner,
                physical_size: view,
                ..default()
            });
        }
    }
}

#[derive(Default)]
struct StageMesh {
    points: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    triangles: Vec<u32>,
}

impl StageMesh {
    fn face(&mut self, corners: [Vec3; 4], tile: Region) {
        let n = self.points.len() as u32;
        let normal = (corners[1] - corners[0])
            .cross(corners[3] - corners[0])
            .normalize();
        self.points.extend(corners.map(|v| v.to_array()));
        self.normals.extend([normal.to_array(); 4]);
        let [w, h] = SIZES[tile.page];
        let size = vec2(w as f32, h as f32);
        let bounds = tile.bounds();
        let [left, top] = (bounds.min / size).to_array();
        let [right, bottom] = (bounds.max / size).to_array();
        self.uv
            .extend([[left, bottom], [right, bottom], [right, top], [left, top]]);
        self.triangles.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }

    fn block(&mut self, origin: Vec2, size: Vec2, tile: Region, depth: f32) {
        let bl = vec3(origin.x, origin.y / TILT.cos(), 0.);
        let br = bl + Vec3::X * size.x;
        let tl = bl + Vec3::Y * size.y / TILT.cos();
        let tr = tl + Vec3::X * size.x;
        let back = vec3(depth * 0.20, 0., -depth);
        self.face([bl, br, tr, tl], tile);
        self.face([tl, tr, tr + back, tl + back], prop::TOP);
        self.face([br, br + back, tr + back, tr], prop::SIDE);
    }
}

fn furniture(room: &Room) -> Mesh {
    let mut scene = StageMesh::default();
    let floor = match room.name.as_str() {
        "Bathroom" => prop::MOSAIC,
        "Balcony" => prop::DECK,
        _ => prop::FLOOR,
    };
    let mut x = -96.;
    while x <= room.width {
        scene.block(vec2(x, -2.), vec2(96., room.floor + 2.), floor, 48.);
        x += 96.;
    }
    for p in &room.platforms {
        let tile = match p.kind {
            PlatformKind::Spring | PlatformKind::Planter { .. } => continue,
            PlatformKind::Dish => prop::DISH,
            PlatformKind::Towel => prop::TOWEL,
            PlatformKind::Terracotta => prop::TERRACOTTA,
            PlatformKind::Bamboo => prop::BAMBOO,
            PlatformKind::Books => prop::BOOKS,
            PlatformKind::Bookstep => prop::BOOKSTEP,
            PlatformKind::Stitch => prop::STITCH,
            PlatformKind::Handle => prop::HANDLE,
            PlatformKind::Box => prop::BOX,
            PlatformKind::Cushion => prop::CUSHION,
            PlatformKind::Table => prop::TABLE,
            PlatformKind::Shelf => prop::SHELF,
        };
        if p.kind == PlatformKind::Table {
            for offset in [8., p.w - 15.] {
                scene.block(
                    vec2(p.x + offset, room.floor),
                    vec2(7., p.y - room.floor),
                    prop::SIDE,
                    9.,
                );
            }
        }
        scene.block(
            vec2(p.x, p.y),
            vec2(p.w, p.h),
            tile,
            if p.solid { 28. } else { 19. },
        );
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, scene.points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, scene.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, scene.uv)
    .with_inserted_indices(Indices::U32(scene.triangles))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_between_monitors_fits_the_physical_viewport_once() {
        let mut app = App::new();
        app.add_systems(Update, fit);
        let id = app.world_mut().spawn(Window::default()).id();
        let mut camera = Camera::default();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo::default());
        let lens = app.world_mut().spawn(camera).id();
        for scale in [1., 2., 1.5, 1.] {
            let width = (960. * scale) as u32;
            let mut window = app.world_mut().get_mut::<Window>(id).unwrap();
            window.resolution.set_scale_factor(scale);
            window
                .resolution
                .set_physical_resolution(width, (720. * scale) as u32);
            app.update();
            let camera = app.world().get::<Camera>(lens).unwrap();
            assert_eq!(
                camera.computed.target_info.as_ref().unwrap().scale_factor,
                scale
            );
            let rect = camera.viewport.as_ref().unwrap();
            assert_eq!(rect.physical_size, UVec2::new(width, (540. * scale) as u32));
            assert_eq!(rect.physical_position.y, (90. * scale) as u32);
        }
    }

    #[test]
    fn every_mesh_tile_samples_its_own_atlas_cell() {
        for tile in [
            prop::FLOOR,
            prop::BOOKS,
            prop::BOX,
            prop::CUSHION,
            prop::TABLE,
            prop::SHELF,
            prop::BOOKSTEP,
            prop::STITCH,
            prop::HANDLE,
            prop::TOP,
            prop::SIDE,
        ] {
            let [w, h] = SIZES[tile.page];
            let [x, y, width, height] = tile.rect;
            let mut mesh = StageMesh::default();
            mesh.face([Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y], tile);
            for [u, v] in mesh.uv {
                assert!((x..x + width).contains(&((u * w as f32) as u32)));
                assert!((y..y + height).contains(&((v * h as f32) as u32)));
            }
        }
    }

    #[test]
    fn a_mesh_front_edge_projects_onto_the_collision_top() {
        for index in 0..flatspell::ROOM_COUNT {
            let room = Room::load(index);
            for p in &room.platforms {
                let scroll = (p.x - 150.).max(0.);
                let mut mesh = StageMesh::default();
                mesh.block(vec2(p.x, p.y), vec2(p.w, p.h), prop::BOOKS, 28.);
                let lift = (p.top() - 101.).clamp(0., room.height - HEIGHT);
                let camera = camera_at(scroll, lift);
                let top_left = Vec3::from_array(mesh.points[3]);
                let projected = camera.rotation.inverse() * (top_left - camera.translation);
                assert!((projected.x + WIDTH / 2. - (p.x - scroll)).abs() < 0.001);
                assert!((projected.y + HEIGHT / 2. - (p.top() - lift)).abs() < 0.001);
                assert!(mesh.uv.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
            }
        }
    }
}
