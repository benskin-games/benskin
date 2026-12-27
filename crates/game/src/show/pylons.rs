//! Shows the pylons of the high voltage. They are large and few, and stand far from each other, so
//! each one shows from the other end of the town. A light level cannot pay for that.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    gltf::{Gltf, GltfLoaderSettings, GltfMaterial, GltfMesh},
    light::NotShadowCaster,
    prelude::*,
};

use benskin_sim::quality::Level;

use crate::{
    finish::TownPaint,
    power::Pylon,
    quality::{self, QualityChoice},
    soup::Soup,
    town_view::{fade, texel},
    work::Work,
};

/// The models, from near to far: the whole one, one with fewer bars, and its outline.
const MODELS: [&str; 3] = ["prop-pylon", "prop-pylon-simple", "prop-pylon-far"];
/// From here nobody sees one, in metres.
const OUT_OF_SIGHT: f32 = 2_000.0;
/// The same on a light level: a pylon this far away is a few thin lines behind the houses.
const OUT_OF_SIGHT_ON_A_LIGHT_LEVEL: f32 = 700.0;

/// Up to where the first two models show, in metres. A light level never loads the first one.
fn reach(level: Level) -> [f32; 2] {
    match level {
        Level::Least => [0.0, 70.0],
        Level::Light => [0.0, 90.0],
        Level::Medium => [70.0, 220.0],
        Level::Strong => [140.0, 420.0],
        Level::Full => [240.0, 700.0],
    }
}

/// One of the models on its way.
#[derive(Default)]
enum Stage {
    /// No level has needed it yet.
    #[default]
    Unasked,
    Loading(Handle<Gltf>),
    Making(Work<Option<Mesh>>),
    Ready(Handle<Mesh>),
    /// Its file is missing: `props.rs` says so. The other models stay.
    Missing,
}

#[derive(Resource, Default)]
struct Models([Stage; 3]);

/// The level that a pylon was dressed for.
#[derive(Component, PartialEq)]
struct Dressed(Level);

/// Shows the pylons.
pub struct PylonsPlugin;

impl Plugin for PylonsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Models>()
            .add_systems(Update, (load, dress).chain().run_if(resource_exists::<AssetServer>));
    }
}

fn load(
    mut models: ResMut<Models>,
    choice: Option<Res<QualityChoice>>,
    assets: Res<AssetServer>,
    pylons: Query<(), With<Pylon>>,
    (files, shapes): (Res<Assets<Gltf>>, Res<Assets<GltfMesh>>),
    (materials, images): (Res<Assets<GltfMaterial>>, Res<Assets<Image>>),
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if pylons.is_empty() {
        return;
    }
    let ranges = ranges(quality::now(choice));
    for ((stage, name), range) in models.0.iter_mut().zip(MODELS).zip(ranges) {
        *stage = match std::mem::take(stage) {
            Stage::Unasked if range.is_some() => {
                // The graphics chip never needs these meshes: only what is made of them.
                let file = assets.load_builder().with_settings(|it: &mut GltfLoaderSettings| {
                    it.load_meshes = RenderAssetUsages::MAIN_WORLD;
                    it.load_materials = RenderAssetUsages::MAIN_WORLD;
                });
                Stage::Loading(file.load(format!("models/{name}.glb")))
            }
            Stage::Loading(file) => {
                let state = assets.recursive_dependency_load_state(&file);
                let open = || {
                    let shape = shapes.get(files.get(&file)?.meshes.first()?)?;
                    let shape = shape.primitives.first()?;
                    let paint = materials.get(shape.material.as_ref()?)?;
                    let image = images.get(paint.base_color_texture.as_ref()?)?;
                    Some((meshes.get(&shape.mesh)?.clone(), image.clone()))
                };
                if state.is_failed() {
                    Stage::Missing
                } else if let Some((mesh, image)) = state.is_loaded().then(open).flatten() {
                    Stage::Making(Work::start(move || {
                        let soup = Soup::read(&mesh, |at| texel(&image, at))?;
                        Some(soup.finished().mesh())
                    }))
                } else {
                    Stage::Loading(file)
                }
            }
            Stage::Making(work) if work.is_ready() => {
                work.finish().map_or(Stage::Missing, |mesh| Stage::Ready(meshes.add(mesh)))
            }
            other => other,
        };
    }
}

/// From where to where each model shows. Nothing for one that this level leaves out.
fn ranges(level: Level) -> [Option<(f32, f32)>; 3] {
    let [whole, simple] = reach(level);
    let end = if level.is_light() { OUT_OF_SIGHT_ON_A_LIGHT_LEVEL } else { OUT_OF_SIGHT };
    [(whole > 0.0).then_some((0.0, whole)), Some((whole, simple)), Some((simple, end))]
}

fn dress(
    mut commands: Commands,
    models: Res<Models>,
    paint: Res<TownPaint>,
    choice: Option<Res<QualityChoice>>,
    pylons: Query<(Entity, Option<&Dressed>), With<Pylon>>,
) {
    let level = quality::now(choice);
    let ranges = ranges(level);
    let is_done = |stage: &Stage| matches!(stage, Stage::Ready(_) | Stage::Missing);
    if !models.0.iter().zip(ranges).all(|(stage, range)| range.is_none() || is_done(stage)) {
        return;
    }
    for (pylon, dressed) in &pylons {
        if dressed == Some(&Dressed(level)) {
            continue;
        }
        commands.entity(pylon).despawn_children().insert((Dressed(level), Visibility::default()));
        for (number, (stage, range)) in models.0.iter().zip(ranges).enumerate() {
            let (Stage::Ready(mesh), Some((from, to))) = (stage, range) else { continue };
            let mut part = commands.spawn((
                ChildOf(pylon),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.0.clone()),
                VisibilityRange {
                    start_margin: fade(from),
                    end_margin: if to < OUT_OF_SIGHT { fade(to) } else { to..to },
                    use_aabb: false,
                },
            ));
            if number == 2 {
                part.insert(NotShadowCaster);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_light_level_never_loads_the_whole_model() {
        for level in [Level::Least, Level::Light, Level::Medium, Level::Strong, Level::Full] {
            assert_eq!(ranges(level)[0].is_none(), level.is_light());
        }
    }

    #[test]
    fn only_a_light_level_leaves_the_far_pylons_out() {
        for level in [Level::Least, Level::Light, Level::Medium, Level::Strong, Level::Full] {
            let shows_at_a_kilometre = ranges(level)[2].is_some_and(|(_, to)| to > 1_000.0);
            assert_eq!(shows_at_a_kilometre, !level.is_light());
        }
    }
}
