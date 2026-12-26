//! Soft shapes of people and of their bikes, for whoever is too far away for a model or has none yet.
//! They cost a few hundred triangles, and one mesh holds all of them.
//!
//! What sits on a bike is in the space of the model of the bike: the ground is at `y` 0, and ahead is
//! `-x`. [`on_a_body`] puts it on a body whose middle is that of a bike and which goes towards `-z`.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::{
    bike,
    bike_view::BETWEEN_THE_AXLES,
    finish::Stuff,
    soup::{Skin, Soup, ring},
    view::{BIKE_RED, CHARCOAL, CREAM, SKIN},
};

/// What everyone wears below the belt.
const TROUSERS: Color = Color::srgb_u8(0x33, 0x3a, 0x4c);
const RIM_COLOR: Color = Color::srgb_u8(0x9f, 0xa8, 0xab);
/// The two axles of a bike, along `x` and above the ground, in metres.
const AXLES: [(f32, f32); 2] = [(-0.70, 0.31), (0.57, 0.31)];
/// Radius and width of a tyre and of its rim, in metres.
const TYRE: Vec2 = Vec2::new(0.31, 0.10);
const RIM: Vec2 = Vec2::new(0.23, 0.11);

pub(crate) fn plain(color: Color) -> Skin {
    Skin(color, Stuff::Plain)
}

/// A shape from one end to the other: where each ring is, and half its depth and half its width. Its
/// width lies along `z`.
pub(crate) fn body(rings: &[(f32, f32, f32, f32)], sides: u8, color: Color) -> Soup {
    let places: Vec<Vec3> = rings.iter().map(|&(x, y, ..)| Vec3::new(x, y, 0.0)).collect();
    let rings: Vec<_> = rings
        .iter()
        .enumerate()
        .map(|(at, &(_, _, deep, wide))| {
            let way = places[(at + 1).min(places.len() - 1)] - places[at.saturating_sub(1)];
            ring(places[at], way, Vec2::new(wide, deep), 2.3, sides)
        })
        .collect();
    Soup::over(&rings, plain(color))
}

/// The same limb on the left and on the right.
pub(crate) fn both(path: [(Vec3, f32); 3], sides: u8, color: Color) -> Soup {
    let mut limbs = limb(path, -1.0, sides, color);
    limbs.join(limb(path, 1.0, sides, color));
    limbs
}

/// A limb on this side: -1 for the right one of who looks towards `-x`, and 1 for the left one.
fn limb(path: [(Vec3, f32); 3], side: f32, sides: u8, color: Color) -> Soup {
    let path = path.map(|(at, thick)| (at * Vec3::new(1.0, 1.0, side), thick));
    Soup::tube(&path, sides, plain(color))
}

/// A head under a dark cap, around the origin. The peak points towards `-x`.
fn head() -> Soup {
    let skull = [
        (0.01, -0.16, 0.05, 0.05),
        (-0.01, -0.09, 0.08, 0.075),
        (0.0, 0.02, 0.105, 0.09),
        (0.0, 0.07, 0.1, 0.088),
    ];
    let mut head = body(&skull, 6, SKIN);
    let cap = [(0.0, 0.03, 0.115, 0.1), (0.01, 0.13, 0.07, 0.06)];
    head.join(body(&cap, 6, CHARCOAL));
    let peak = [(-0.06, 0.045, 0.012, 0.08), (-0.2, 0.03, 0.01, 0.05)];
    head.join(body(&peak, 4, CHARCOAL));
    head
}

/// The head of a rider, which turns alone. It looks towards `-z`.
pub(crate) fn turning_head() -> Mesh {
    let mut turned = Soup::default();
    turned.add(&head(), Transform::from_rotation(Quat::from_rotation_y(-FRAC_PI_2)));
    turned.mesh()
}

/// An arm along `x`, as long as this, with its middle at the origin. Its hand is at both ends, for it
/// points to either side.
pub(crate) fn arm(long: f32) -> Mesh {
    let half = long / 2.0;
    let sleeve = [(-half, 0.045), (-half * 0.7, 0.055), (half * 0.7, 0.055), (half, 0.045)];
    let sleeve = sleeve.map(|(x, thick)| (Vec3::X * x, thick));
    Soup::tube(&sleeve, 5, plain(SKIN)).mesh()
}

/// Whoever rides, with both hands on the handlebar. The head comes from [`turning_head`].
pub(crate) fn rider(cloth: Color) -> Soup {
    let trunk = [
        (0.38, 0.80, 0.12, 0.16),
        (0.36, 0.98, 0.11, 0.15),
        (0.29, 1.28, 0.12, 0.20),
        (0.24, 1.40, 0.07, 0.12),
        (0.22, 1.46, 0.05, 0.05),
    ];
    let mut rider = body(&trunk, 6, cloth);
    rider.join(both(
        [
            (Vec3::new(0.27, 1.34, 0.17), 0.06),
            (Vec3::new(0.02, 1.08, 0.27), 0.045),
            (Vec3::new(-0.34, 1.06, 0.27), 0.035),
        ],
        4,
        SKIN,
    ));
    rider.join(legs(0.36, 3));
    rider
}

/// Bent legs, from a hip at this `x` to the pegs in front of it.
fn legs(hip: f32, sides: u8) -> Soup {
    let leg = [
        (Vec3::new(hip, 0.84, 0.10), 0.085),
        (Vec3::new(hip - 0.40, 0.74, 0.20), 0.065),
        (Vec3::new(hip - 0.22, 0.32, 0.19), 0.05),
    ];
    both(leg, sides, TROUSERS)
}

/// Someone who sits behind the rider, this far behind the middle of the bike, in metres. Up `close`
/// they are rounder, and hold on to whoever is in front of them.
pub(crate) fn client(cloth: Color, behind: f32, close: bool) -> Soup {
    let sides = if close { 10 } else { 5 };
    let x = behind + BETWEEN_THE_AXLES;
    let (chest, neck) = ((x - 0.02, 1.25, 0.11, 0.19), (x - 0.02, 1.42, 0.045, 0.05));
    let hips = (x, 0.80, 0.12, 0.16);
    let face = (x - 0.03, 1.48, 0.10, 0.085);
    let top = (x - 0.01, 1.62, 0.05, 0.045);
    let mut client = if close {
        let (waist, shoulders) = ((x, 0.98, 0.10, 0.14), (x - 0.02, 1.36, 0.07, 0.13));
        let mut client = body(&[hips, waist, chest, shoulders, neck], sides, cloth);
        client.join(body(&[neck, face, (x - 0.02, 1.57, 0.09, 0.08), top], sides, SKIN));
        client
    } else {
        let mut client = body(&[hips, chest, neck], sides, cloth);
        client.join(body(&[neck, face, top], sides, SKIN));
        client
    };
    client.join(legs(x, if close { 8 } else { 3 }));
    if close {
        let arm = [
            (Vec3::new(x - 0.02, 1.32, 0.17), 0.055),
            (Vec3::new(x - 0.06, 1.08, 0.23), 0.045),
            (Vec3::new(x - 0.28, 1.02, 0.17), 0.035),
        ];
        client.join(both(arm, 6, SKIN));
    }
    client
}

/// A goat across the lap of the rider, this far behind the middle of the bike and this wide, in metres.
pub(crate) fn goat(behind: f32, wide: f32) -> Soup {
    let half = wide / 2.0;
    // Along `x` first: a tube cannot follow `z`.
    let mut along = Soup::tube(
        &[
            (Vec3::new(-half + 0.02, 1.02, 0.0), 0.05),
            (Vec3::new(-half + 0.14, 0.96, 0.0), 0.12),
            (Vec3::new(half - 0.32, 0.96, 0.0), 0.12),
            (Vec3::new(half - 0.2, 1.08, 0.0), 0.06),
        ],
        6,
        plain(CREAM),
    );
    along.join(Soup::tube(
        &[
            (Vec3::new(half - 0.26, 1.13, 0.0), 0.05),
            (Vec3::new(half - 0.16, 1.14, 0.0), 0.06),
            (Vec3::new(half, 1.08, 0.0), 0.03),
        ],
        5,
        plain(CREAM),
    ));
    let mut goat = Soup::default();
    let across = Quat::from_rotation_y(FRAC_PI_2);
    let place = Transform::from_xyz(behind + BETWEEN_THE_AXLES, 0.0, 0.0).with_rotation(across);
    goat.add(&along, place);
    goat
}

/// A mattress across the rack, this far behind the middle of the bike, with this width and height, in
/// metres.
pub(crate) fn mattress(behind: f32, wide: f32, high: f32) -> Soup {
    let (x, half) = (behind + BETWEEN_THE_AXLES, wide / 2.0);
    let rings = [(0.80, 0.09), (0.86, 0.12), (0.74 + high, 0.12), (0.80 + high, 0.09)];
    let rings =
        rings.map(|(y, deep)| ring(Vec3::new(x, y, 0.0), Vec3::Y, Vec2::new(half, deep), 6.0, 8));
    Soup::over(&rings, plain(CREAM))
}

/// A bike in this colour, on its two wheels.
fn bike(color: Color) -> Soup {
    let mut bike = Soup::default();
    for (Vec2 { x: radius, y: width }, sides, color) in [(TYRE, 10, CHARCOAL), (RIM, 8, RIM_COLOR)]
    {
        let round = Cylinder::new(radius, width).mesh().resolution(sides).build();
        let color = color.to_linear().to_f32_array();
        for (x, y) in AXLES {
            // A cylinder stands on its end.
            let place =
                Transform::from_xyz(x, y, 0.0).with_rotation(Quat::from_rotation_x(FRAC_PI_2));
            if let Some(round) = Soup::read(&round, |_| color) {
                bike.add(&round, place);
            }
        }
    }
    let tank = [(0.12, 0.76, 0.07, 0.08), (-0.10, 0.80, 0.11, 0.15), (-0.36, 0.84, 0.05, 0.07)];
    bike.join(body(&tank, 6, color));
    let seat = [(0.08, 0.77, 0.04, 0.10), (0.6, 0.79, 0.05, 0.14), (0.84, 0.79, 0.03, 0.08)];
    bike.join(body(&seat, 5, CHARCOAL));
    let covers = [(0.02, 0.60, 0.08, 0.14), (0.40, 0.62, 0.05, 0.13)];
    bike.join(body(&covers, 4, BIKE_RED));
    let guard = [(0.3, 0.66, 0.03, 0.07), (0.89, 0.62, 0.02, 0.06)];
    bike.join(body(&guard, 4, color));
    let engine = [(-0.16, 0.46, 0.09, 0.10), (0.16, 0.36, 0.11, 0.12)];
    bike.join(body(&engine, 5, CHARCOAL));
    let fork = [(-0.42, 0.98, 0.03, 0.09), (-0.68, 0.32, 0.03, 0.08)];
    bike.join(body(&fork, 4, RIM_COLOR));
    let bar = [(-0.36, 1.0, 0.02, 0.26), (-0.40, 1.05, 0.02, 0.30)];
    bike.join(body(&bar, 4, CHARCOAL));
    bike
}

/// A bike in this colour with its rider, whose head comes from [`turning_head`].
pub(crate) fn ridden_bike(color: Color, cloth: Color) -> Soup {
    let mut all = bike(color);
    all.join(rider(cloth));
    all
}

/// The same with the head on, for whoever never turns it.
pub(crate) fn bike_and_rider(color: Color, cloth: Color) -> Mesh {
    let mut all = ridden_bike(color, cloth);
    all.add(&head(), HEAD);
    on_a_body(&all)
}

/// Where the head of a rider is.
const HEAD: Transform = Transform::from_xyz(0.18, 1.58, 0.0);

/// The mesh of something on a bike, for a body whose middle is that of the bike.
pub(crate) fn on_a_body(soup: &Soup) -> Mesh {
    let mut placed = Soup::default();
    placed.add(soup, from_the_body());
    placed.mesh()
}

/// Where the model of a bike is, seen from the middle of its body, which goes towards `-z`.
pub(crate) fn from_the_body() -> Transform {
    Transform::from_xyz(0.0, -bike::SIZE.y / 2.0, -BETWEEN_THE_AXLES)
        .with_rotation(Quat::from_rotation_y(-FRAC_PI_2))
}

/// Where the head of a rider is, seen from the middle of the body of the bike.
pub(crate) fn head_on_the_body() -> Vec3 {
    from_the_body().transform_point(HEAD.translation)
}

/// The side of the arm that waves, before [`on_their_feet`] turns it to `x`.
const WAVES: f32 = 1.0;

/// Someone on their feet, which are at 0. They look towards `z`. With a lower `up`, they sit.
pub(crate) fn someone(up: f32, cloth: Color) -> Mesh {
    let mut person = person(up, cloth);
    person.join(hanging_arm(WAVES));
    on_their_feet(&person, up)
}

/// The same without the arm at `x`, which waves.
pub(crate) fn someone_who_waves(cloth: Color) -> Mesh {
    on_their_feet(&person(0.0, cloth), 0.0)
}

fn on_their_feet(person: &Soup, up: f32) -> Mesh {
    let mut placed = Soup::default();
    let ahead = Quat::from_rotation_y(FRAC_PI_2);
    placed.add(person, Transform::from_xyz(0.0, up, 0.0).with_rotation(ahead));
    placed.mesh()
}

fn hanging_arm(side: f32) -> Soup {
    let arm = [
        (Vec3::new(0.0, 1.38, 0.19), 0.055),
        (Vec3::new(0.02, 1.10, 0.25), 0.045),
        (Vec3::new(-0.05, 0.84, 0.24), 0.035),
    ];
    limb(arm, side, 4, SKIN)
}

/// Someone with one arm, who looks towards `-x`.
fn person(up: f32, cloth: Color) -> Soup {
    let trunk = [
        (0.0, 0.84, 0.11, 0.16),
        (0.0, 1.05, 0.10, 0.15),
        (0.0, 1.34, 0.11, 0.20),
        (0.0, 1.45, 0.06, 0.11),
        (0.0, 1.52, 0.05, 0.05),
    ];
    let mut person = body(&trunk, 6, cloth);
    // Whoever sits has their knees in front of them, and their feet still on the ground.
    let knee = if up < 0.0 { -0.4 } else { -0.02 };
    let leg = [
        (Vec3::new(0.0, 0.88, 0.09), 0.085),
        (Vec3::new(knee, if up < 0.0 { 0.86 } else { 0.48 }, 0.11), 0.065),
        (Vec3::new(knee, -up + 0.02, 0.11), 0.05),
    ];
    person.join(both(leg, 4, TROUSERS));
    person.join(hanging_arm(-WAVES));
    person.add(&head(), Transform::from_xyz(0.0, 1.64, 0.0));
    person
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;

    #[test]
    fn a_rider_from_far_shows_the_paint_red_covers_clothes_and_dark_wheels() {
        let paint = Color::srgb(0.1, 0.3, 0.7);
        let mesh = bike_and_rider(paint, CREAM);
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            unreachable!()
        };
        for part in [paint, BIKE_RED, CREAM, CHARCOAL] {
            let part = Vec3::from_slice(&part.to_linear().to_f32_array()[..3]);
            let is_there = |it: &[f32; 4]| Vec3::from_slice(&it[..3]).distance(part) < 1e-4;
            assert!(colors.iter().any(is_there), "no {part:?} on the bike");
        }
    }
}
