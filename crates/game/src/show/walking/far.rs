//! Fewer triangles for people and animals who are far away. On the Medium and Strong levels, whoever is far wears
//! the mesh of their light copy. Both files have the same skeleton and the same texture, so nothing
//! else changes, and nobody misses a step.

use benskin_sim::quality::Level;
use bevy::{
    gltf::{Gltf, GltfMesh},
    platform::collections::HashMap,
    prelude::*,
};

use super::Model;
use crate::{
    mirror::Eye,
    quality::{self, QualityChoice},
};

/// From the camera to those who are far, in metres: on the Medium level, and on the Strong one, where a
/// street has more people.
const FAR: f32 = 20.0;
const FAR_WHEN_STRONG: f32 = 40.0;
/// Someone who comes back is near only this much closer, so that nobody flickers, in metres.
const COMES_BACK: f32 = 2.0;

/// Whether someone at this distance shows fewer triangles. The light levels always show the light
/// copies, and the highest one never does.
pub(crate) fn is_far(level: Level, was_far: bool, distance: f32) -> bool {
    let far = match level {
        Level::Medium => FAR,
        Level::Strong => FAR_WHEN_STRONG,
        Level::Least | Level::Light | Level::Full => return false,
    };
    distance > if was_far { far - COMES_BACK } else { far }
}

/// A body with a skeleton, and its mesh with all its triangles.
#[derive(Component)]
pub(super) struct Body {
    pub(super) model: Model,
    pub(super) whole: Handle<Mesh>,
}

/// The light copies that someone has needed so far.
#[derive(Resource, Default)]
pub(super) struct LightCopies {
    files: HashMap<Model, Handle<Gltf>>,
    meshes: HashMap<Model, Handle<Mesh>>,
}

impl LightCopies {
    /// The mesh of the light copy, once it is loaded. The first ask starts to load it.
    fn mesh(
        &mut self,
        model: Model,
        (assets, files, shapes): (&AssetServer, &Assets<Gltf>, &Assets<GltfMesh>),
    ) -> Option<Handle<Mesh>> {
        if let Some(mesh) = self.meshes.get(&model) {
            return Some(mesh.clone());
        }
        let load = || assets.load(model.file_on(Some(Level::Light)));
        let file = files.get(self.files.entry(model).or_insert_with(load))?;
        let mesh = shapes.get(file.meshes.first()?)?.primitives.first()?.mesh.clone();
        self.meshes.insert(model, mesh.clone());
        Some(mesh)
    }
}

pub(super) fn thin_out_the_far(
    tier: Option<Res<QualityChoice>>,
    assets: (Res<AssetServer>, Res<Assets<Gltf>>, Res<Assets<GltfMesh>>),
    mut copies: ResMut<LightCopies>,
    eye: Single<&GlobalTransform, Eye>,
    mut bodies: Query<(&Body, &GlobalTransform, &InheritedVisibility, &mut Mesh3d)>,
) {
    let level = quality::now(tier);
    for (body, place, is_seen, mut mesh) in &mut bodies {
        let was_far = mesh.0 != body.whole;
        let distance = eye.translation().distance(place.translation());
        let light = (is_seen.get() && body.model.has_a_light_copy())
            .then(|| is_far(level, was_far, distance))
            .filter(|&is_far| is_far)
            .and_then(|_| copies.mesh(body.model, (&assets.0, &assets.1, &assets.2)));
        let next = light.as_ref().unwrap_or(&body.whole);
        if mesh.0 != *next {
            mesh.0 = next.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_levels_thin_out_the_far() {
        let far = |level| is_far(level, false, 50.0);
        assert_eq!(Level::ALL.map(far), [false, false, true, true, false]);
        assert!(!is_far(Level::Medium, false, 10.0) && !is_far(Level::Strong, false, 30.0));
    }

    #[test]
    fn nobody_flickers_at_the_limit() {
        assert!(!is_far(Level::Medium, false, 19.0) && is_far(Level::Medium, true, 19.0));
    }
}
