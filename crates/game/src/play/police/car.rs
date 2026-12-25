//! The service car of an honest officer. It stands beside the road and stops a bike, like every other
//! car. `show::officers` draws it.

use avian3d::prelude::*;
use benskin_sim::{checkpoint::Officer, crash::Obstacle};
use bevy::prelude::*;

use super::{BESIDE, Check};
use crate::{ground::Shape, parts::Obstructs};

/// Where its middle is: from the middle of the road, and before the line, in metres.
pub(crate) const PLACE: (f32, f32) = (BESIDE, -2.1);
/// Its width, height and length, as the model has them, in metres.
const SIZE: Vec3 = Vec3::new(1.85, 1.55, 4.4);
/// How far it goes into the ground, so that no bike gets under it on a slope, in metres.
const FOOT: f32 = 0.3;

/// The solid part of the car. It leaves with its check.
#[derive(Component, Debug)]
pub struct ServiceCar;

pub(super) fn park(
    check: On<Add<Check>>,
    mut commands: Commands,
    shape: Res<Shape>,
    checks: Query<(&Check, &Transform)>,
) {
    let Ok((it, line)) = checks.get(check.entity) else { return };
    if it.officer() != Officer::Honest {
        return;
    }
    let (x, z) = (PLACE.0 * it.side(), PLACE.1);
    let there = line.transform_point(Vec3::new(x, 0.0, z));
    let height = shape.0.height(there.x, there.z) - line.translation.y;
    let middle = Vec3::Y * (SIZE.y - FOOT) / 2.0;
    let solid = Collider::cuboid(SIZE.x, SIZE.y + FOOT, SIZE.z);
    commands.spawn((
        Name::new("Solid police car"),
        ServiceCar,
        ChildOf(check.entity),
        Obstructs(Obstacle::Vehicle),
        RigidBody::Static,
        Collider::compound(vec![(middle, Quat::IDENTITY, solid)]),
        Transform::from_xyz(x, height, z),
    ));
}
