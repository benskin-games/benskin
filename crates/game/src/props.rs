//! Objects beside the street. `assets/models/SOURCES.txt` says where their models come from.

use std::f32::consts::FRAC_PI_2;

use avian3d::prelude::*;
use bevy::{asset::AssetLoadFailedEvent, prelude::*};

use crate::ground::Ground;

/// Size of the bench, in metres: length, height and depth.
pub const BENCH_SIZE: Vec3 = Vec3::new(1.5, 0.49, 0.34);

const BENCH_MODEL: &str = "models/prop-bench.glb";

/// Where the legs of the bench stand along its length, from its middle, in metres.
const BENCH_LEGS: [f32; 4] = [-0.63, -0.59, 0.59, 0.63];

/// Size of the post of a street lamp, in metres.
pub const POST_SIZE: Vec3 = Vec3::new(0.15, 4.6, 0.15);
/// Where the street lamps stand, on alternating sides of the part that is ridden. They are far
/// apart, so dark road lies between two of them. None is within 8 m along the street of a bump or a
/// pothole: a lamp there lights the side that the moon leaves dark, and the hazard is lost.
const LAMP_POSTS: [(f32, f32); 6] =
    [(-6.5, -20.0), (6.5, -69.0), (-6.5, -121.0), (6.5, -160.0), (-6.5, -207.0), (6.5, -250.0)];

/// Rays start above any ground and end below it, in metres.
const ABOVE_THE_GROUND: f32 = 5.0;

/// A wooden bench where people wait for a ride.
#[derive(Component)]
pub struct Bench;

/// The post of a street lamp. `lamps` gives it its shape and its light.
#[derive(Component)]
pub struct LampPost;

/// Spawns the props.
pub struct PropsPlugin;

impl Plugin for PropsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn).add_systems(PreUpdate, stand_on_the_ground);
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
    for (x, z) in LAMP_POSTS {
        commands.spawn(lamp_post(x, z));
    }
}

/// A lamp post at `x`, `z`. The next `PreUpdate` puts it on the ground.
fn lamp_post(x: f32, z: f32) -> impl Bundle {
    let shape = Collider::cuboid(POST_SIZE.x, POST_SIZE.y, POST_SIZE.z);
    let middle = Vec3::Y * POST_SIZE.y / 2.0;
    (
        Name::new("Lamp post"),
        LampPost,
        RigidBody::Static,
        Collider::compound(vec![(middle, Quat::IDENTITY, shape)]),
        Transform::from_xyz(x, 0.0, z),
        // Its lamp is a child of it: without this, Bevy warns when it hangs on the post.
        Visibility::default(),
    )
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
        Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    )
}

/// Two queries may not both reach the same `Transform`.
type PieceOfGround = (With<Ground>, Without<Bench>, Without<LampPost>);
/// What has just been placed beside the street.
type NewOnTheStreet = Or<(Added<Bench>, Added<LampPost>)>;

/// Puts each new bench and lamp post, level, on the lowest ground under its feet, so that none of
/// them floats.
///
/// It asks the collider of the ground, not the rule of its shape: beside the road the triangles
/// are too large to follow that rule closely.
fn stand_on_the_ground(
    mut things: Query<(&mut Transform, Has<LampPost>), NewOnTheStreet>,
    ground: Query<(&Transform, &Collider), PieceOfGround>,
) {
    for (mut thing, is_post) in &mut things {
        let legs = BENCH_LEGS.iter().flat_map(|&along| {
            (-2..=2i8).map(move |step| Vec3::new(along, 0.0, f32::from(step) * BENCH_SIZE.z / 4.0))
        });
        let base = [-0.5, 0.5].into_iter().flat_map(|x| {
            [-0.5, 0.5].map(move |z| Vec3::new(x * POST_SIZE.x, 0.0, z * POST_SIZE.z))
        });
        let feet: Vec<Vec3> = if is_post { base.collect() } else { legs.collect() };
        let heights = feet.into_iter().filter_map(|foot| {
            let from = thing.transform_point(foot).with_y(ABOVE_THE_GROUND);
            ground.iter().find_map(|(piece, collider)| {
                let (at, turned) = (piece.translation, piece.rotation);
                let reach = 2.0 * ABOVE_THE_GROUND;
                let hit = collider.cast_ray(at, turned, from, Vec3::NEG_Y, reach, true);
                hit.map(|(distance, _)| from.y - distance)
            })
        });
        if let Some(lowest) = heights.reduce(f32::min) {
            thing.translation.y = lowest;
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
                MeshMaterial3d(materials.add(crate::light::matte(Color::srgb(0.5, 0.5, 0.5)))),
            ));
        }
    }
}
