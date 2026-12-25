//! A bench that falls over or breaks when a bike hits it. The rule is in `benskin_sim::breakage`.

use avian3d::prelude::*;
use benskin_sim::{
    breakage::{WoodDamage, wood_damage, wood_shock},
    crash::Obstacle,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Driven, Motorbike},
    ground::{Ground, Yards},
    noise::Clash,
    parts::Smashed,
    props::{BENCH_SIZE, Bench},
    wares::Ware,
};

const PIECES_MODEL: &str = "models/prop-bench-broken.glb";

/// The two pieces of the bench: where the middle of each one is in the whole bench, and its size,
/// in metres.
const PIECES: [(Vec3, Vec3); 2] = [
    (Vec3::new(-0.3314, 0.2444, 0.0), Vec3::new(0.8371, 0.4888, 0.3404)),
    (Vec3::new(0.3687, 0.2440, 0.0002), Vec3::new(0.7627, 0.4880, 0.3399)),
];

/// More pieces than this never lie on the street: the oldest go first.
const MOST_PIECES: usize = 10;
/// How long a bench or a piece moves before it stays where it is, in seconds.
const MOVING: f32 = 4.0;

/// Share of the bike's speed that a bench takes when it falls over, and each piece when it breaks.
const PUSH: f32 = 0.4;
/// How fast the pieces fly up, and away from each other, in metres per second.
const UP: f32 = 2.0;
const APART: f32 = 1.2;
/// How fast a bench falls over, and a piece tumbles, in radians per second.
const TIPPING: f32 = 4.0;
const TUMBLING: f32 = 5.0;

/// The ground is the only thing that a piece touches, so a piece never traps a bike.
pub(crate) const GROUND_LAYER: LayerMask = LayerMask(1 << 1);
pub(crate) const PIECE_LAYER: LayerMask = LayerMask(1 << 2);

/// A piece of a broken bench: its place in `PIECES`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece(usize);

/// When a bench fell over, or what a piece was a part of broke, in seconds since the game started.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct HitAt(pub(crate) f32);

/// What the bikes did to a bench so far.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Condition {
    /// It stands on its legs.
    #[default]
    Standing,
    /// A bike knocked it over.
    Tipped,
    /// It is in pieces, and leaves the street at once. Two bikes can hit it in the same step.
    Broken,
}

/// Lets a bike knock a bench over or break it.
pub struct BreakagePlugin;

impl Plugin for BreakagePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Smashed>()
            .add_message::<Clash>()
            .add_observer(hit_a_bench)
            .add_observer(let_pieces_touch_the_ground)
            .add_systems(FixedUpdate, (rest, clear_the_oldest).chain());
    }
}

/// Shows the pieces, as grey boxes when their model is missing.
pub struct BreakageViewPlugin;

impl Plugin for BreakageViewPlugin {
    fn build(&self, app: &mut App) {
        // Loaded before the first hit, so that nothing blinks when a bench breaks.
        app.add_systems(Startup, load_the_pieces).add_systems(Update, dress);
    }
}

/// Also behind the houses, where a stall can fly to.
fn let_pieces_touch_the_ground(ground: On<Add<(Ground, Yards)>>, mut commands: Commands) {
    let layers = CollisionLayers::new(LayerMask::DEFAULT | GROUND_LAYER, LayerMask::ALL);
    commands.entity(ground.entity).insert(layers);
}

type Hitting = (&'static Transform, &'static mut LinearVelocity, &'static Driven, Has<Bike>);

type Hittable = (&'static Transform, &'static mut Condition);

fn hit_a_bench(
    hit: On<CollisionStart>,
    mut commands: Commands,
    time: Res<Time>,
    mut benches: Query<Hittable, With<Bench>>,
    (mut smashed, mut clashes): (MessageWriter<Smashed>, MessageWriter<Clash>),
    mut bikes: Query<Hitting, (With<Motorbike>, Without<Bench>)>,
) {
    let (one, other) = (hit.collider1, hit.collider2);
    let (bench, bike) = if benches.contains(one) { (one, other) } else { (other, one) };
    let Ok((place, mut condition)) = benches.get_mut(bench) else { return };
    let Ok((bike, mut velocity, driven, is_player)) = bikes.get_mut(bike) else { return };
    // The physics has already stopped the bike: this is how it came.
    let came = driven.0;
    let closing = closing_speed(place, BENCH_SIZE.xz() / 2.0, bike.translation, came);
    if is_player {
        smashed.write(Smashed { obstacle: Obstacle::Wood, closing });
    } else {
        clashes.write(Clash::into_wood(bike.translation, closing));
    }
    let damage = wood_damage(closing);
    let next = match (damage, *condition) {
        (WoodDamage::Breaks, Condition::Standing | Condition::Tipped) => Condition::Broken,
        (WoodDamage::TipsOver, Condition::Standing) => Condition::Tipped,
        _ => return,
    };
    *condition = next;
    let ahead = bike::heading(bike);
    velocity.0 = came - ahead * wood_shock(damage, came.dot(ahead));
    let push = came.with_y(0.0) * PUSH;
    if next == Condition::Broken {
        commands.entity(bench).despawn();
        for number in 0..PIECES.len() {
            commands.spawn(piece(number, place, push, time.elapsed_secs()));
        }
    } else {
        commands.entity(bench).insert((
            HitAt(time.elapsed_secs()),
            RigidBody::Dynamic,
            LinearVelocity(push),
            AngularVelocity(Vec3::Y.cross(push).normalize_or_zero() * TIPPING),
        ));
    }
}

/// How fast a bike at `bike` comes at the nearest point of something, and not past it. `half` is half
/// its width and half its depth.
pub(crate) fn closing_speed(thing: &Transform, half: Vec2, bike: Vec3, velocity: Vec3) -> f32 {
    let seen = thing.compute_affine().inverse().transform_point3(bike);
    let half = Vec3::new(half.x, 0.0, half.y);
    let nearest = thing.transform_point(seen.clamp(-half, half));
    let Some(towards) = (nearest - bike).with_y(0.0).try_normalize() else {
        return velocity.length();
    };
    velocity.dot(towards).max(0.0)
}

fn piece(number: usize, bench: &Transform, push: Vec3, now: f32) -> impl Bundle {
    let (middle, size) = PIECES[number];
    let outwards = bench.rotation * Vec3::X * middle.x.signum();
    (
        Name::new("Piece of a bench"),
        Piece(number),
        HitAt(now),
        RigidBody::Dynamic,
        Collider::cuboid(size.x, size.y, size.z),
        CollisionLayers::new(PIECE_LAYER, GROUND_LAYER),
        Transform::from_translation(bench.transform_point(middle)).with_rotation(bench.rotation),
        Visibility::default(),
        LinearVelocity(push + Vec3::Y * UP + outwards * APART),
        AngularVelocity(outwards.cross(Vec3::NEG_Y) * TUMBLING),
    )
}

type Hit = (Entity, &'static HitAt, Has<Bench>);

/// A piece that has rolled long enough costs the physics nothing more. A bench stays solid, but
/// must not fall into the void when the bike is far and the ground under it goes away.
fn rest(mut commands: Commands, time: Res<Time>, moving: Query<Hit, With<RigidBody>>) {
    for (entity, hit, is_bench) in &moving {
        if time.elapsed_secs() - hit.0 <= MOVING {
            continue;
        }
        if is_bench {
            commands.entity(entity).insert(RigidBody::Static).remove::<HitAt>();
        } else {
            commands.entity(entity).remove::<(RigidBody, Collider)>();
        }
    }
}

type Loose = Or<(With<Piece>, With<Ware>)>;

fn clear_the_oldest(mut commands: Commands, pieces: Query<(Entity, &HitAt), Loose>) {
    let mut pieces: Vec<_> = pieces.iter().collect();
    let too_many = pieces.len().saturating_sub(MOST_PIECES);
    if too_many > 0 {
        pieces.sort_by(|(_, one), (_, other)| one.0.total_cmp(&other.0));
        pieces.iter().take(too_many).for_each(|(piece, _)| commands.entity(*piece).despawn());
    }
}

/// Each piece has a mesh with the texture of the bench, and one for the inside of the wood.
#[derive(Resource)]
struct Look {
    meshes: [[Handle<Mesh>; 2]; PIECES.len()],
    materials: [Handle<StandardMaterial>; 2],
}

fn load_the_pieces(mut commands: Commands, assets: Res<AssetServer>) {
    let mesh = |mesh, primitive| {
        assets.load(GltfAssetLabel::Primitive { mesh, primitive }.from_asset(PIECES_MODEL))
    };
    let material = |index| assets.load(format!("{PIECES_MODEL}#Material{index}/std"));
    commands.insert_resource(Look {
        meshes: [0, 1].map(|piece| [0, 1].map(|primitive| mesh(piece, primitive))),
        materials: [0, 1].map(material),
    });
}

fn dress(
    mut commands: Commands,
    assets: Res<AssetServer>,
    look: Res<Look>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    pieces: Query<(Entity, &Piece), Added<Piece>>,
) {
    for (entity, &Piece(number)) in &pieces {
        if assets.load_state(&look.meshes[number][0]).is_failed() {
            let grey = materials.add(Color::srgb(0.5, 0.5, 0.5));
            let shape = meshes.add(Cuboid::from_size(PIECES[number].1));
            commands.entity(entity).insert((Mesh3d(shape), MeshMaterial3d(grey)));
            continue;
        }
        commands.entity(entity).with_children(|piece| {
            for (mesh, material) in look.meshes[number].iter().zip(&look.materials) {
                piece.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone())));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Beside the bench of a street that goes towards `-z`, as the bike rides past it.
    #[test]
    fn a_bike_that_only_brushes_the_bench_does_not_come_at_it() {
        let bench = Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        let beside = Vec3::new(0.5, 0.5, 0.0);
        assert!(closing_speed(&bench, BENCH_SIZE.xz() / 2.0, beside, Vec3::NEG_Z * 14.0) < 0.01);
    }

    #[test]
    fn a_bike_that_rides_straight_at_the_bench_comes_at_its_whole_speed() {
        let ahead = Vec3::new(0.0, 0.5, 2.0);
        let speed =
            closing_speed(&Transform::IDENTITY, BENCH_SIZE.xz() / 2.0, ahead, Vec3::NEG_Z * 14.0);
        assert!((speed - 14.0).abs() < 0.01, "{speed}");
    }
}
