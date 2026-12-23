//! The edge of the ground: a bank of earth all around it, so that no bike rides off it.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::street;

/// How far the bank reaches over the ground, in metres. As much hangs over the void.
pub const REACH: f32 = 1.0;
/// Height of the bank above height 0, in metres. A pothole throws a bike far less high.
pub const HEIGHT: f32 = 1.4;
/// How far the bank goes under height 0, in metres: lower than any hole.
const FOOT: f32 = 0.6;

/// One side of the bank: a box as large as its scale.
#[derive(Component)]
pub struct Bank;

/// Spawns the bank.
pub struct EdgePlugin;

impl Plugin for EdgePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn);
    }
}

/// The side of the bank between two corners of the ground: its middle and its size.
fn side(from: Vec2, to: Vec2) -> Transform {
    let middle = from.midpoint(to);
    let size = (to - from).abs() + 2.0 * REACH;
    Transform::from_xyz(middle.x, (HEIGHT - FOOT) / 2.0, middle.y).with_scale(Vec3::new(
        size.x,
        HEIGHT + FOOT,
        size.y,
    ))
}

fn spawn(mut commands: Commands) {
    let (x, z) = (street::WIDTH / 2.0, street::HALF_LENGTH);
    let corners = [Vec2::new(-x, -z), Vec2::new(x, -z), Vec2::new(x, z), Vec2::new(-x, z)];
    for (at, &corner) in corners.iter().enumerate() {
        commands.spawn((
            Name::new("Bank"),
            Bank,
            RigidBody::Static,
            Collider::cuboid(1.0, 1.0, 1.0),
            side(corner, corners[(at + 1) % corners.len()]),
        ));
    }
}
