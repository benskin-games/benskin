//! Potholes, puddles and goats: the hazards on the street.

use avian3d::prelude::*;
use benskin_sim::{
    crash::Obstacle,
    hazard::{goat_shock, pothole_kick},
    lying::Lying,
    noise::Reaction,
    slip,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Motorbike},
    floored::Floored,
    footing::Footing,
    ground::Shape,
    noise::{self, Hears},
    parts::Obstructs,
    springs::{Sprung, Swallowed},
    stir::Wades,
    street,
};

/// Size of a pothole, in metres.
pub const POTHOLE_SIZE: Vec3 = Vec3::new(1.2, 0.2, 1.0);
/// Size of a puddle, in metres.
pub const PUDDLE_SIZE: Vec3 = Vec3::new(3.0, 0.2, 4.0);
/// Size of a goat, in metres.
pub const GOAT_SIZE: Vec3 = Vec3::new(1.0, 0.8, 0.4);

/// A hole in the road that shakes the bike.
#[derive(Component)]
pub struct Pothole;

/// A stretch of water that takes the bike's grip.
#[derive(Component)]
pub struct Puddle;

/// An animal that walks across the street. A bike knocks it over, and it runs once it is up again.
#[derive(Component)]
#[require(Obstructs(Obstacle::Animal), Wades { strength: 0.3, stride: 0.3 })]
pub struct Goat;

/// A bumped goat. It runs until it leaves the street, and nobody bumps it twice.
#[derive(Component)]
pub(crate) struct Running {
    /// To which side it runs: -1 or 1.
    away: f32,
}

/// In metres per second.
const WALKING_SPEED: f32 = 1.2;
/// In metres per second.
const RUNNING_SPEED: f32 = 6.0;
/// A softer push only frightens a goat, in metres per second.
const SOFT: f32 = 0.8;
/// How it slides after a harder one: share of what the bike lost, and to the side in metres per second.
const SLIDES: (f32, f32) = (1.5, 2.8);
/// A goat on the ground gets up before a bike that comes this close, in metres.
const HURRIES: f32 = 9.0;
/// A slower bike does not frighten it, in metres per second.
const COMES: f32 = 2.0;
/// Share of its walk that a goat keeps while a noise makes it stand still.
const STANDS: f32 = 0.01;
/// How far from the middle of the street a goat turns back, in metres.
const TURNING_POINT: f32 = 5.0;

/// Lets the hazards act on the bike, and the goats walk.
pub struct HazardPlugin;

impl Plugin for HazardPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(hit_pothole).add_observer(bump_goat).add_systems(
            FixedUpdate,
            (lie_there, turn_back, stay_on_the_ground, leave_the_street).chain(),
        );
    }
}

/// A pothole centred at `x`, `z` on the ground.
pub fn pothole(x: f32, z: f32) -> impl Bundle {
    (
        Name::new("Pothole"),
        Pothole,
        RigidBody::Static,
        Collider::cuboid(POTHOLE_SIZE.x, POTHOLE_SIZE.y, POTHOLE_SIZE.z),
        Sensor,
        CollisionEventsEnabled,
        Transform::from_xyz(x, 0.0, z),
    )
}

/// A puddle centred at `x`, `z` on the ground.
pub fn puddle(x: f32, z: f32) -> impl Bundle {
    (
        Name::new("Puddle"),
        Puddle,
        RigidBody::Static,
        Collider::cuboid(PUDDLE_SIZE.x, PUDDLE_SIZE.y, PUDDLE_SIZE.z),
        Sensor,
        CollidingEntities::default(),
        Transform::from_xyz(x, 0.0, z),
    )
}

/// A goat centred at `x`, `z`, standing on the ground.
pub fn goat(x: f32, z: f32) -> impl Bundle {
    (
        Name::new("Goat"),
        Goat,
        RigidBody::Kinematic,
        LinearVelocity(Vec3::X * WALKING_SPEED),
        Collider::cuboid(GOAT_SIZE.x, GOAT_SIZE.y, GOAT_SIZE.z),
        Sensor,
        CollisionEventsEnabled,
        Transform::from_xyz(x, GOAT_SIZE.y / 2.0, z),
    )
}

type Moving = (&'static Transform, &'static mut LinearVelocity);
/// How it is sprung, and what the springs of the player's bike take.
type OnSprings = (&'static Sprung, Option<&'static mut Swallowed>);
type CalmGoat = (With<Goat>, Without<Running>);

/// Only throws the bike up, as far as its springs let it: landing gives the client the second jolt.
fn hit_pothole(
    hit: On<CollisionStart>,
    potholes: Query<&Transform, With<Pothole>>,
    mut bikes: Query<(Moving, OnSprings), With<Motorbike>>,
) {
    let Ok(pothole) = potholes.get(hit.collider1) else { return };
    let Ok(((bike, mut velocity), (sprung, swallowed))) = bikes.get_mut(hit.collider2) else {
        return;
    };
    let speed = velocity.dot(bike::heading(bike));
    // A thrown bike can fall back on the pothole it is leaving. That is not a second hit.
    if (pothole.translation - bike.translation).dot(bike::heading(bike) * speed) > 0.0 {
        let (kick, held) = sprung.0.split(pothole_kick(speed));
        velocity.y = kick;
        if let Some(mut swallowed) = swallowed {
            *swallowed = Swallowed::from_a_hole(kick, held);
        }
    }
}

fn bump_goat(
    hit: On<CollisionStart>,
    mut commands: Commands,
    mut goats: Query<Moving, CalmGoat>,
    mut bikes: Query<Moving, (With<Motorbike>, Without<Goat>)>,
) {
    let Ok((goat, mut escape)) = goats.get_mut(hit.collider1) else { return };
    let Ok((bike, mut velocity)) = bikes.get_mut(hit.collider2) else { return };
    let forward = bike::heading(bike);
    let shock = goat_shock(velocity.dot(forward));
    velocity.0 -= forward * shock;
    let away = (goat.translation.x - bike.translation.x).signum();
    let mut body = commands.entity(hit.collider1);
    body.insert(Running { away });
    if shock.abs() > SOFT {
        let thrown = forward * shock * SLIDES.0 + Vec3::X * away * SLIDES.1;
        let lying = Lying::animal((7.0 * shock.abs()).fract());
        body.insert(Floored { seconds: 0.0, thrown, lying });
    } else {
        escape.x = RUNNING_SPEED * away;
    }
}

/// What a goat gets that is thrown this way: it lies there, and then runs until it is off the street.
pub(crate) fn knocked_over(thrown: Vec3, lying: Lying) -> impl Bundle {
    (Running { away: 1.0_f32.copysign(thrown.x) }, Floored { seconds: 0.0, thrown, lying })
}

type Fallen = (
    Entity,
    &'static Transform,
    &'static Running,
    &'static mut Floored,
    &'static mut LinearVelocity,
);
type OtherBike = (With<Motorbike>, Without<Goat>);

/// A goat that a bike knocked over slides, lies there for a while, gets up and runs.
fn lie_there(
    mut commands: Commands,
    time: Res<Time>,
    bikes: Query<(&Transform, &LinearVelocity), OtherBike>,
    mut goats: Query<Fallen, With<Goat>>,
) {
    for (goat, place, running, mut floored, mut velocity) in &mut goats {
        let comes = |(bike, speed): (&Transform, &LinearVelocity)| {
            let way = place.translation - bike.translation;
            way.length() < HURRIES && speed.dot(way.normalize_or_zero()) > COMES
        };
        floored.seconds += time.delta_secs();
        if bikes.iter().any(comes) {
            floored.seconds = floored.lying.hurries(floored.seconds);
        }
        velocity.0 = floored.thrown * Lying::slides(floored.seconds);
        if floored.is_over() {
            velocity.0 = Vec3::X * RUNNING_SPEED * running.away;
            commands.entity(goat).remove::<Floored>();
        }
    }
}

type OnItsFeet = (With<Goat>, Without<Floored>);
type AnyGoat =
    (&'static Transform, &'static mut LinearVelocity, Has<Running>, Option<&'static Hears>);

/// A calm goat turns back at the side of the street. Every goat is slower on wet ground.
///
/// A noise makes one stand still or run away from it, but never off the street.
pub(crate) fn turn_back(time: Res<Time>, footing: Footing, mut goats: Query<AnyGoat, OnItsFeet>) {
    let ground = footing.now();
    for (transform, mut velocity, runs, hears) in &mut goats {
        let careful = slip::on_foot(ground.grip(transform.translation));
        let x = transform.translation.x;
        let is_off = x.abs() > TURNING_POINT;
        let pace = match hears.map_or(1.0, |hears| hears.0.pace()) {
            // It still knows which way it goes when it stands still.
            pace if pace < 1.0 || (is_off && pace > 1.0) => STANDS,
            pace => pace,
        };
        let flees = noise::begins(hears, time.delta_secs())
            .filter(|alert| !runs && alert.reaction == Reaction::Flees);
        if let Some(alert) = flees {
            velocity.x = WALKING_SPEED.copysign(x - alert.at.0);
        }
        if !runs && is_off && pace == 1.0 {
            velocity.x = -WALKING_SPEED.copysign(x) * careful;
        } else if velocity.x != 0.0 {
            let speed = if runs { RUNNING_SPEED } else { WALKING_SPEED * pace };
            velocity.x = (speed * careful).copysign(velocity.x);
        }
    }
}

pub(crate) fn stay_on_the_ground(shape: Res<Shape>, mut goats: Query<&mut Transform, With<Goat>>) {
    for mut goat in &mut goats {
        let Vec3 { x, z, .. } = goat.translation;
        goat.translation.y = shape.0.height(x, z) + GOAT_SIZE.y / 2.0;
    }
}

type UpAndRunning = (With<Running>, Without<Floored>);

fn leave_the_street(mut commands: Commands, goats: Query<(Entity, &Transform), UpAndRunning>) {
    for (goat, transform) in &goats {
        if transform.translation.x.abs() > street::WIDTH / 2.0 {
            commands.entity(goat).despawn();
        }
    }
}
