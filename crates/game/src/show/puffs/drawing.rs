//! Draws every puff in one mesh.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::pool::{Puff, Puffs};
use crate::{mirror::Eye, redraw::Redraw, sky::StreetLight, travel::Stays};

/// Side of the picture of one puff, in pixels. There are two side by side: a round drop and a cloud.
const PICTURE: u32 = 64;
/// The lumps of the cloud: where each one is and how wide, as shares of the half side.
const LUMPS: [(Vec2, f32); 7] = [
    (Vec2::new(-0.05, 0.05), 0.55),
    (Vec2::new(0.38, 0.2), 0.42),
    (Vec2::new(-0.4, 0.25), 0.4),
    (Vec2::new(0.1, -0.42), 0.4),
    (Vec2::new(-0.35, -0.3), 0.34),
    (Vec2::new(0.45, -0.25), 0.3),
    (Vec2::new(0.05, 0.52), 0.34),
];
/// What gets this wide is a cloud, in metres.
const CLOUD: f32 = 0.4;

/// Half the width of a cloud, and how far from the camera it shows in full, in metres.
const LARGE: f32 = 0.25;
const CLEAR: f32 = 5.0;

/// What gets this wide hangs over the ground for a while, in metres. The water of a wheel is smaller and gone
/// at once.
const HANGS: f32 = 1.0;
/// The lowest corners of such a cloud lie this high over the ground, in metres: the road is not quite flat.
const OVER: f32 = 0.06;

/// The longest streak of a flying drop, in metres. A fast bike would draw lines, not drops.
const LONGEST: f32 = 0.3;

/// The one mesh that shows every puff.
#[derive(Component)]
#[require(Stays)]
pub(super) struct Drawn;

pub(super) fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = StandardMaterial {
        base_color_texture: Some(images.add(picture())),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    };
    commands.spawn((
        Name::new("Puffs"),
        Drawn,
        // A mesh with nothing in it makes the engine warn, so a hidden square waits for the first puff.
        Mesh3d(meshes.add(Rectangle::default())),
        MeshMaterial3d(materials.add(material)),
        NotShadowCaster,
        NoFrustumCulling,
        Visibility::Hidden,
    ));
}

/// How much shows here of a spot that fades towards its edge, from 0 to 1.
fn spot(from_middle: f32) -> f32 {
    let share = 1.0 - from_middle.min(1.0);
    share * share * (3.0 - 2.0 * share)
}

/// A white drop, and a white cloud without a round edge.
fn picture() -> Image {
    let middle = (PICTURE as f32 - 1.0) / 2.0;
    let pixels = (0..2 * PICTURE * PICTURE).flat_map(|pixel| {
        let (x, y) = (pixel % (2 * PICTURE), pixel / (2 * PICTURE));
        let at = Vec2::new((x % PICTURE) as f32, y as f32) / middle - 1.0;
        let shows = if x < PICTURE {
            spot(at.length())
        } else {
            let holes: f32 = LUMPS
                .iter()
                .map(|&(lump, wide)| 1.0 - 0.6 * spot(at.distance(lump) / wide))
                .product();
            (1.0 - holes) * (4.0 * (1.0 - at.length())).clamp(0.0, 1.0)
        };
        [255, 255, 255, (shows * 255.0) as u8]
    });
    let size = Extent3d { width: 2 * PICTURE, height: PICTURE, depth_or_array_layers: 1 };
    let format = TextureFormat::Rgba8UnormSrgb;
    let usage = RenderAssetUsages::RENDER_WORLD;
    Image::new(size, TextureDimension::D2, pixels.collect(), format, usage)
}

/// How much of a puff shows, from 0 to 1. A cloud that reaches the camera would cover the whole
/// picture, and a phone would paint it many times over.
fn clear_of(camera: Vec3, puff: Vec3, half: f32) -> f32 {
    if half < LARGE {
        return 1.0;
    }
    ((camera.distance(puff) - half) / CLEAR).clamp(0.0, 1.0)
}

/// The ground would cut the lower part of a cloud off along a straight line. So a corner under the ground comes
/// towards the camera until it lies on it. The camera sees it at the same place.
fn on_the_ground(corner: Vec3, ground: f32, camera: Vec3) -> Vec3 {
    let (stands, lies) = (camera.y - ground - OVER, camera.y - corner.y);
    if stands <= 0.0 || lies <= stands { corner } else { camera.lerp(corner, stands / lies) }
}

/// A square that faces the camera for each puff.
pub(super) fn mesh_of(puffs: &[Puff], camera: &Transform, light: Vec3) -> Mesh {
    let (right, up) = (*camera.right(), *camera.up());
    let corners = puffs.len() * 4;
    let mut positions = Vec::with_capacity(corners);
    let mut colors = Vec::with_capacity(corners);
    let mut uvs = Vec::with_capacity(corners);
    let mut indices = Vec::with_capacity(puffs.len() * 6);
    for puff in puffs {
        let half = puff.width_now() / 2.0;
        let clear = clear_of(camera.translation, puff.at, half);
        if clear == 0.0 {
            continue;
        }
        let alpha = puff.alpha_now() * clear;
        let color = puff.color.to_linear().to_vec3() * light;
        let first = positions.len() as u16;
        // A streak lies along the flight as the camera sees it.
        let flight = (puff.velocity * puff.streak).clamp_length_max(LONGEST) / 2.0;
        let (over, along) = (flight.dot(right), flight.dot(up));
        let long = over.hypot(along);
        let is_cloud = puff.is_wide(CLOUD);
        let (sin, cos) = if long > 0.001 {
            (over / long, along / long)
        } else if is_cloud {
            // Each cloud is turned its own way, or one would see the same one many times.
            (puff.life * 97.0).sin_cos()
        } else {
            (0.0, 1.0)
        };
        let (thick, tall) = (right * cos - up * sin, right * sin + up * cos);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let corner = puff.at + thick * x * half + tall * y * (half + long);
            positions.push(if puff.is_wide(HANGS) {
                on_the_ground(corner, puff.ground, camera.translation)
            } else {
                corner
            });
            colors.push(color.extend(alpha).to_array());
            uvs.push([(x + 1.0) / 4.0 + if is_cloud { 0.5 } else { 0.0 }, (1.0 - y) / 2.0]);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; positions.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U16(indices))
}

pub(super) fn draw(
    puffs: Res<Puffs>,
    light: Res<StreetLight>,
    camera: Single<&Transform, Eye>,
    mut redraw: Redraw,
    drawn: Single<(&Mesh3d, &mut Visibility), With<Drawn>>,
) {
    let (mesh, mut visibility) = drawn.into_inner();
    // Nothing lights them, so they take the light of the street from here.
    let next = mesh_of(&puffs.alive, &camera, light.level());
    // None is alive, or the only clouds are at the camera.
    if next.count_vertices() == 0 {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    redraw.put(mesh, next);
}
