//! How things stand on uneven ground, so that none hangs in the air or sinks into the earth.
//!
//! Houses stand upright on their level lots. Whatever is wide and low leans with the ground: a
//! vehicle stands on its tyres, and a table on its legs.

use benskin_sim::map::{Building, BuildingKind, Lot, Object, ObjectKind, Vehicle, VehicleKind};
use bevy::prelude::*;

use crate::ground::Shape;

/// A building lower than this leans with the ground, in metres: it is a table, or goods.
const LEANS_BELOW: f32 = 2.0;

/// How deep the ground may cover the front of a house on a hill, in metres: a step or two of its
/// stairs.
const FRONT_COVERED: f32 = 0.3;

/// Where a building stands: no corner of it hangs in the air. A house on a hill has a foundation, so
/// it stands up to half a metre higher: the hill never covers its door.
pub(crate) fn building(it: &Building, shape: &Shape) -> Transform {
    // The police built their hut on the slope beside the road.
    if it.height < LEANS_BELOW || it.kind == BuildingKind::PoliceHut {
        return low(&it.area, it.towards, shape);
    }
    let (x, z) = it.area.middle();
    let corners = it.area.corners().into_iter().map(|(x, z)| shape.0.height(x, z));
    let height = corners.fold(shape.0.height(x, z), f32::min);
    let height = if it.kind == BuildingKind::HillHouse {
        let (width, depth) = it.area.size();
        let (ahead_x, ahead_z) = it.towards;
        let front = [-0.5, 0.0, 0.5].map(|aside| {
            let (aside, ahead) = (aside * width, depth / 2.0);
            let at = (x + ahead * ahead_x + aside * ahead_z, z + ahead * ahead_z - aside * ahead_x);
            shape.0.height(at.0, at.1)
        });
        height.max(front.into_iter().fold(f32::MIN, f32::max) - FRONT_COVERED)
    } else {
        height
    };
    Transform::from_xyz(x, height, z).with_rotation(facing(it.towards))
}

/// Where a parked vehicle stands.
pub(crate) fn vehicle(it: &Vehicle, shape: &Shape) -> Transform {
    on_its_tyres(it.kind, it.area.middle(), it.towards, |at| shape.0.height(at.0, at.1))
}

/// Where a vehicle stands, with all its tyres on the ground of this height.
pub(crate) fn on_its_tyres(
    kind: VehicleKind,
    at: (f32, f32),
    towards: (f32, f32),
    height: impl Fn((f32, f32)) -> f32,
) -> Transform {
    leaning(at, towards, &kind.tyres().map(Vec2::from), height)
}

/// Where something wide and low stands. The first side of its ground lies across its front.
pub(crate) fn low(area: &Lot, towards: (f32, f32), shape: &Shape) -> Transform {
    let middle = Vec2::from(area.middle());
    let turn = facing(towards).inverse();
    // Its corners, and the middles of its sides.
    let corners = area.corners().map(|corner| {
        let from_the_middle = Vec2::from(corner) - middle;
        (turn * Vec3::new(from_the_middle.x, 0.0, from_the_middle.y)).xz()
    });
    let sides = [0, 1, 2, 3].map(|at| corners[at].midpoint(corners[(at + 1) % 4]));
    let feet: Vec<Vec2> = corners.into_iter().chain(sides).collect();
    leaning(area.middle(), towards, &feet, |at| shape.0.height(at.0, at.1))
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
