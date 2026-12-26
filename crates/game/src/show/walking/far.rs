//! Fewer triangles for what moves far away. On the Medium and Strong levels, whoever is far wears the
//! mesh of their light copy. Both files have the same skeleton and the same texture, so nothing else
//! changes, and nobody misses a step. The handcart and the police car have no skeleton: each of
//! their parts wears the part of the same name.
//!
//! Whoever is farther still wears a welded copy of the light one: see `weld.rs`.

use benskin_sim::quality::Level;
use bevy::{
    gltf::{Gltf, GltfMesh},
    platform::collections::HashMap,
    prelude::*,
};

use super::{Model, weld::welded};
use crate::{
    mirror::Eye,
    quality::{self, QualityChoice},
};

/// From the camera to those who are far, in metres: on the Medium level, and on the Strong one, where a
/// street has more people.
const FAR: f32 = 10.0;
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

/// Whether someone at this distance wears the welded copy. On the highest level, nobody does.
fn is_welded(level: Level, was_welded: bool, distance: f32) -> bool {
    let far = match level {
        Level::Least | Level::Light => 14.0,
        Level::Medium => 22.0,
        Level::Strong => 70.0,
        Level::Full => return false,
    };
    distance > if was_welded { far - COMES_BACK } else { far }
}

/// A body with a skeleton or a part of a vehicle, and its mesh with all its triangles.
#[derive(Component)]
pub(super) struct Body {
    pub(super) model: Model,
    /// The name of its mesh in both files, for a model with several.
    pub(super) part: Option<String>,
    pub(super) whole: Handle<Mesh>,
}

/// The light copies that someone has needed so far.
#[derive(Resource, Default)]
pub(super) struct LightCopies {
    files: HashMap<Model, Handle<Gltf>>,
    /// The welded copy of each light copy. `None` when it cannot be made.
    welded: HashMap<AssetId<Mesh>, Option<Handle<Mesh>>>,
}

impl LightCopies {
    /// Starts to load the light copy of someone who comes, on a level that shows it to who is far away.
    /// Until it is there, they would show all their triangles from afar.
    pub(super) fn expect(&mut self, model: Model, level: Level, assets: &AssetServer) {
        if model.has_a_light_copy() && is_far(level, false, f32::INFINITY) {
            let load = || assets.load(model.file_on(Some(Level::Light)));
            self.files.entry(model).or_insert_with(load);
        }
    }

    /// The mesh of the light copy, once it is loaded. The first ask starts to load it.
    pub(super) fn mesh(
        &mut self,
        &Body { model, ref part, .. }: &Body,
        (assets, files, shapes): (&AssetServer, &Assets<Gltf>, &Assets<GltfMesh>),
    ) -> Option<Handle<Mesh>> {
        let load = || assets.load(model.file_on(Some(Level::Light)));
        let file = files.get(self.files.entry(model).or_insert_with(load))?;
        let shape = match part {
            Some(part) => file.named_meshes.get(part.as_str())?,
            None => file.meshes.first()?,
        };
        Some(shapes.get(shape)?.primitives.first()?.mesh.clone())
    }

    /// The welded copy of this light copy. The first ask makes it.
    pub(super) fn weld(
        &mut self,
        light: &Handle<Mesh>,
        shapes: &mut Assets<Mesh>,
    ) -> Option<Handle<Mesh>> {
        if let Some(known) = self.welded.get(&light.id()) {
            return known.clone();
        }
        let copy = welded(shapes.get(light)?).map(|it| shapes.add(it));
        self.welded.insert(light.id(), copy.clone());
        copy
    }
}

/// Also for whoever is hidden: they would show all their triangles in the frame in which they come.
pub(super) fn thin_out_the_far(
    tier: Option<Res<QualityChoice>>,
    assets: (Res<AssetServer>, Res<Assets<Gltf>>, Res<Assets<GltfMesh>>),
    (mut copies, mut shapes): (ResMut<LightCopies>, ResMut<Assets<Mesh>>),
    eye: Single<&GlobalTransform, Eye>,
    mut bodies: Query<(&Body, &GlobalTransform, &mut Mesh3d)>,
) {
    let level = quality::now(tier);
    for (body, place, mut mesh) in &mut bodies {
        let distance = eye.translation().distance(place.translation());
        let next = if body.model.has_a_light_copy() {
            let light = if level.is_light() {
                Some(body.whole.clone())
            } else if is_far(level, mesh.0 != body.whole, distance) {
                copies.mesh(body, (&assets.0, &assets.1, &assets.2))
            } else {
                None
            };
            light.map(|light| {
                let was_welded = mesh.0 != light && mesh.0 != body.whole;
                let welded = (body.part.is_none() && is_welded(level, was_welded, distance))
                    .then(|| copies.weld(&light, &mut shapes))
                    .flatten();
                welded.unwrap_or(light)
            })
        } else {
            None
        };
        let next = next.as_ref().unwrap_or(&body.whole);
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
        assert!(!is_far(Level::Medium, false, 7.0) && !is_far(Level::Strong, false, 30.0));
    }

    #[test]
    fn whoever_is_welded_wears_a_light_copy_first() {
        for level in Level::ALL {
            for distance in (0..200_u8).map(f32::from).filter(|&it| is_welded(level, false, it)) {
                assert!(level.is_light() || is_far(level, false, distance), "{level:?}");
            }
        }
        assert!(!is_welded(Level::Full, true, 500.0));
    }

    #[test]
    fn nobody_flickers_at_the_limit() {
        assert!(!is_far(Level::Medium, false, 9.0) && is_far(Level::Medium, true, 9.0));
    }
}
