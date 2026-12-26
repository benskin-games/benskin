//! How things stand on uneven ground, so that none hangs in the air or sinks into the earth.
//!
//! Houses stand upright on their level lots. Whatever is wide and low leans with the ground: a
//! vehicle stands on its tyres, and a table on its legs.

use benskin_sim::{
    clutter::Kept,
    map::{Building, BuildingKind, Lot, Object, ObjectKind, Vehicle, VehicleKind},
};
use bevy::prelude::*;

use crate::ground::Shape;

pub(crate) mod boats;

/// A building lower than this leans with the ground, in metres: it is a table, or goods.
const LEANS_BELOW: f32 = 2.0;

/// The part of a tyre that can touch the road, from the point under its axle: how far aside, and how
/// far ahead, in metres.
const TREAD: ([f32; 2], [f32; 5]) = ([-0.08, 0.08], [-0.2, -0.1, 0.0, 0.1, 0.2]);
/// How high the axles of a car are, in metres. The wheels of a truck are larger, and touch less.
const AXLE: f32 = 0.33;

/// Where a building stands: no corner of it hangs in the air.
pub(crate) fn building(it: &Building, shape: &Shape) -> Transform {
    // The police built their hut on the slope beside the road.
    if it.height < LEANS_BELOW || it.kind == BuildingKind::PoliceHut {
        return low(&it.area, it.towards, shape);
    }
    let (x, z) = it.area.middle();
    let corners = it.area.corners().into_iter().map(|(x, z)| shape.0.height(x, z));
    let height = corners.fold(shape.0.height(x, z), f32::min);
    Transform::from_xyz(x, height, z).with_rotation(facing(it.towards))
}

/// Where a parked vehicle stands.
pub(crate) fn vehicle(it: &Vehicle, shape: &Shape) -> Transform {
    on_its_tyres(it.kind, it.area.middle(), it.towards, |at| shape.0.height(at.0, at.1))
}

/// Where a vehicle stands: on its tyres, as level as the ground of this height lets it, and with none
/// of them in the ground.
pub(crate) fn on_its_tyres(
    kind: VehicleKind,
    at: (f32, f32),
    towards: (f32, f32),
    height: impl Fn((f32, f32)) -> f32,
) -> Transform {
    let tyres = kind.tyres().map(Vec2::from);
    let place = leaning(at, towards, &tyres, &height);
    let sinks = tyres.map(|it| above_a_wheel(&place, it.extend(AXLE).xzy(), &height));
    let lift = sinks.into_iter().fold(0.0, f32::max);
    place.with_translation(place.translation + Vec3::Y * lift)
}

/// How far a wheel must move up to stand on the ground of this height, in metres. Its axle is at `axle`,
/// seen from the vehicle, and as high as the wheel is large. Below 0, the wheel hangs in the air.
pub(crate) fn above_a_wheel(
    vehicle: &Transform,
    axle: Vec3,
    height: impl Fn((f32, f32)) -> f32,
) -> f32 {
    let (across, along) = TREAD;
    let tread = across.into_iter().flat_map(|aside| along.map(|ahead| (aside, ahead)));
    let sinks = tread.map(|(aside, ahead)| {
        let up = axle.y - (axle.y * axle.y - ahead * ahead).max(0.0).sqrt();
        let touches = vehicle.transform_point(axle.with_y(up) + Vec3::new(aside, 0.0, ahead));
        height(touches.xz().into()) - touches.y
    });
    sinks.fold(f32::MIN, f32::max)
}

/// Where the car of a police check stands, seen from the line of the check. It is `at` from there.
pub(crate) fn service_car(line: &Transform, at: (f32, f32), shape: &Shape) -> Transform {
    let there = line.transform_point(Vec3::new(at.0, 0.0, at.1)).xz();
    let ahead = (line.rotation * Vec3::Z).xz();
    let height = |at: (f32, f32)| shape.0.height(at.0, at.1);
    let place = on_its_tyres(VehicleKind::Car, there.into(), ahead.into(), height);
    Transform::from_matrix(Mat4::from(line.compute_affine().inverse() * place.compute_affine()))
}

/// Where something wide and low stands. The first side of its ground lies across its front.
pub(crate) fn low(area: &Lot, towards: (f32, f32), shape: &Shape) -> Transform {
    let middle = Vec2::from(area.middle());
    let turn = facing(towards).inverse();
    // Its corners, and three places between them on each side.
    let corners = area.corners().map(|corner| {
        let from_the_middle = Vec2::from(corner) - middle;
        (turn * Vec3::new(from_the_middle.x, 0.0, from_the_middle.y)).xz()
    });
    let feet: Vec<Vec2> = [0.0, 0.25, 0.5, 0.75]
        .into_iter()
        .flat_map(|part| [0, 1, 2, 3].map(|at| corners[at].lerp(corners[(at + 1) % 4], part)))
        .collect();
    let mut place = leaning(area.middle(), towards, &feet, |at| shape.0.height(at.0, at.1));
    // On a rough lane, a long table cannot touch the ground everywhere. No foot hangs further over it
    // than another one is in it.
    let gaps = feet.iter().map(|foot| {
        let foot = place * Vec3::new(foot.x, 0.0, foot.y);
        foot.y - shape.0.height(foot.x, foot.z)
    });
    let (lowest, highest) =
        gaps.fold((f32::MAX, f32::MIN), |(low, high), gap| (low.min(gap), high.max(gap)));
    place.translation.y -= f32::midpoint(lowest, highest);
    place
}

/// Where something stands that people keep beside their house, or where their boat lies.
pub(crate) fn kept(it: &Kept, shape: &Shape) -> Transform {
    if it.kind.floats() {
        return boats::moored(&it.area, it.towards, it.kind.size().1, shape);
    }
    low(&it.area, it.towards, shape)
}

/// Where something of the street stands.
pub(crate) fn object(it: &Object, shape: &Shape) -> Transform {
    if let Some(half) = rests_on(it.kind) {
        let feet = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
        let feet = feet.map(|side| half * Vec2::from(side));
        return leaning(it.at, it.towards, &feet, |at| shape.0.height(at.0, at.1));
    }
    upright(it.at, it.towards, shape)
}

/// Where something thin stands that never leans, such as a pole.
pub(crate) fn upright((x, z): (f32, f32), towards: (f32, f32), shape: &Shape) -> Transform {
    Transform::from_xyz(x, shape.0.height(x, z), z).with_rotation(facing(towards))
}

/// Half the width and half the depth of the ground under something that nobody dug in. It leans with
/// the ground. A tree, a pole or a sign stands upright.
fn rests_on(kind: ObjectKind) -> Option<Vec2> {
    let (wide, deep) = match kind {
        ObjectKind::Barrier => (1.0, 0.29),
        ObjectKind::RoadDivider => (1.25, 0.3),
        ObjectKind::Branch => (1.0, 0.5),
        ObjectKind::CookingPot | ObjectKind::Drum => (0.3, 0.3),
        ObjectKind::TrafficCone => (0.2, 0.2),
        _ => return None,
    };
    Some(Vec2::new(wide, deep))
}

/// Where something stands that touches the ground at these places, seen from its middle: aside and
/// ahead. It leans as the plane that fits the ground there best.
fn leaning(
    at: (f32, f32),
    towards: (f32, f32),
    feet: &[Vec2],
    height: impl Fn((f32, f32)) -> f32,
) -> Transform {
    let turn = facing(towards);
    let count = feet.len() as f32;
    let heights: Vec<f32> = feet
        .iter()
        .map(|foot| {
            let from_the_middle = turn * Vec3::new(foot.x, 0.0, foot.y);
            height((at.0 + from_the_middle.x, at.1 + from_the_middle.z))
        })
        .collect();
    let middle = feet.iter().sum::<Vec2>() / count;
    let mean = heights.iter().sum::<f32>() / count;
    // Least squares. The feet are the same on the left and on the right.
    let (mut squares, mut rises) = (Vec2::ZERO, Vec2::ZERO);
    for (foot, its_height) in feet.iter().zip(&heights) {
        let away = *foot - middle;
        squares += away * away;
        rises += away * (its_height - mean);
    }
    let slope = rises / squares.max(Vec2::splat(f32::EPSILON));
    let up = Vec3::new(-slope.x, 1.0, -slope.y).normalize();
    Transform::from_xyz(at.0, mean - slope.dot(middle), at.1)
        .with_rotation(turn * Quat::from_rotation_arc(Vec3::Y, up))
}

/// The turn after which the front, at `+z`, looks this way.
fn facing((x, z): (f32, f32)) -> Quat {
    Quat::from_rotation_y(f32::atan2(x, z))
}
