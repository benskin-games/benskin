//! The ground: for now, one flat box.

use avian3d::prelude::*;
use benskin_sim::relief::Relief;
use bevy::prelude::*;

use crate::street;

/// Length of a piece along the street, in metres.
pub const PIECE_LENGTH: f32 = street::HALF_LENGTH * 2.0;

/// The shape of the ground. Without one, the game uses the uneven ground of the street.
#[derive(Resource, Clone)]
pub struct Shape(pub Relief);

impl Default for Shape {
    fn default() -> Self {
        Self(street::relief())
    }
}

/// A piece of the ground everything rests on. Its origin is the middle of the piece, at height 0.
#[derive(Component)]
pub struct Ground;

/// Spawns the ground.
pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shape>().add_systems(Startup, spawn);
    }
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        Name::new("Ground"),
        Ground,
        RigidBody::Static,
        Collider::cuboid(street::WIDTH, 1.0, PIECE_LENGTH),
        Transform::from_xyz(0.0, -0.5, 0.0),
    ));
}
