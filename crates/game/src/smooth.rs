//! Lets the light flow over round things that have few triangles, and keeps the edges of boxes sharp.

use std::collections::HashMap;

use bevy::{mesh::Indices, prelude::*};

/// Corners closer than this are the same one, in metres.
const SAME: f32 = 0.0002;

/// The normals of the corners of each triangle. Two triangles that share a corner share its light
/// when they turn less than `most` says away from each other, in radians. At 0, a triangle stays flat.
pub(crate) fn normals(triangles: &[[Vec3; 3]], most: impl Fn(usize) -> f32) -> Vec<[Vec3; 3]> {
    let name = |corner: Vec3| (corner / SAME).round().as_ivec3();
    let faces: Vec<Vec3> =
        triangles.iter().map(|[a, b, c]| (b - a).cross(c - a).normalize_or_zero()).collect();
    let mut around: HashMap<IVec3, Vec<(usize, f32)>> = HashMap::new();
    for (at, corners) in triangles.iter().enumerate().filter(|(at, _)| most(*at) > 0.0) {
        for turn in 0..3 {
            let [here, one, other] = [0, 1, 2].map(|step| corners[(turn + step) % 3]);
            // A wide triangle counts more than the sliver beside it.
            let angle = (one - here).angle_between(other - here);
            if angle.is_finite() {
                around.entry(name(here)).or_default().push((at, angle));
            }
        }
    }
    let smooth = |at: usize, corner: Vec3| {
        let (own, least) = (faces[at], most(at).cos());
        let near = around.get(&name(corner)).into_iter().flatten();
        let near = near.filter(|(other, _)| faces[*other].dot(own) > least);
        near.map(|&(other, angle)| faces[other] * angle).sum::<Vec3>().normalize_or(own)
    };
    triangles
        .iter()
        .enumerate()
        .map(
            |(at, corners)| {
                if most(at) > 0.0 {
                    corners.map(|corner| smooth(at, corner))
                } else {
                    [faces[at]; 3]
                }
            },
        )
        .collect()
}

/// Whether every triangle of this mesh is lit as a flat one.
fn is_faceted(mesh: &Mesh) -> bool {
    let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).and_then(|it| it.as_float3());
    let (Some(normals), Some(order)) = (normals, mesh.indices()) else { return false };
    let order: Vec<usize> = order.iter().collect();
    let (triangles, _) = order.as_chunks::<3>();
    triangles.iter().all(|&[a, b, c]| normals[a] == normals[b] && normals[b] == normals[c])
}

/// Makes the round parts of a faceted mesh round. A mesh that is already smooth stays as it is.
pub(crate) fn round_off(mesh: &mut Mesh, most: f32) {
    if !is_faceted(mesh) {
        return;
    }
    let Ok(triangles) = mesh.triangles() else { return };
    let triangles: Vec<_> = triangles.map(|it| it.vertices).collect();
    let normals = normals(&triangles, |_| most);
    mesh.duplicate_vertices();
    // Bevy reads the triangles of a mesh only through its indices, and what breaks needs them.
    mesh.insert_indices(Indices::U32((0..mesh.count_vertices() as u32).collect()));
    let normals = normals.into_flattened();
    if normals.len() == mesh.count_vertices() {
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    }
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;

    const MOST: f32 = 0.9;

    fn lit(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            return Vec::new();
        };
        normals.iter().copied().map(Vec3::from).collect()
    }

    #[test]
    fn a_box_keeps_its_sharp_edges() {
        let mut mesh = Mesh::from(Cuboid::new(1.0, 2.0, 3.0));
        round_off(&mut mesh, MOST);
        assert_eq!(mesh.triangles().map(Iterator::count).ok(), Some(12));
        assert!(lit(&mesh).iter().all(|normal| normal.abs().max_element() > 0.999));
    }

    #[test]
    fn a_faceted_ball_becomes_round() {
        let mut ball = Sphere::new(2.0).mesh().ico(2).unwrap();
        ball.duplicate_vertices();
        ball.compute_flat_normals();
        let order = (0..ball.count_vertices() as u32).collect();
        ball.insert_indices(bevy::mesh::Indices::U32(order));
        round_off(&mut ball, MOST);
        let corners = ball.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        for (corner, normal) in corners.iter().zip(lit(&ball)) {
            assert!(Vec3::from(*corner).normalize().dot(normal) > 0.99, "{corner:?} {normal}");
        }
    }
}
