//! Potholes, puddles and goats: the hazards on the street.

use bevy::prelude::*;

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

/// An animal that walks across the street and runs when hit.
#[derive(Component)]
pub struct Goat;

/// A pothole centred at `x`, `z` on the ground.
pub fn pothole(x: f32, z: f32) -> impl Bundle {
    (Name::new("Pothole"), Pothole, Transform::from_xyz(x, 0.0, z))
}

/// A puddle centred at `x`, `z` on the ground.
pub fn puddle(x: f32, z: f32) -> impl Bundle {
    (Name::new("Puddle"), Puddle, Transform::from_xyz(x, 0.0, z))
}

/// A goat centred at `x`, `z`, standing on the ground.
pub fn goat(x: f32, z: f32) -> impl Bundle {
    (Name::new("Goat"), Goat, Transform::from_xyz(x, GOAT_SIZE.y / 2.0, z))
}
