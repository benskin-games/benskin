//! More triangles for people and animals near the camera, and fewer for what moves far away.
//!
//! On the Strong and Full levels of a computer, whoever is near wears the mesh of their fine copy, with
//! its fingers, its ears and its folds. On the Medium and Strong levels, whoever is far wears the
//! mesh of their light copy. All their files have the same skeleton and the same texture, so nothing else
//! changes, and nobody misses a step. The handcart and the police car have no skeleton: each of
//! their parts wears the part of the same name.
//!
//! Whoever is farther still wears a welded copy of the light one: see `weld.rs`.

use benskin_sim::quality::{Level, Platform};
use bevy::{
    gltf::{Gltf, GltfMesh},
    platform::collections::HashMap,
    prelude::*,
};

use super::{
    Model,
    weld::{welded, welded_for_a_still},
};
use crate::{
    mirror::Eye,
    quality::{self, QualityChoice},
};

/// From the camera to those who are far, in metres: on the Medium level, and on the Strong one, where a
/// street has more people.
const FAR: f32 = 10.0;
const FAR_WHEN_STRONG: f32 = 40.0;
/// Whoever is nearer than this wears their fine copy, in metres: on the Strong level, and on the Full one.
const FINE_WHEN_STRONG: f32 = 25.0;
const FINE_WHEN_FULL: f32 = 30.0;
/// From here on, the welded copy on the Medium level has points about 9 cm apart, in metres: two pixels.
const THIN: f32 = 45.0;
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

/// Whether someone at this distance wears their fine copy.
fn is_fine(level: Level, was_fine: bool, distance: f32) -> bool {
    let near = match level {
        Level::Strong => FINE_WHEN_STRONG,
        Level::Full => FINE_WHEN_FULL,
        Level::Least | Level::Light | Level::Medium => return false,
    };
    distance < if was_fine { near + COMES_BACK } else { near }
}

/// Whether someone at this distance loses even more, on the level that is near its limit of triangles. A
/// phone has no room for one more shape of everyone.
fn is_thin(level: Level, was_thin: bool, distance: f32) -> bool {
    level == Level::Medium && distance > if was_thin { THIN - COMES_BACK } else { THIN }
}

/// Whether someone at this distance wears the welded copy. On the highest level, nobody does.
fn is_welded(level: Level, was_welded: bool, distance: f32) -> bool {
    let far = match level {
        Level::Least | Level::Light => 11.0,
        Level::Medium => 22.0,
        Level::Strong => 70.0,
        Level::Full => return false,
    };
    distance > if was_welded { far - COMES_BACK } else { far }
}

impl Model {
    /// Whether it has a fine copy, for a computer that shows it from near: everything that lives has
    /// one. The package of a phone leaves them out: see `scripts/pack-models.mjs`.
    pub(super) fn has_a_fine_copy(self) -> bool {
        let is_a_thing =
            matches!(self, Self::Handcart | Self::PoliceCar | Self::Football | Self::Tyre);
        !is_a_thing && Platform::of_this_build() == Platform::Computer
    }
}

/// A body with a skeleton or a part of a vehicle, and its mesh with all its triangles.
#[derive(Component)]
pub(crate) struct Body {
    pub(super) model: Model,
    /// The name of its mesh in both files, for a model with several.
    pub(super) part: Option<String>,
    pub(super) whole: Handle<Mesh>,
    is_fine: bool,
    is_thin: bool,
}

impl Body {
    pub(crate) fn new(model: Model, part: Option<String>, whole: Handle<Mesh>) -> Self {
        Self { model, part, whole, is_fine: false, is_thin: false }
    }
}

/// Another file with the same skeleton.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Cut {
    Light,
    Fine,
}

impl Cut {
    fn file(self, model: Model) -> String {
        match self {
            Self::Light => model.file_on(Some(Level::Light)),
            Self::Fine => format!("models/{}-fine.glb", model.name()),
        }
    }
}

/// The copies that someone has needed so far.
#[derive(Resource, Default)]
pub(super) struct Copies {
    files: HashMap<(Model, Cut), Handle<Gltf>>,
    /// The welded copy of each light copy, and the thin one. `None` when it cannot be made.
    welded: HashMap<(AssetId<Mesh>, bool), Option<Handle<Mesh>>>,
}

impl Copies {
    /// Starts to load the light copy of someone who comes, on a level that shows it to who is far away.
    /// Until it is there, they would show all their triangles from afar.
    pub(super) fn expect(&mut self, model: Model, level: Level, assets: &AssetServer) {
        if model.has_a_light_copy() && is_far(level, false, f32::INFINITY) {
            self.file(model, Cut::Light, assets);
        }
    }

    fn file(&mut self, model: Model, cut: Cut, assets: &AssetServer) -> &Handle<Gltf> {
        self.files.entry((model, cut)).or_insert_with(|| assets.load(cut.file(model)))
    }

    /// The mesh of this copy, once it is loaded. The first ask starts to load it.
    pub(super) fn mesh(
        &mut self,
        &Body { model, ref part, .. }: &Body,
        cut: Cut,
        (assets, files, shapes): (&AssetServer, &Assets<Gltf>, &Assets<GltfMesh>),
    ) -> Option<Handle<Mesh>> {
        let file = files.get(self.file(model, cut, assets))?;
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
        is_thin: bool,
        shapes: &mut Assets<Mesh>,
    ) -> Option<Handle<Mesh>> {
        let name = (light.id(), is_thin);
        if let Some(known) = self.welded.get(&name) {
            return known.clone();
        }
        let weld = if is_thin { welded_for_a_still } else { welded };
        let copy = weld(shapes.get(light)?).map(|it| shapes.add(it));
        self.welded.insert(name, copy.clone());
        copy
    }
}

/// Gives everyone the mesh for how far they are.
///
/// Also for whoever is hidden: they would show all their triangles in the frame in which they come.
pub(super) fn wear_the_right_copy(
    tier: Option<Res<QualityChoice>>,
    assets: (Res<AssetServer>, Res<Assets<Gltf>>, Res<Assets<GltfMesh>>),
    (mut copies, mut shapes): (ResMut<Copies>, ResMut<Assets<Mesh>>),
    eye: Single<&GlobalTransform, Eye>,
    mut bodies: Query<(&mut Body, &GlobalTransform, &mut Mesh3d)>,
) {
    let level = quality::now(tier);
    let assets = (&*assets.0, &*assets.1, &*assets.2);
    for (mut body, place, mut mesh) in &mut bodies {
        let distance = eye.translation().distance(place.translation());
        let is_near = body.model.has_a_fine_copy() && is_fine(level, body.is_fine, distance);
        let fine = is_near.then(|| copies.mesh(&body, Cut::Fine, assets)).flatten();
        if body.is_fine != fine.is_some() {
            body.is_fine = fine.is_some();
        }
        let is_thin = is_thin(level, body.is_thin, distance);
        if body.is_thin != is_thin {
            body.is_thin = is_thin;
        }
        let light = if fine.is_some() || body.model == Model::Driver {
            None
        } else if level.is_light() {
            Some(body.whole.clone())
        } else if !is_far(level, mesh.0 != body.whole, distance) {
            None
        } else if body.model.has_a_light_copy() {
            copies.mesh(&body, Cut::Light, assets)
        } else {
            // A cat has no light file, but it can lose points too.
            Some(body.whole.clone())
        };
        let light = light.map(|light| {
            let was_welded = mesh.0 != light && mesh.0 != body.whole;
            let welded = (body.part.is_none() && is_welded(level, was_welded, distance))
                .then(|| copies.weld(&light, is_thin, &mut shapes))
                .flatten();
            welded.unwrap_or(light)
        });
        let next = fine.or(light);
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
    fn only_the_best_levels_show_fine_copies_and_only_near() {
        let fine = |distance| Level::ALL.map(|level| is_fine(level, false, distance));
        assert_eq!(fine(5.0), [false, false, false, true, true]);
        assert_eq!(fine(28.0), [false, false, false, false, true]);
        assert_eq!(fine(50.0), [false; 5]);
        assert!(is_fine(Level::Strong, true, 26.0), "nobody flickers at the limit");
    }

    #[test]
    fn whoever_is_fine_is_never_far() {
        for level in Level::ALL {
            for distance in (0..200_u8).map(f32::from).filter(|&it| is_fine(level, true, it)) {
                assert!(!is_far(level, true, distance), "{level:?} at {distance}");
            }
        }
    }

    #[test]
    fn every_fine_copy_is_among_the_assets() {
        let models = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        for model in Model::all().filter(|it| it.has_a_fine_copy()) {
            assert!(models.join(Cut::Fine.file(model)).is_file(), "{model:?}");
        }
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
    fn whoever_is_thin_is_welded_already() {
        for level in Level::ALL {
            for distance in (0..200_u8).map(f32::from).filter(|&it| is_thin(level, true, it)) {
                assert!(is_welded(level, false, distance), "{level:?} at {distance}");
            }
        }
        assert!(is_thin(Level::Medium, false, 60.0) && !is_thin(Level::Light, false, 60.0));
    }

    #[test]
    fn nobody_flickers_at_the_limit() {
        assert!(!is_far(Level::Medium, false, 9.0) && is_far(Level::Medium, true, 9.0));
    }
}
