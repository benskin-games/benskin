//! A body for who is far away on a light level. The points of the light copy that lie close together
//! become one, so the small triangles between them go. The skeleton, the texture and the clips stay.

use bevy::{
    mesh::{Indices, VertexAttributeValues},
    platform::collections::HashMap,
    prelude::*,
};

/// How many steps of the grid the longest side of a body has. A step is about 6 cm for a person.
const STEPS: f32 = 28.0;
/// The same for a still copy, which is only seen farther away. A step is about 9 cm.
const STEPS_WHEN_STILL: f32 = 20.0;

/// A copy of this mesh with fewer triangles, or `None` when its points cannot be read.
pub(super) fn welded(mesh: &Mesh) -> Option<Mesh> {
    welded_on(mesh, STEPS)
}

/// The same with even fewer, to stand still far away.
pub(super) fn welded_for_a_still(mesh: &Mesh) -> Option<Mesh> {
    welded_on(mesh, STEPS_WHEN_STILL)
}

fn welded_on(mesh: &Mesh, steps: f32) -> Option<Mesh> {
    let points: Vec<Vec3> = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)?
        .as_float3()?
        .iter()
        .map(|&at| at.into())
        .collect();
    let order: Vec<usize> = mesh.indices()?.iter().collect();
    let low = points.iter().copied().reduce(Vec3::min)?;
    let high = points.iter().copied().reduce(Vec3::max)?;
    let step = (high - low).max_element() / steps;
    if step <= 0.0 {
        return None;
    }
    let mut cells: HashMap<IVec3, Vec<usize>> = HashMap::default();
    let cell = |at: Vec3| ((at - low) / step).as_ivec3();
    for (index, &at) in points.iter().enumerate() {
        cells.entry(cell(at)).or_default().push(index);
    }
    // The point nearest to the middle of its cell stands for all of them.
    let mut stands_for = vec![0; points.len()];
    for near in cells.values() {
        let middle = near.iter().map(|&it| points[it]).sum::<Vec3>() / near.len() as f32;
        let from_the_middle = |it: &&usize| points[**it].distance_squared(middle);
        let one = near.iter().min_by(|a, b| from_the_middle(a).total_cmp(&from_the_middle(b)))?;
        near.iter().for_each(|&it| stands_for[it] = *one);
    }
    let mut far = mesh.clone();
    // Each point keeps its own place on the texture, and moves with the bones of the one it joins.
    for (id, values) in far.attributes_mut() {
        if id.id != Mesh::ATTRIBUTE_UV_0.id {
            join(values, &stands_for);
        }
    }
    let (triangles, _) = order.as_chunks::<3>();
    let is_seen = |[a, b, c]: &&[usize; 3]| {
        let [a, b, c] = [*a, *b, *c].map(|it| stands_for[it]);
        a != b && b != c && c != a
    };
    let left = triangles.iter().filter(is_seen).flatten().map(|&it| it as u32).collect();
    far.insert_indices(Indices::U32(left));
    Some(far)
}

/// Gives each point the value of the one that stands for it.
fn join(values: &mut VertexAttributeValues, stands_for: &[usize]) {
    fn take<T: Copy>(values: &mut Vec<T>, stands_for: &[usize]) {
        *values = stands_for.iter().map(|&it| values[it]).collect();
    }
    match values {
        VertexAttributeValues::Float32x3(it) => take(it, stands_for),
        VertexAttributeValues::Float32x4(it) => take(it, stands_for),
        VertexAttributeValues::Uint16x4(it) => take(it, stands_for),
        VertexAttributeValues::Unorm8x4(it) => take(it, stands_for),
        VertexAttributeValues::Unorm16x4(it) => take(it, stands_for),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_welded_body_keeps_its_size_and_loses_most_triangles() {
        let ball = Sphere::new(1.0).mesh().uv(120, 120);
        let far = welded(&ball).unwrap();
        let count = |mesh: &Mesh| mesh.indices().map_or(0, Indices::len) / 3;
        assert!(count(&far) * 2 < count(&ball), "{} of {}", count(&far), count(&ball));
        let top = |mesh: &Mesh| {
            let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
            points.iter().map(|at| at[1]).fold(f32::MIN, f32::max)
        };
        assert!((top(&far) - top(&ball)).abs() < 2.0 / STEPS);
    }
}
