//! The plain shapes of people and animals, each made once. What shares a shape and a paint takes
//! one draw call together.

use benskin_sim::crossing::Who;
use bevy::{platform::collections::HashMap, prelude::*};

use super::figure;

/// The shapes made so far, by who it is and which look they have.
#[derive(Resource, Default)]
pub(crate) struct Looks {
    meshes: HashMap<(Who, u8), Handle<Mesh>>,
    /// White: the colours are in the corners of each mesh.
    painted: Option<Handle<StandardMaterial>>,
}

impl Looks {
    /// The plain shape of someone, and its paint. All that share a shape are drawn together.
    pub(crate) fn plain(
        &mut self,
        (who, look): (Who, u8),
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> (Mesh3d, MeshMaterial3d<StandardMaterial>) {
        let mesh = self.meshes.entry((who, look)).or_insert_with(|| meshes.add(figure(who, look)));
        (Mesh3d(mesh.clone()), self.paint(materials))
    }

    /// White paint, for a mesh with its colours in its corners.
    pub(crate) fn paint(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
    ) -> MeshMaterial3d<StandardMaterial> {
        let paint = self.painted.get_or_insert_with(|| materials.add(Color::WHITE));
        MeshMaterial3d(paint.clone())
    }
}
