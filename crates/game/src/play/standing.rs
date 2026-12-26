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

/// Where the stairs of each house on a hill start: how far to the right of its middle, in metres, for
/// someone who looks at the front.
const STAIRS: [f32; 3] = [-3.8, 0.0, -0.35];
/// Their first step is at most this much higher than usual, in metres.
const FIRST_STEP: f32 = 0.1;

/// The part of a tyre that can touch the road, from the point under its axle: how far aside, and how
/// far ahead, in metres.
const TREAD: ([f32; 2], [f32; 5]) = ([-0.08, 0.08], [-0.2, -0.1, 0.0, 0.1, 0.2]);
/// How high the axles of a car are, in metres. The wheels of a truck are larger, and touch less.
const AXLE: f32 = 0.33;

/// A hill that falls more than this under a building, in metres, needs a base of stones there.
const MOST_FALL: f32 = 0.1;
/// How deep the ground may cover the higher end of the front of such a building, in metres. A door in the
/// middle of it stays free.
const FRONT_COVERED: f32 = 0.3;
/// The highest step from the ground up to that door, in metres: more needs a stair. A wide front rather
/// goes deeper into the hill at its higher end.
const DOOR_STEP: f32 = 0.35;

/// Where a building stands: no corner of it hangs in the air. On a hill, it is as high as the ground
/// in front of it, and `foundations.rs` puts a base of stones under its lower side.
pub(crate) fn building(it: &Building, shape: &Shape) -> Transform {
    if leans(it) {
        return low(&it.area, it.towards, shape);
    }
    let (x, z) = it.area.middle();
    // The arm of this one is over the sea, and its legs are near its middle.
    if it.kind == BuildingKind::QuayCrane {
        return upright((x, z), it.towards, shape);
    }
    let corners = it.area.corners().into_iter().map(|(x, z)| shape.0.height(x, z));
    let level = corners.fold(shape.0.height(x, z), f32::min);
    let height = on_a_base(it, shape).map_or(level, |base| base.max(level));
    Transform::from_xyz(x, height, z).with_rotation(facing(it.towards))
}

/// Whether it leans with the ground. The police built their hut on the slope beside the road.
pub(crate) fn leans(it: &Building) -> bool {
    it.height < LEANS_BELOW || it.kind == BuildingKind::PoliceHut
}

/// Whether its model goes on under its floor, or stands on a quay, so that it needs no base of stones.
pub(crate) fn has_its_own_base(it: &Building) -> bool {
    matches!(it.kind, BuildingKind::HillHouse | BuildingKind::HillMast | BuildingKind::QuayCrane)
}

/// How far to the right of the middle of the front its door or the start of its stairs is, in metres.
fn entrance(it: &Building) -> f32 {
    let has_stairs = it.kind == BuildingKind::HillHouse;
    if has_stairs { STAIRS[usize::from(it.variant) % STAIRS.len()] } else { 0.0 }
}

/// How high the ground is this far to the right of the middle of the front, in metres.
fn front(it: &Building, shape: &Shape, aside: f32) -> f32 {
    let (x, z) = it.area.middle();
    let ahead = it.area.size().1 / 2.0;
    let (ahead_x, ahead_z) = it.towards;
    shape.0.height(x + ahead * ahead_x + aside * ahead_z, z + ahead * ahead_z - aside * ahead_x)
}

/// How high the ground is where people come in, in metres.
pub(crate) fn before_the_entrance(it: &Building, shape: &Shape) -> f32 {
    front(it, shape, entrance(it))
}

/// How high the base under a building on a hill is. `None` on level ground.
fn on_a_base(it: &Building, shape: &Shape) -> Option<f32> {
    let width = it.area.size().0;
    let (low, high) = ends([-0.5, 0.0, 0.5].map(|aside| front(it, shape, aside * width)));
    let before = before_the_entrance(it, shape);
    match it.kind {
        BuildingKind::HillHouse => return Some((high - FRONT_COVERED).min(before + FIRST_STEP)),
        // Its wall goes into the ground.
        BuildingKind::HillMast => return None,
        _ => {}
    }
    let (lowest, highest) = ends(it.area.corners().map(|(x, z)| shape.0.lifted(x, z)));
    (highest - lowest >= MOST_FALL)
        .then(|| (high - FRONT_COVERED.min(high - low)).min(before + DOOR_STEP))
}

/// The lowest and the highest of these.
fn ends<const COUNT: usize>(heights: [f32; COUNT]) -> (f32, f32) {
    heights.into_iter().fold((f32::MAX, f32::MIN), |(low, high), it| (low.min(it), high.max(it)))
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
    // Its corners, and three places on each side.
    let corners = area.corners().map(|corner| {
        let from_the_middle = Vec2::from(corner) - middle;
        (turn * Vec3::new(from_the_middle.x, 0.0, from_the_middle.y)).xz()
    });
    let feet: Vec<Vec2> = [0, 1, 2, 3]
        .into_iter()
        .flat_map(|at| {
            [0.0, 0.25, 0.5, 0.75].map(|share| corners[at].lerp(corners[(at + 1) % 4], share))
        })
        .collect();
    leaning(area.middle(), towards, &feet, |at| shape.0.height(at.0, at.1))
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
    // Over a rut or the edge of a hole, it stands as far above the ground on one side as in it on
    // the other.
    let above = feet.iter().zip(&heights).map(|(foot, it)| it - mean - slope.dot(*foot - middle));
    let (low, high) = above.fold((0.0_f32, 0.0_f32), |(low, high), it| (low.min(it), high.max(it)));
    let mean = mean + low.midpoint(high);
    let up = Vec3::new(-slope.x, 1.0, -slope.y).normalize();
    // No foot hangs further over the ground than another one goes into it.
    let off = feet.iter().zip(&heights).map(|(foot, its)| its - mean - slope.dot(*foot - middle));
    let (low, high) =
        off.fold((f32::MAX, f32::MIN), |(low, high), off| (low.min(off), high.max(off)));
    Transform::from_xyz(at.0, mean + low.midpoint(high) - slope.dot(middle), at.1)
        .with_rotation(turn * Quat::from_rotation_arc(Vec3::Y, up))
}

/// The turn after which the front, at `+z`, looks this way.
pub(crate) fn facing((x, z): (f32, f32)) -> Quat {
    Quat::from_rotation_y(f32::atan2(x, z))
}
