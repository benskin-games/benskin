//! Draws every puff in one mesh.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::{
    pool::{Puff, Puffs},
    wave::Wave,
};
use crate::{ground::Shape, mirror::Eye, sky::StreetLight};

/// Width and height of the picture of one puff, in pixels.
const PICTURE: u32 = 32;

/// The one mesh that shows every puff.
#[derive(Component)]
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

/// A white spot that fades towards its edge.
fn picture() -> Image {
    let middle = (PICTURE as f32 - 1.0) / 2.0;
    let pixels = (0..PICTURE * PICTURE).flat_map(|pixel| {
        let at = Vec2::new((pixel % PICTURE) as f32, (pixel / PICTURE) as f32);
        let share = 1.0 - (at.distance(Vec2::splat(middle)) / middle).min(1.0);
        [255, 255, 255, (share * share * (3.0 - 2.0 * share) * 255.0) as u8]
    });
    let size = Extent3d { width: PICTURE, height: PICTURE, depth_or_array_layers: 1 };
    let format = TextureFormat::Rgba8UnormSrgb;
    let usage = RenderAssetUsages::RENDER_WORLD;
    Image::new(size, TextureDimension::D2, pixels.collect(), format, usage)
}

/// The waves over the ground, and a square that faces the camera for each puff.
pub(super) fn mesh_of(
    puffs: &[Puff],
    waves: &[Wave],
    height: impl Fn(Vec2) -> f32,
    camera: &Transform,
    light: Vec3,
) -> Mesh {
    let (right, up) = (*camera.right(), *camera.up());
    let corners = puffs.len() * 4;
    let mut positions = Vec::with_capacity(corners);
    let mut colors = Vec::with_capacity(corners);
    let mut uvs = Vec::with_capacity(corners);
    let mut indices = Vec::with_capacity(puffs.len() * 6);
    for wave in waves {
        let first = positions.len() as u16;
        let color = wave.color.to_linear().to_vec3() * light;
        for (at, alpha) in wave.corners(&height) {
            positions.push(at);
            colors.push(color.extend(alpha).to_array());
            // The middle of the picture, where it is full.
            uvs.push([0.5, 0.5]);
        }
        indices.extend(Wave::triangles().map(|corner| first + corner));
    }
    for puff in puffs {
        let half = puff.width_now() / 2.0;
        let color = puff.color.to_linear().to_vec3() * light;
        let first = positions.len() as u16;
        // A streak lies along the flight as the camera sees it.
        let flight = puff.velocity * puff.streak / 2.0;
        let (over, along) = (flight.dot(right), flight.dot(up));
        let long = over.hypot(along);
        let (sin, cos) = if long > 0.001 { (over / long, along / long) } else { (0.0, 1.0) };
        let (thick, tall) = (right * cos - up * sin, right * sin + up * cos);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            positions.push(puff.at + thick * x * half + tall * y * (half + long));
            colors.push(color.extend(puff.alpha_now()).to_array());
            uvs.push([(x + 1.0) / 2.0, (1.0 - y) / 2.0]);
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
    (light, shape): (Res<StreetLight>, Res<Shape>),
    camera: Single<&Transform, Eye>,
    mut meshes: ResMut<Assets<Mesh>>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<Drawn>>,
) {
    let (mesh, mut visibility) = drawn.into_inner();
    if puffs.alive.is_empty() && puffs.waves.is_empty() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    // Nothing lights them, so they take the light of the street from here.
    let next = mesh_of(
        &puffs.alive,
        &puffs.waves,
        |at| shape.0.height(at.x, at.y),
        &camera,
        light.level(),
    );
    // The handle is ours, so the mesh is always there.
    let _ = meshes.insert(mesh.id(), next);
}
