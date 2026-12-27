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

/// Where the wide part of a tricycle starts and ends, behind the middle of the bike, how high it is, and how
/// far its middle is above that of the bike, in metres. The ground never touches it.
const CABIN: (f32, f32) = (-0.45, 1.72);
const BOX: (f32, f32) = (0.59, 2.31);
const CABIN_HIGH: f32 = 0.5;
const CABIN_UP: f32 = 0.12;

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

/// The solid body of this kind of bike, with a load of this width this far behind its middle, in metres.
pub(crate) fn collider_with_a_load(width: f32, behind: f32, kind: BikeKind) -> Collider {
    let longer = kind.longer();
    let mut parts = vec![(Vec3::ZERO, Quat::IDENTITY, longer_collider(longer))];
    if width > SIZE.x {
        let load = Collider::cuboid(width, LOAD.y, LOAD.z);
        parts.push((Vec3::Z * (behind + longer), Quat::IDENTITY, load));
    }
    if kind.width() > SIZE.x {
        let (from, to) = if kind.has_a_box() { BOX } else { CABIN };
        let cabin = Collider::cuboid(kind.width(), CABIN_HIGH, to - from);
        parts.push((Vec3::new(0.0, CABIN_UP, f32::midpoint(from, to)), Quat::IDENTITY, cabin));
    }
    if parts.len() == 1 { longer_collider(longer) } else { Collider::compound(parts) }
}

/// The bike of the player, as the rules know it. The other riders all ride the usual one.
pub(crate) fn kind_of(fitted: Option<&Fitted>) -> BikeKind {
    fitted.map(|fitted| fitted.0.rides()).unwrap_or_default()
}

/// Half the width of what this bike hits people with, in metres.
pub(crate) fn half_width(kind: BikeKind) -> f32 {
    kind.width().max(SIZE.x) / 2.0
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
