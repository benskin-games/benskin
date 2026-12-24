//! What flies off the player's bike when a part breaks: shards, and sometimes a whole part.

use avian3d::prelude::LinearVelocity;
use benskin_sim::parts::Part;
use bevy::prelude::*;
use fastrand::Rng;

use crate::{
    bike::Bike,
    ground::Shape,
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN, SHEET_METAL},
};

/// Shards of one break.
const SHARDS: u8 = 7;
/// Size of a shard, in metres. Larger than the real ones, so the player sees them behind a moving
/// bike.
const SHARD: Vec3 = Vec3::new(0.12, 0.03, 0.08);
/// How fast a shard flies off to each side and up, and a whole part to the left and up, in metres
/// per second.
const SCATTER: Vec3 = Vec3::new(2.6, 3.8, 1.5);
const THROW: Vec3 = Vec3::new(-2.2, 4.0, 0.0);
/// How fast pieces turn, in radians per second.
const TUMBLE: f32 = 9.0;
/// How long a piece stays, in seconds.
const PIECE_SECONDS: f32 = 4.0;
const GRAVITY: f32 = 9.81;
/// The same seed always gives the same shards.
const SEED: u64 = 69;

/// A part broke, and this flies off.
#[derive(Message)]
pub(crate) struct Thrown {
    pub(crate) part: Part,
    pub(crate) whole: Option<Lost>,
}

/// A part that the bike lost.
pub(crate) struct Lost {
    pub(crate) mesh: Mesh3d,
    pub(crate) paint: MeshMaterial3d<StandardMaterial>,
    /// Where the middle of the mesh is.
    pub(crate) middle: Vec3,
}

/// A piece that flew off the bike.
#[derive(Component)]
pub struct Piece {
    velocity: Vec3,
    /// In seconds.
    age: f32,
}

/// What a shard of this part is made of.
fn color(part: Part) -> Color {
    match part {
        Part::Headlamp => CREAM,
        Part::Wheel | Part::Mudguard => SHEET_METAL,
        // The foam under the cover.
        Part::Seat => RIPE_PLANTAIN,
        Part::Mirror => CHARCOAL,
    }
}

/// Where this part is on the bike, seen from its middle, in metres.
fn origin(part: Part) -> Vec3 {
    match part {
        Part::Headlamp => Vec3::new(0.0, 0.3, -0.6),
        Part::Wheel => Vec3::new(0.0, -0.2, -0.7),
        Part::Mudguard => Vec3::new(0.0, 0.1, -0.7),
        Part::Seat => Vec3::new(0.0, 0.2, 0.4),
        Part::Mirror => Vec3::new(-0.3, 0.6, -0.3),
    }
}

pub(crate) fn spawn(
    mut commands: Commands,
    mut thrown: MessageReader<Thrown>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut dice: Local<Option<Rng>>,
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
) {
    let (place, ridden) = *bike;
    let dice = dice.get_or_insert_with(|| Rng::with_seed(SEED));
    for Thrown { part, whole } in thrown.read() {
        let at = place.transform_point(origin(*part));
        // One mesh and one paint, so the shards cost one draw call.
        let shard = Mesh3d(meshes.add(Cuboid::from_size(SHARD)));
        let paint = MeshMaterial3d(materials.add(color(*part)));
        for _ in 0..SHARDS {
            let mut side = || dice.f32() * 2.0 - 1.0;
            let push = SCATTER * Vec3::new(side(), 0.75 + 0.25 * side(), side());
            let turn = Quat::from_euler(EulerRot::XYZ, 3.0 * side(), 3.0 * side(), 0.0);
            commands.spawn((
                Name::new("Shard"),
                Piece { velocity: ridden.0 + place.rotation * push, age: 0.0 },
                shard.clone(),
                paint.clone(),
                Transform::from_translation(at)
                    .with_rotation(turn)
                    .with_scale(Vec3::splat(0.6 + 0.4 * side().abs())),
            ));
        }
        if let Some(Lost { mesh, paint, middle }) = whole {
            commands
                .spawn((
                    Name::new("Lost part"),
                    Piece { velocity: ridden.0 + place.rotation * THROW, age: 0.0 },
                    Transform::from_translation(at).with_rotation(place.rotation),
                    Visibility::default(),
                ))
                .with_child((mesh.clone(), paint.clone(), Transform::from_translation(-*middle)));
        }
    }
}

pub(crate) fn fly(
    mut commands: Commands,
    time: Res<Time>,
    shape: Res<Shape>,
    mut pieces: Query<(Entity, &mut Piece, &mut Transform)>,
) {
    let seconds = time.delta_secs();
    for (entity, mut piece, mut place) in &mut pieces {
        piece.age += seconds;
        if piece.age > PIECE_SECONDS {
            commands.entity(entity).despawn();
            continue;
        }
        let Vec3 { x, z, .. } = place.translation;
        if place.translation.y <= shape.0.height(x, z) + 0.05 {
            continue;
        }
        piece.velocity.y -= GRAVITY * seconds;
        place.translation += piece.velocity * seconds;
        place.rotate_x(TUMBLE * seconds);
    }
}
