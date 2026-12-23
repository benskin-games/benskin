//! Arcade handling: grip is forced, so the bike goes where it points.

use avian3d::prelude::*;
use benskin_sim::hazard;
use bevy::prelude::*;

use crate::{ground::Shape, hazard::Puddle};

const TOP_SPEED: f32 = 14.0;
const ACCELERATION: f32 = 10.0;
const COASTING: f32 = 4.0;
const TURN_RATE: f32 = 1.9;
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

/// The rider's bike.
#[derive(Component)]
#[require(HeldStill)]
pub struct Bike;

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
fn collider() -> Collider {
    let radius = SIZE.x / 2.0;
    let front = Vec3::new(0.0, radius - SIZE.y / 2.0, radius - SIZE.z / 2.0);
    Collider::capsule_endpoints(radius, front, front.with_z(-front.z))
}

fn spawn(mut commands: Commands, shape: Res<Shape>) {
    commands.spawn((
        Name::new("Bike"),
        Bike,
        RigidBody::Dynamic,
        collider(),
        // Only `drive` and `pitch` turn the bike: a slope under one wheel never steers it.
        LockedAxes::ROTATION_LOCKED,
        Transform::from_xyz(0.0, shape.0.height(0.0, 0.0) + SIZE.y / 2.0 + 0.05, 0.0),
        Visibility::default(),
    ));
}

/// Where the bike goes: its forward direction without its pitch.
pub(crate) fn heading(bike: &Transform) -> Vec3 {
    Vec3::Y.cross(*bike.right())
}

/// Next forward speed, moving towards what the throttle asks for.
fn next_speed(current: f32, throttle: f32, seconds: f32) -> f32 {
    let target = throttle.clamp(-0.3, 1.0) * TOP_SPEED;
    let rate = if throttle == 0.0 { COASTING } else { ACCELERATION };
    towards(target, current, rate * seconds)
}

fn towards(target: f32, current: f32, step: f32) -> f32 {
    current + (target - current).clamp(-step, step)
}

impl HeldStill {
    /// Next forward speed under the brake: first a stop, then a short wait, then the reverse.
    fn brake(&mut self, current: f32, throttle: f32, seconds: f32) -> f32 {
        if self.0 >= STILL_BEFORE_REVERSE {
            return next_speed(current, throttle, seconds);
        }
        let speed = towards(0.0, current, ACCELERATION * seconds);
        if speed == 0.0 {
            self.0 += seconds;
        }
        speed
    }
}

pub(crate) fn drive(
    controls: Res<Controls>,
    time: Res<Time>,
    mut bikes: Query<
        (Entity, &Transform, &mut LinearVelocity, &mut AngularVelocity, &mut HeldStill),
        With<Bike>,
    >,
    puddles: Query<&CollidingEntities, With<Puddle>>,
) {
    let seconds = time.delta_secs();
    for (bike, transform, mut velocity, mut spin, mut still) in &mut bikes {
        let forward = heading(transform);
        let right = *transform.right();
        let current = velocity.dot(forward);
        let speed = if controls.throttle < 0.0 {
            still.brake(current, controls.throttle, seconds)
        } else {
            still.0 = 0.0;
            next_speed(current, controls.throttle, seconds)
        };
        let fall = velocity.y;
        let wet = puddles.iter().any(|touching| touching.contains(&bike));
        let sideways = if wet { hazard::slide(velocity.dot(right), seconds) } else { 0.0 };
        velocity.0 = forward * speed + right * sideways;
        velocity.y = fall;
        spin.0 = Vec3::Y * controls.steer * TURN_RATE * (speed / TOP_SPEED * 3.0).clamp(-1.0, 1.0);
    }
}

/// Lays both wheels on the ground. Only the pitch changes, so the bike never falls over.
fn pitch(shape: Res<Shape>, time: Res<Time>, mut bikes: Query<&mut Transform, With<Bike>>) {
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
