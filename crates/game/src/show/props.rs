//! Objects beside the street. `assets/models/SOURCES.txt` says where their models come from.

use std::f32::consts::FRAC_PI_2;

use avian3d::prelude::*;
use benskin_sim::{crash::Obstacle, region::Region};
use bevy::{asset::AssetLoadFailedEvent, prelude::*};

use crate::{
    breakage::Condition,
    ground::Ground,
    ground::Town,
    parts::Obstructs,
    travel::{MapStage, OnEachMap},
};

/// Size of the bench, in metres: length, height and depth.
pub const BENCH_SIZE: Vec3 = Vec3::new(1.5, 0.49, 0.34);

const BENCH_MODEL: &str = "models/prop-bench.glb";

/// Where the legs of the bench stand along its length, from its middle, in metres.
const BENCH_LEGS: [f32; 4] = [-0.63, -0.59, 0.59, 0.63];

/// Rays start above any ground and end below it, in metres.
const ABOVE_THE_GROUND: f32 = 5.0;

/// A wooden bench where people wait for a ride.
#[derive(Component)]
#[require(Condition, Obstructs(Obstacle::Wood))]
pub struct Bench;

/// Spawns the props.
pub struct PropsPlugin;

impl Plugin for PropsPlugin {
    fn build(&self, app: &mut App) {
        app.on_each_map(MapStage::Now, || spawn.in_set(crate::Builds::Bench))
            .add_systems(PreUpdate, stand_on_the_ground);
    }
}

/// Shows the models of the props, or a grey box when a model is missing.
pub struct PropsViewPlugin;

impl Plugin for PropsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (dress, replace_missing_models));
    }
}

fn spawn(mut commands: Commands, town: Option<Res<Town>>) {
    // It stands beside the main street of the large town.
    if town.is_some_and(|town| town.0.region != Region::LargeTown) {
        return;
    }
    // Goats turn back 5 m from the middle of the street.
    commands.spawn(bench(6.5, -8.0));
}

/// A bench centred at `x`, `z`, facing the street. The next `PreUpdate` puts it on the ground.
pub fn bench(x: f32, z: f32) -> impl Bundle {
    let shape = Collider::cuboid(BENCH_SIZE.x, BENCH_SIZE.y, BENCH_SIZE.z);
    let middle = Vec3::Y * BENCH_SIZE.y / 2.0;
    (
        Name::new("Bench"),
        Bench,
        RigidBody::Static,
        Collider::compound(vec![(middle, Quat::IDENTITY, shape)]),
        // For `breakage`.
        CollisionEventsEnabled,
        Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    )
}

/// Two queries may not both reach the same `Transform`.
type PieceOfGround = (With<Ground>, Without<Bench>);

/// Puts each new bench, level, on the lowest ground under its legs, so that none of them floats.
///
/// It asks the collider of the ground, not the rule of its shape: beside the road the triangles
/// are too large to follow that rule closely.
fn stand_on_the_ground(
    mut benches: Query<&mut Transform, Added<Bench>>,
    ground: Query<(&Transform, &Collider), PieceOfGround>,
) {
    for mut bench in &mut benches {
        let feet = BENCH_LEGS.iter().flat_map(|&along| {
            (-2..=2i8).map(move |step| Vec3::new(along, 0.0, f32::from(step) * BENCH_SIZE.z / 4.0))
        });
        let heights = feet.filter_map(|foot| {
            let from = bench.transform_point(foot).with_y(ABOVE_THE_GROUND);
            ground.iter().find_map(|(piece, collider)| {
                let (at, turned) = (piece.translation, piece.rotation);
                let reach = 2.0 * ABOVE_THE_GROUND;
                let hit = collider.cast_ray(at, turned, from, Vec3::NEG_Y, reach, true);
                hit.map(|(distance, _)| from.y - distance)
            })
        });
        if let Some(lowest) = heights.reduce(f32::min) {
            bench.translation.y = lowest;
        }
    }
}

fn dress(
    mut commands: Commands,
    assets: Res<AssetServer>,
    benches: Query<Entity, (With<Bench>, Without<WorldAssetRoot>)>,
) {
    for bench in &benches {
        let model = assets.load(GltfAssetLabel::Scene(0).from_asset(BENCH_MODEL));
        commands.entity(bench).insert(WorldAssetRoot(model));
    }
}

/// Without this, the player would hit a bench that nobody can see.
fn replace_missing_models(
    mut commands: Commands,
    mut failures: MessageReader<AssetLoadFailedEvent<WorldAsset>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    benches: Query<(Entity, &WorldAssetRoot), With<Bench>>,
) {
    for failure in failures.read() {
        // This is the only message for every model, that of the bike included.
        error!(
            "cannot load {}: a plain shape stands in for it. Install the game again, or restore the file from git.",
            failure.path.without_label()
        );
        for (bench, _) in benches.iter().filter(|(_, model)| model.id() == failure.id) {
            let shape = Cuboid::from_size(BENCH_SIZE).mesh().build();
            commands.entity(bench).insert((
                Mesh3d(meshes.add(shape.translated_by(Vec3::Y * BENCH_SIZE.y / 2.0))),
                MeshMaterial3d(materials.add(Color::srgb(0.5, 0.5, 0.5))),
            ));
        }
    }
}
