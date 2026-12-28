//! The box around a mesh, worked out by the thread that makes the mesh. The engine asks for it when the mesh first
//! shows. Then it would look at every corner, on the thread that every frame waits for.

use bevy::{camera::primitives::MeshAabb, prelude::*, shape::Aabb3d};

/// The mesh with its box. Nothing may move its corners after that: the engine would keep the old box.
pub(crate) fn measured(mut mesh: Mesh) -> Mesh {
    // An older box may be from before the corners moved.
    mesh.final_aabb = None;
    mesh.final_aabb = mesh.get_aabb().map(|it| Aabb3d { min: it.min(), max: it.max() });
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_is_the_one_that_the_engine_finds() {
        let mesh = Cuboid::new(2.0, 4.0, 6.0).mesh().build();
        let moved = measured(measured(mesh).translated_by(Vec3::X * 5.0));
        let mut plain = moved.clone();
        plain.final_aabb = None;
        assert!(moved.final_aabb.is_some());
        assert_eq!(moved.get_aabb(), plain.get_aabb());
    }
}
