//! The edge of the ground: a bank of earth all around it, so that no bike rides off it.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{
    ground::Town,
    travel::{MapStage, OnEachMap},
};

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
        app.on_each_map(MapStage::Now, || spawn.in_set(crate::Builds::Edge));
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

fn spawn(mut commands: Commands, town: Res<Town>) {
    for (from, to) in town.0.outline() {
        commands.spawn((
            Name::new("Bank"),
            Bank,
            RigidBody::Static,
            Collider::cuboid(1.0, 1.0, 1.0),
            side(Vec2::new(from.0, from.1), Vec2::new(to.0, to.1)),
        ));
    }
}
