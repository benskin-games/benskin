//! A coarse copy of a mesh that keeps its texture. Goods on the ground have hundreds of small parts, and
//! boxes do not look like a heap of leaves. So corners that lie close to each other become one here.

use std::collections::HashMap;

use bevy::{
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

use crate::{finish::ROUND, smooth};

/// The smallest cell in which all corners become one, in metres, and how much larger each next try is.
const CELLS: (f32, f32) = (0.03, 1.2);

/// The same shape with this many triangles at most. Each corner keeps its place in the texture.
pub(super) fn coarser(mesh: &Mesh, most: usize) -> Mesh {
    let places: Vec<Vec2> = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
        Some(VertexAttributeValues::Float32x2(all)) => {
            all.iter().copied().map(Vec2::from).collect()
        }
        _ => return mesh.clone(),
    };
    let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|it| it.as_float3());
    let corners: Vec<Vec3> = corners.unwrap_or_default().iter().copied().map(Vec3::from).collect();
    let order: Vec<usize> =
        mesh.indices().map_or_else(|| (0..corners.len()).collect(), |it| it.iter().collect());
    let (triangles, _) = order.as_chunks::<3>();

    let mut cell = CELLS.0;
    let left = loop {
        let left = joined(&corners, triangles, cell);
        if left.len() <= most {
            break left;
        }
        cell *= CELLS.1;
    };
    let shape: Vec<[Vec3; 3]> = left.iter().map(|it| it.1).collect();
    let normals = smooth::normals(&shape, |_| ROUND);
    let texture = left.iter().flat_map(|it| it.0.map(|corner| places[corner]));
    let order = (0..).take(left.len() * 3).collect();
    Mesh::new(PrimitiveTopology::TriangleList, mesh.asset_usage)
        .with_inserted_indices(Indices::U32(order))
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, texture.collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals.concat())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, shape.concat())
}

/// The triangles that stay when all corners in a cell move to their middle, each with its old corners.
fn joined(corners: &[Vec3], triangles: &[[usize; 3]], cell: f32) -> Vec<([usize; 3], [Vec3; 3])> {
    let name = |corner: usize| (corners[corner] / cell).floor().as_ivec3();
    let mut cells: HashMap<IVec3, (Vec3, f32)> = HashMap::new();
    for (at, corner) in corners.iter().enumerate() {
        let (sum, count) = cells.entry(name(at)).or_default();
        *sum += *corner;
        *count += 1.0;
    }
    let mut left: HashMap<[[i32; 3]; 3], usize> = HashMap::new();
    let mut found = Vec::new();
    for triangle in triangles {
        let [a, b, c] = triangle.map(name);
        if a == b || b == c || c == a {
            continue;
        }
        // Both sides of a leaf are there, and two leaves may fall on the same cells.
        let first = [[a, b, c], [b, c, a], [c, a, b]].map(|it| it.map(|one| one.to_array()));
        let Some(same) = first.into_iter().min() else { continue };
        if left.insert(same, found.len()).is_none() {
            let middles = triangle.map(|corner| {
                let (sum, count) = cells[&name(corner)];
                sum / count
            });
            found.push((*triangle, middles));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coarse_ball_is_as_large_and_has_few_triangles() {
        let ball = Sphere::new(0.5).mesh().ico(8).expect("a ball has a mesh");
        let coarse = coarser(&ball, 300);
        let corners = coarse.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|it| it.as_float3());
        let corners = corners.expect("it has corners");
        assert!((300..=900).contains(&corners.len()), "{}", corners.len());
        let far = corners.iter().map(|it| Vec3::from(*it).length());
        assert!(far.clone().fold(0.0, f32::max) > 0.42);
        assert!(far.fold(f32::MAX, f32::min) > 0.35);
        assert!(coarse.attribute(Mesh::ATTRIBUTE_UV_0).is_some());
    }
}
