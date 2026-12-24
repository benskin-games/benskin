//! Speed bumps: where they lie, and what a bike rides over. `bumps_view.rs` draws them.

use std::f32::consts::FRAC_PI_2;

use avian3d::prelude::*;
use benskin_sim::{
    crash::Obstacle,
    map::{BumpKind, SpeedBump},
};
use bevy::prelude::*;

use crate::{
    ground::{Shape, Town},
    parts::Obstructs,
};

/// How long the slope is that a bike rides over, in metres. The tyres and the springs of a bike
/// round a short block of rubber off.
const RIDDEN_OVER_RUBBER: f32 = 0.9;
/// The hump of asphalt goes down over this length at each side of the road, in metres.
pub(crate) const SIDE_SLOPE: f32 = 0.7;

/// A bump that shakes the passenger.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Obstructs(Obstacle::Road))]
pub struct Bump(pub BumpKind);

/// Puts the speed bumps of the map on the streets.
pub(crate) fn spawn(mut commands: Commands, shape: Res<Shape>, town: Res<Town>) {
    for &SpeedBump { kind, at: (x, z), is_across } in &town.0.bumps {
        let turn = if is_across { FRAC_PI_2 } else { 0.0 };
        commands.spawn((
            Name::new("Bump"),
            Bump(kind),
            RigidBody::Static,
            collider(kind),
            Transform::from_xyz(x, shape.0.rim(x, z), z).with_rotation(Quat::from_rotation_y(turn)),
        ));
    }
}

/// Radius of the lying cylinder whose top has this height and length above the road.
pub(crate) fn radius(height: f32, length: f32) -> f32 {
    (length * length / 4.0 + height * height) / (2.0 * height)
}

/// What the bike rides over: the top of a lying cylinder.
pub(crate) fn collider(kind: BumpKind) -> Collider {
    let (length, width) = match kind {
        BumpKind::Built => (kind.length(), SpeedBump::WIDTH - SIDE_SLOPE),
        BumpKind::Laid => (RIDDEN_OVER_RUBBER, SpeedBump::WIDTH),
    };
    let radius = radius(kind.height(), length);
    let top = Vec3::Y * (kind.height() - radius);
    let lying = Quat::from_rotation_z(FRAC_PI_2);
    Collider::compound(vec![(top, lying, Collider::cylinder(radius, width))])
}
