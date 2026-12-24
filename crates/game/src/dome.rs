//! The sky behind everything: pale at the horizon and deeper overhead.
//!
//! Over Yaoundé or Douala the air is damp and full of dust, so the sky just above the roofs is
//! nearly white, and what stands far away fades into it.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::{
    mirror::{Eye, not_mirrored},
    sky::StreetLight,
};

/// From the player to the dome, in metres: beyond every cloud, and nearer than the camera's limit.
const RADIUS: f32 = 900.0;

/// How high each ring of corners stands, in degrees, and how much of the colour of the horizon it
/// has. The lowest ring is under the edge of the ground.
const RINGS: [(f32, f32); 7] =
    [(-12.0, 1.0), (0.0, 1.0), (4.0, 0.82), (10.0, 0.5), (20.0, 0.2), (35.0, 0.0), (90.0, 0.0)];
const AROUND: u32 = 24;

#[derive(Component)]
pub(crate) struct Dome;

pub(crate) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = StandardMaterial { unlit: true, fog_enabled: false, ..default() };
    commands.spawn((
        Name::new("Sky"),
        Dome,
        Mesh3d(meshes.add(shape())),
        MeshMaterial3d(materials.add(material)),
        NotShadowCaster,
        NotShadowReceiver,
        // The water has a sky of its own, see `street_water.wesl`.
        not_mirrored(),
    ));
}

/// The dome follows the player, and takes the colours of the hour and the weather.
pub(crate) fn color(
    light: Res<StreetLight>,
    camera: Single<&Transform, (Eye, Without<Dome>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut domes: Query<(&Mesh3d, &mut Transform), With<Dome>>,
) {
    for (mesh, mut place) in &mut domes {
        place.translation = camera.translation;
        if light.is_changed()
            && let Some(mut mesh) = meshes.get_mut(&mesh.0)
        {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors(&light));
        }
    }
}

fn colors(light: &StreetLight) -> Vec<[f32; 4]> {
    let ring = |(_, share): (f32, f32)| light.sky.mix(&light.horizon, share).to_f32_array();
    RINGS.into_iter().flat_map(|at| [ring(at); AROUND as usize]).collect()
}

fn shape() -> Mesh {
    let corners: Vec<Vec3> = RINGS
        .iter()
        .flat_map(|(up, _)| {
            (0..AROUND).map(move |step| {
                let turn = Quat::from_rotation_y(TAU * step as f32 / AROUND as f32);
                turn * Quat::from_rotation_x(up.to_radians()) * Vec3::NEG_Z * RADIUS
            })
        })
        .collect();
    let faces = (0..RINGS.len() as u32 - 1).flat_map(|ring| {
        (0..AROUND).flat_map(move |step| {
            let next = (step + 1) % AROUND;
            let [a, b] = [step, next].map(|step| ring * AROUND + step);
            let [c, d] = [a, b].map(|corner| corner + AROUND);
            [a, c, b, b, c, d]
        })
    });
    let normals: Vec<Vec3> = corners.iter().map(|corner| -corner.normalize()).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_indices(Indices::U32(faces.collect()))
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_player_sees_the_inside_of_the_dome() {
        for triangle in shape().triangles().unwrap() {
            let [a, b, c] = triangle.vertices;
            let faces = (b - a).cross(c - a);
            // The last ring is one point, so half of its triangles have no size.
            assert!(faces.length() < 1.0 || faces.dot(a) < 0.0, "{triangle:?}");
        }
    }

    #[test]
    fn the_camera_sees_as_far_as_the_dome() {
        assert!(RADIUS < 0.95 * PerspectiveProjection::default().far);
    }
}
