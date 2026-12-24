//! How large the texture lies on a mesh: this says how many texels the mesh needs on screen.

use bevy::{mesh::VertexAttributeValues, prelude::*};

/// How the texture lies on a mesh, in the units of the mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cover {
    /// How much of the surface the whole width of the texture covers.
    pub(super) span: f32,
    /// How far the mesh reaches from its origin.
    pub(super) radius: f32,
}

/// Compares the surface of the mesh with its surface in the texture.
pub(super) fn cover(mesh: &Mesh) -> Option<Cover> {
    let corners = mesh.try_attribute(Mesh::ATTRIBUTE_POSITION).ok()?.as_float3()?;
    let Ok(VertexAttributeValues::Float32x2(places)) = mesh.try_attribute(Mesh::ATTRIBUTE_UV_0)
    else {
        return None;
    };
    let order: Vec<usize> = match mesh.try_indices() {
        Ok(order) => order.iter().collect(),
        Err(_) => (0..corners.len()).collect(),
    };
    let (mut surface, mut in_texture) = (0.0, 0.0);
    for &[a, b, c] in order.as_chunks().0 {
        let [from, to, other] = [a, b, c].map(|it| corners.get(it).copied().map(Vec3::from));
        surface += (to? - from?).cross(other? - from?).length();
        let [from, to, other] = [a, b, c].map(|it| places.get(it).copied().map(Vec2::from));
        in_texture += (to? - from?).perp_dot(other? - from?).abs();
    }
    let span = (surface / in_texture).sqrt();
    let radius = corners.iter().map(|&it| Vec3::from(it).length()).fold(0.0, f32::max);
    (span.is_finite() && span > 0.0).then_some(Cover { span, radius })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_span_is_the_surface_that_the_whole_texture_covers() {
        // Each side of 4 square metres shows the whole texture.
        let side = Mesh::from(Rectangle::new(2.0, 2.0));
        let Cover { span, radius } = cover(&side).unwrap();
        assert!((span - 2.0).abs() < 1e-5 && (radius - 2.0_f32.sqrt()).abs() < 1e-5);
        assert_eq!(cover(&side.with_removed_attribute(Mesh::ATTRIBUTE_UV_0)), None);
    }
}
