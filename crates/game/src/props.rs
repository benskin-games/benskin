//! Objects beside the street. `assets/models/SOURCES.txt` says where their models come from.

use std::f32::consts::FRAC_PI_2;

use avian3d::prelude::*;
use bevy::{asset::AssetLoadFailedEvent, prelude::*};

/// Size of the bench, in metres: length, height and depth.
pub const BENCH_SIZE: Vec3 = Vec3::new(1.5, 0.49, 0.34);

const BENCH_MODEL: &str = "models/prop-bench.glb";

/// Height of the ground under every prop, in metres. The uneven ground will change it here.
const GROUND_HEIGHT: f32 = 0.0;

/// A wooden bench where people wait for a ride.
#[derive(Component)]
pub struct Bench;

/// Spawns the props.
pub struct PropsPlugin;

impl Plugin for PropsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn);
    }
}

/// Shows the models of the props, or a grey box when a model is missing.
pub struct PropsViewPlugin;

impl Plugin for PropsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (dress, replace_missing_models));
    }
}

fn spawn(mut commands: Commands) {
    // Goats turn back 5 m from the middle of the street.
    commands.spawn(bench(6.5, -8.0));
}

/// A bench centred at `x`, `z` on the ground, facing the street.
pub fn bench(x: f32, z: f32) -> impl Bundle {
    let shape = Collider::cuboid(BENCH_SIZE.x, BENCH_SIZE.y, BENCH_SIZE.z);
    let middle = Vec3::Y * BENCH_SIZE.y / 2.0;
    (
        Name::new("Bench"),
        Bench,
        RigidBody::Static,
        Collider::compound(vec![(middle, Quat::IDENTITY, shape)]),
        Transform::from_xyz(x, GROUND_HEIGHT, z).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    )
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
        error!(
            "cannot load {}: a grey box replaces it. Install the game again, or restore the file from git.",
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
