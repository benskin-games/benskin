//! A grey-box street with speed bumps, potholes, puddles and goats.

use std::f32::consts::FRAC_PI_2;

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::hazard::{goat, pothole, puddle};

/// Half the length of the ground, in metres.
pub const HALF_LENGTH: f32 = 300.0;
/// Width of the ground, in metres.
pub const WIDTH: f32 = 60.0;
/// Length of a bump across the street, in metres.
pub const BUMP_LENGTH: f32 = 8.0;
/// Radius of the cylinder whose top sticks out of the ground, in metres.
pub const BUMP_RADIUS: f32 = 3.25;

const BUMP_HEIGHT: f32 = 0.1;

/// The ground everything rests on.
#[derive(Component)]
pub struct Ground;

/// A bump that shakes the passenger.
#[derive(Component)]
pub struct Bump;

/// Spawns the street.
pub struct StreetPlugin;

impl Plugin for StreetPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn);
    }
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        Name::new("Ground"),
        Ground,
        RigidBody::Static,
        Collider::cuboid(WIDTH, 1.0, HALF_LENGTH * 2.0),
        Transform::from_xyz(0.0, -0.5, 0.0),
    ));
    for z in [-60.0, -95.0, -130.0] {
        commands.spawn((
            Name::new("Bump"),
            Bump,
            RigidBody::Static,
            Collider::cylinder(BUMP_RADIUS, BUMP_LENGTH),
            Transform::from_xyz(0.0, BUMP_HEIGHT - BUMP_RADIUS, z)
                .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
        ));
    }
    // The middle stays clear until z = -175: the tests ride there to judge one thing at a time.
    for (x, z) in [(1.6, -35.0), (-1.6, -78.0), (-1.4, -112.0), (0.0, -190.0), (1.5, -225.0)] {
        commands.spawn(pothole(x, z));
    }
    for (x, z) in [(2.2, -48.0), (-2.3, -85.0), (0.5, -205.0), (-1.5, -250.0)] {
        commands.spawn(puddle(x, z));
    }
    for (x, z) in [(-4.0, -180.0), (3.0, -215.0), (-2.0, -265.0)] {
        commands.spawn(goat(x, z));
    }
}
