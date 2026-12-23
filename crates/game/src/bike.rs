//! Arcade handling: grip is forced, so the bike goes where it points.

use avian3d::prelude::*;
use benskin_sim::{
    contact::Wobble,
    hazard,
    riding::{next_speed, speed_towards, turn_rate},
};
use bevy::prelude::*;

use crate::{ground::Shape, hazard::Puddle, parts::Damage};

/// How long a held brake keeps the bike still before it reverses, in seconds.
const STILL_BEFORE_REVERSE: f32 = 0.5;

/// Distance between the wheels, in metres.
pub const WHEELBASE: f32 = 1.3;
/// How fast the bike takes the slope of the ground, per second.
const PITCH_RATE: f32 = 15.0;
/// The bike never pitches further, in radians.
const MAX_PITCH: f32 = 0.35;

/// Size of the grey-box bike, in metres.
pub const SIZE: Vec3 = Vec3::new(0.6, 1.0, 1.9);

/// Any moto-taxi on the street.
#[derive(Component, Default)]
#[require(Wobbling, Driven, HeldStill)]
pub struct Motorbike;

/// The player's bike.
#[derive(Component)]
#[require(Motorbike, Damage)]
pub struct Bike;

/// What another rider asks of their bike. The player's bike follows the [`Controls`] instead.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Asked {
    /// Forward speed to reach, in metres per second.
    pub speed: f32,
    /// Whether to brake to get there.
    pub brakes: bool,
    /// Left is positive.
    pub steer: f32,
}

/// The handlebars of a bike that was just touched.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Wobbling(pub Wobble);

/// The velocity of a bike before the physics stops it at an obstacle.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Driven(pub(crate) Vec3);

/// How long the brake has kept the bike still, in seconds.
#[derive(Component, Default)]
pub(crate) struct HeldStill(f32);

/// What the player asks for, each between -1 and 1.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Controls {
    /// Forward is positive.
    pub throttle: f32,
    /// Left is positive.
    pub steer: f32,
}

/// Spawns the bike and applies the controls.
pub struct BikePlugin;

impl Plugin for BikePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Controls>()
            .add_systems(Startup, spawn)
            .add_systems(FixedUpdate, (drive, pitch).chain());
    }
}

/// Rounded front and back, like wheels: a box would stop dead at a speed bump.
pub(crate) fn collider() -> Collider {
    let radius = SIZE.x / 2.0;
    let front = Vec3::new(0.0, radius - SIZE.y / 2.0, radius - SIZE.z / 2.0);
    Collider::capsule_endpoints(radius, front, front.with_z(-front.z))
}

/// Where a bike stands at `x`, `z` on the ground, pointing towards -z.
pub(crate) fn standing(shape: &Shape, x: f32, z: f32) -> Transform {
    Transform::from_xyz(x, shape.0.height(x, z) + SIZE.y / 2.0 + 0.05, z)
}

pub(crate) fn motorbike(place: Transform, collider: Collider) -> impl Bundle {
    (
        Motorbike,
        RigidBody::Dynamic,
        collider,
        // Only `drive` and `pitch` turn the bike: a slope under one wheel never steers it.
        LockedAxes::ROTATION_LOCKED,
        place,
        Visibility::default(),
    )
}

fn spawn(mut commands: Commands, shape: Res<Shape>) {
    commands.spawn((Name::new("Bike"), Bike, motorbike(standing(&shape, 0.0, 0.0), collider())));
}

/// Where the bike goes: its forward direction without its pitch.
pub(crate) fn heading(bike: &Transform) -> Vec3 {
    Vec3::Y.cross(*bike.right())
}

/// The parts of a bike that `drive` reads and writes.
type Ridden = (
    Entity,
    &'static Transform,
    Option<&'static Asked>,
    Option<&'static Damage>,
    &'static mut LinearVelocity,
    &'static mut AngularVelocity,
    &'static mut Wobbling,
    &'static mut Driven,
    &'static mut HeldStill,
);
/// A bike far from the player only slides along the street.
type WithPhysics = (With<Motorbike>, Without<RigidBodyDisabled>);

impl HeldStill {
    /// Next forward speed under the brake: first a stop, then a short wait, then the reverse.
    fn brake(&mut self, current: f32, throttle: f32, seconds: f32) -> f32 {
        if self.0 >= STILL_BEFORE_REVERSE {
            return next_speed(current, throttle, seconds);
        }
        let speed = speed_towards(current, 0.0, true, seconds);
        if speed == 0.0 {
            self.0 += seconds;
        }
        speed
    }
}

pub(crate) fn drive(
    controls: Res<Controls>,
    time: Res<Time>,
    mut bikes: Query<Ridden, WithPhysics>,
    puddles: Query<&CollidingEntities, With<Puddle>>,
) {
    let seconds = time.delta_secs();
    for (
        bike,
        transform,
        asked,
        damage,
        mut velocity,
        mut spin,
        mut wobbling,
        mut driven,
        mut still,
    ) in &mut bikes
    {
        let broken = damage.map(|damage| damage.0).unwrap_or_default();
        let forward = heading(transform);
        let right = *transform.right();
        let current = velocity.dot(forward);
        let (speed, steer) = match asked {
            Some(asked) => {
                (speed_towards(current, asked.speed, asked.brakes, seconds), asked.steer)
            }
            None if controls.throttle < 0.0 => {
                (still.brake(current, controls.throttle, seconds), controls.steer)
            }
            None => {
                still.0 = 0.0;
                (
                    next_speed(current, controls.throttle * broken.top_speed(), seconds),
                    controls.steer,
                )
            }
        };
        let fall = velocity.y;
        let wet = puddles.iter().any(|touching| touching.contains(&bike));
        let sideways = if wet { hazard::slide(velocity.dot(right), seconds) } else { 0.0 };
        velocity.0 = forward * speed + right * sideways;
        velocity.y = fall;
        spin.0 = Vec3::Y * turn_rate(speed, steer + wobbling.0.turn() + broken.pull(speed));
        wobbling.0 = wobbling.0.later(seconds);
        driven.0 = velocity.0;
    }
}

/// Lays both wheels on the ground. Only the pitch changes, so the bike never falls over.
fn pitch(shape: Res<Shape>, time: Res<Time>, mut bikes: Query<&mut Transform, WithPhysics>) {
    let blend = 1.0 - (-PITCH_RATE * time.delta_secs()).exp();
    for mut bike in &mut bikes {
        let (yaw, pitch, _) = bike.rotation.to_euler(EulerRot::YXZ);
        let Vec3 { x, z, .. } = bike.translation;
        let ahead = heading(&bike);
        let slope = shape.0.climb(x, z, (ahead.x, ahead.z), WHEELBASE);
        let next = pitch + (slope.clamp(-MAX_PITCH, MAX_PITCH) - pitch) * blend;
        if next != pitch {
            bike.rotation = Quat::from_euler(EulerRot::YXZ, yaw, next, 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::riding::TOP_SPEED;

    use super::*;

    #[test]
    fn a_bike_that_pitches_still_heads_along_the_street() {
        let pitched = Transform::from_rotation(Quat::from_rotation_x(MAX_PITCH));
        assert!(heading(&pitched).distance(Vec3::NEG_Z) < 1e-6, "{}", heading(&pitched));
    }

    #[test]
    fn full_throttle_never_exceeds_top_speed() {
        let speed = (0..1_000).fold(0.0, |speed, _| next_speed(speed, 1.0, 0.1));
        assert!((speed - TOP_SPEED).abs() < f32::EPSILON, "speed is {speed}");
    }

    #[test]
    fn releasing_the_throttle_slows_the_bike() {
        assert!(next_speed(10.0, 0.0, 0.1) < 10.0);
    }
}
