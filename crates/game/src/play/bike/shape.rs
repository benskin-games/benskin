//! How long a bike is: what touches it, and where its two wheels are. The driver and the front wheel are
//! always at the same place, and a longer bike only goes further back.

use avian3d::prelude::Collider;
use benskin_sim::bike_kind::BikeKind;
use bevy::prelude::*;

use super::{Fitted, SIZE, WHEELBASE, heading};
use crate::ground::Shape;

/// Height and length of what touches another bike in a load wider than the bike, in metres. It is
/// low on purpose: a bike only touches another one at the height of its own collider.
const LOAD: Vec3 = Vec3::new(0.0, 0.3, 0.5);

/// Rounded front and back, like wheels: a box would stop dead at a speed bump.
pub(crate) fn collider() -> Collider {
    longer_collider(0.0)
}

/// The same with a rear wheel this much further back, in metres.
fn longer_collider(longer: f32) -> Collider {
    let radius = SIZE.x / 2.0;
    let front = Vec3::new(0.0, radius - SIZE.y / 2.0, radius - SIZE.z / 2.0);
    Collider::capsule_endpoints(radius, front, front.with_z(longer - front.z))
}

/// The same with a load of this width, this far behind the middle of the bike, in metres.
pub(crate) fn collider_with_a_load(width: f32, behind: f32, longer: f32) -> Collider {
    if width <= SIZE.x {
        return longer_collider(longer);
    }
    let load = Collider::cuboid(width, LOAD.y, LOAD.z);
    let bike = (Vec3::ZERO, Quat::IDENTITY, longer_collider(longer));
    Collider::compound(vec![bike, (Vec3::Z * (behind + longer), Quat::IDENTITY, load)])
}

/// The bike of the player, as the rules know it. The other riders all ride the usual one.
pub(crate) fn kind_of(fitted: Option<&Fitted>) -> BikeKind {
    fitted.map(|fitted| fitted.0.rides()).unwrap_or_default()
}

/// Where its front wheel and its rear one are, at the height of the middle of the bike.
pub(crate) fn wheels(bike: &Transform, kind: BikeKind) -> [Vec3; 2] {
    let half = WHEELBASE / 2.0;
    [half, -half - kind.longer()].map(|ahead| bike.translation + heading(bike) * ahead)
}

/// How steep the ground is under the two wheels, in radians.
pub(crate) fn slope_under(shape: &Shape, bike: &Transform, kind: BikeKind) -> f32 {
    let [front, rear] = wheels(bike, kind);
    let (middle, ahead) = (front.midpoint(rear), heading(bike));
    shape.0.climb(middle.x, middle.z, (ahead.x, ahead.z), WHEELBASE + kind.longer())
}
