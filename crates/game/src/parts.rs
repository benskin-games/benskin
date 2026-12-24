//! The parts of the player's bike that break, and the workshop that repairs them. Their rule is in
//! `benskin_sim::parts`.

use avian3d::prelude::*;
use benskin_sim::{
    map,
    parts::{self, Broken, Part},
};
use bevy::prelude::*;
use fastrand::Rng;

use crate::{
    bike::Bike,
    client::Client,
    ground::Shape,
    purse::{self, Purse, Stop},
    runaway::Prices,
};

/// Size of the workshop, in metres.
pub const WORKSHOP_SIZE: Vec3 = Vec3::new(4.28, 3.74, 5.8);
/// How far its middle is behind the place where the driver stops, in metres.
pub(crate) const WORKSHOP_BEHIND: f32 = 0.64;
/// Where the workshop is on the ground, in metres.
pub const WORKSHOP: Vec2 = Vec2::new(map::WORKSHOP.0, map::WORKSHOP.1);

/// One hit shakes the bike several times. Only the first one breaks something for this long, in
/// seconds.
const ONE_HIT: f32 = 1.0;
/// The same seed always gives the same luck.
const SEED: u64 = 69;

/// The broken parts of the player's bike.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Damage(pub Broken);

/// The workshop beside the street.
#[derive(Component)]
pub struct Workshop;

/// A hit broke this part.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartBroke(pub Part);

/// Decides which hits break something.
#[derive(Resource)]
struct Luck(Rng);

/// Breaks parts, and lets the player repair them.
pub struct PartsPlugin;

impl Plugin for PartsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Luck(Rng::with_seed(SEED)))
            .add_message::<PartBroke>()
            .add_systems(Startup, build_the_workshop.in_set(crate::Builds::Workshop))
            .add_systems(FixedUpdate, (take_hits, repair).chain().after(purse::end_the_day));
    }
}

fn build_the_workshop(mut commands: Commands, shape: Res<Shape>) {
    let Vec2 { x, y: z } = WORKSHOP;
    let solid = Collider::cuboid(WORKSHOP_SIZE.x, WORKSHOP_SIZE.y, WORKSHOP_SIZE.z);
    commands.spawn((
        Name::new("Workshop"),
        Workshop,
        RigidBody::Static,
        Collider::compound(vec![(Vec3::NEG_X * WORKSHOP_BEHIND, Quat::IDENTITY, solid)]),
        Transform::from_xyz(x, shape.0.height(x, z) + WORKSHOP_SIZE.y / 2.0 - 0.1, z),
        Visibility::default(),
    ));
}

/// The bike feels the same jolts as the client.
fn take_hits(
    time: Res<Time>,
    bike: Single<(&LinearVelocity, &mut Damage), With<Bike>>,
    mut luck: ResMut<Luck>,
    mut broke: MessageWriter<PartBroke>,
    mut last_velocity: Local<Vec3>,
    mut spared: Local<f32>,
) {
    let (velocity, mut damage) = bike.into_inner();
    let jolt = velocity.distance(*last_velocity);
    *last_velocity = velocity.0;
    *spared -= time.delta_secs();
    if *spared > 0.0 || !parts::is_hard(jolt) {
        return;
    }
    *spared = ONE_HIT;
    let Some(part) = Part::broken_by(jolt, luck.0.f32(), luck.0.f32()) else { return };
    if !damage.0.has(part) {
        damage.0 = damage.0.with(part);
        broke.write(PartBroke(part));
        info!("a hard hit broke a part: {part:?}");
    }
}

/// A client on board waits, as at the kiosk.
pub(crate) fn repair(
    time: Res<Time>,
    prices: Res<Prices>,
    bike: Single<(&Transform, &LinearVelocity, &mut Damage), With<Bike>>,
    mut purse: ResMut<Purse>,
    mut clients: Query<&mut Client>,
    mut stop: Local<Stop>,
) {
    let (place, velocity, mut damage) = bike.into_inner();
    if !stop.is_served((place, velocity), WORKSHOP, time.delta_secs()) {
        return;
    }
    let mut visit = None;
    purse.update(|wallet| visit = damage.0.repair(wallet, &prices.0));
    if let Some(visit) = visit {
        clients.iter_mut().for_each(|mut client| client.comfort_mut().wait(visit.delay));
        info!("the workshop repaired the bike for {} FCFA", visit.repair);
    }
}
