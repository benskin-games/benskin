//! The things that people take along, built from rounded surfaces.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use benskin_sim::moving::Piece;
use bevy::prelude::*;

use super::shapes::Shape;

mod heavy;

const DARK: Color = Color::srgb(0.07, 0.07, 0.08);
const STEEL: Color = Color::srgb(0.32, 0.33, 0.35);
const FOAM: Color = Color::srgb(0.86, 0.72, 0.36);
const SHELLS: [Color; 3] =
    [Color::srgb(0.42, 0.07, 0.11), Color::srgb(0.06, 0.27, 0.34), Color::srgb(0.30, 0.31, 0.34)];
/// White, red, blue, and where a red band crosses a blue one.
const CHECKS: [Color; 4] = [
    Color::srgb(0.88, 0.87, 0.83),
    Color::srgb(0.70, 0.14, 0.15),
    Color::srgb(0.16, 0.24, 0.58),
    Color::srgb(0.30, 0.10, 0.28),
];
const CLOTH: [Color; 4] = [
    Color::srgb(0.85, 0.83, 0.76),
    Color::srgb(0.35, 0.50, 0.66),
    Color::srgb(0.85, 0.83, 0.76),
    Color::srgb(0.66, 0.40, 0.42),
];

const SUITCASE: Vec3 = Vec3::new(0.60, 0.23, 0.40);
const BAG: Vec3 = Vec3::new(0.56, 0.28, 0.40);
/// Length and radius of a rolled mattress, in metres.
const MATTRESS: Vec2 = Vec2::new(0.90, 0.17);
/// How far a rope presses into a mattress, and how far it is from the middle, in metres.
const PRESSED: f32 = 0.025;
const ROPE_AT: f32 = 0.24;
/// The winding cloth lies this far above the foam, in metres.
const ABOVE_THE_FOAM: f32 = 0.002;
/// Half the width of the carrier, in metres: a pig has it between its legs.
const CARRIER: f32 = 0.14;
/// The body of a pig between its legs: half of its height and width, and its middle above the feet.
const PIG: Vec2 = Vec2::new(0.215, 0.205);
const PIG_MIDDLE: f32 = 0.40;

/// How high the next thing stands on this one, in metres. A full bag gives way a little.
pub(super) fn height(piece: Piece) -> f32 {
    match piece {
        Piece::Suitcase => SUITCASE.y,
        Piece::Bag => BAG.y - 0.015,
        Piece::Mattress => 2.0 * MATTRESS.y,
        Piece::Pig => 0.65,
        Piece::Sack => heavy::SACK.y - 0.015,
        Piece::Fridge => heavy::FRIDGE.y,
    }
}

/// This thing, with its lowest point at the origin and its length along `x`. `number` picks the
/// colour of a suitcase. The fine ones have more triangles.
pub(super) fn thing(piece: Piece, number: usize, fine: bool) -> Shape {
    let mut all = Shape::default();
    let middle = Transform::from_xyz(0.0, height(piece) / 2.0, 0.0);
    match piece {
        Piece::Suitcase => all.add(&suitcase(SHELLS[number % SHELLS.len()], fine), middle),
        Piece::Bag => all.add(&bag(fine), Transform::from_xyz(0.0, BAG.y / 2.0, 0.0)),
        Piece::Mattress => all.add(&mattress(fine), middle),
        Piece::Sack => all.add(&heavy::sack(fine), Transform::IDENTITY),
        Piece::Fridge => all.add(&heavy::fridge(fine), Transform::IDENTITY),
        // The model of the pig shows it.
        Piece::Pig => {}
    }
    all
}

/// A hard shell with ribs, a zip around it, a handle and its wheels.
fn suitcase(shell: Color, fine: bool) -> Shape {
    let groove = shell.darker(0.05);
    let ribs = if fine { UVec3::new(1, 1, 7) } else { UVec3::ONE };
    let steps = if fine { 3 } else { 1 };
    let rib = |at: Vec3, _: UVec2| {
        // Seven stripes between the round edges.
        let number = ((at.z / (SUITCASE.z - 0.1) + 0.5) * 7.0).clamp(0.0, 6.0) as u8;
        if fine && at.y.abs() > 0.4 * SUITCASE.y && number % 2 == 1 { groove } else { shell }
    };
    let mut all = Shape::rounded(SUITCASE, 0.05, (steps, ribs), rib);
    let zip = Vec3::new(SUITCASE.x + 0.006, 0.022, SUITCASE.z + 0.006);
    // The corners of the zip follow those of the shell, seen from above.
    all.add(&Shape::band(zip, 0.053, DARK), Transform::IDENTITY);
    if fine {
        let handle = Shape::plain(Vec3::new(0.17, 0.028, 0.02), 0.009, DARK);
        all.add(&handle, Transform::from_xyz(0.0, 0.045, -SUITCASE.z / 2.0 - 0.026));
        let foot = Shape::plain(Vec3::new(0.022, 0.028, 0.034), 0.009, DARK);
        for x in [-0.075, 0.075] {
            all.add(&foot, Transform::from_xyz(x, 0.045, -SUITCASE.z / 2.0 - 0.012));
        }
        let rim: Vec<Vec2> =
            [(-0.011, 0.0), (-0.011, 0.02), (0.011, 0.02), (0.011, 0.0)].map(Vec2::from).to_vec();
        let wheel = Shape::turned(&rim, 8, |_, _| DARK);
        for (x, y) in [(-0.22, -0.06), (-0.22, 0.06), (0.22, -0.06), (0.22, 0.06)] {
            all.add(&wheel, Transform::from_xyz(x, y, SUITCASE.z / 2.0 + 0.012));
        }
    }
    all
}

/// The large checked bag that everyone travels with, full to the zip.
fn bag(fine: bool) -> Shape {
    let checks = if fine { UVec3::new(9, 3, 5) } else { UVec3::new(3, 1, 1) };
    let steps = if fine { 3 } else { 1 };
    let mut all = Shape::rounded(BAG, 0.075, (steps, checks), |_, number| {
        CHECKS[(number.x % 2 + 2 * (number.y % 2)) as usize]
    });
    if fine {
        let zip = Shape::plain(Vec3::new(BAG.x - 0.14, 0.008, 0.016), 0.004, DARK);
        all.add(&zip, Transform::from_xyz(0.0, BAG.y / 2.0, 0.0));
        let handle = Shape::plain(Vec3::new(0.24, 0.022, 0.012), 0.005, CHECKS[2]);
        let foot = Shape::plain(Vec3::new(0.022, 0.09, 0.012), 0.005, CHECKS[2]);
        for side in [-1.0, 1.0] {
            let out = side * (BAG.z / 2.0 + 0.006);
            all.add(&handle, Transform::from_xyz(0.0, 0.03, out));
            for x in [-0.11, 0.11] {
                all.add(&foot, Transform::from_xyz(x, -0.01, out));
            }
        }
    }
    all
}

/// A mattress of foam, rolled up in its cloth. Its ropes press into it.
fn mattress(fine: bool) -> Shape {
    let (half, radius) = (MATTRESS.x / 2.0, MATTRESS.y);
    let end = |side: f32| {
        let edge = [(0.0, 0.0), (0.0, 0.93), (0.008, 0.98), (0.03, 1.0)];
        edge.map(|(back, share)| Vec2::new(side * (half - back), share * radius))
    };
    let pressed = |x: f32| {
        let rope = [(-0.05, 0.0), (-0.012, PRESSED), (0.012, PRESSED), (0.05, 0.0)];
        rope.map(|(beside, deep)| Vec2::new(x + beside, radius - deep))
    };
    let mut line: Vec<Vec2> = end(-1.0).to_vec();
    line.extend(pressed(-ROPE_AT).into_iter().chain(pressed(ROPE_AT)));
    let mut last: Vec<Vec2> = end(1.0).to_vec();
    last.reverse();
    line.extend(last);
    let count = line.len();
    let sides = if fine { 32 } else { 8 };
    let mut all = Shape::turned(&line, sides, |at, turn| {
        let is_an_end = at == 0 || at == count - 2;
        if is_an_end { FOAM } else { CLOTH[(turn * 12.0) as usize % CLOTH.len()] }
    });
    for x in [-ROPE_AT, ROPE_AT] {
        let round = radius - PRESSED;
        all.add(&Shape::strip(x, Vec2::splat(round), round), Transform::IDENTITY);
    }
    if fine {
        let right = Transform::from_xyz(half + ABOVE_THE_FOAM, 0.0, 0.0);
        let left = Transform::from_xyz(-half - ABOVE_THE_FOAM, 0.0, 0.0)
            .with_rotation(Quat::from_rotation_y(PI));
        for place in [right, left] {
            all.add(&winding(0.93 * radius), place);
        }
    }
    all
}

/// The edge of the cloth, which winds outwards between the layers of foam. It looks towards `x`.
fn winding(radius: f32) -> Shape {
    const TURNS: f32 = 3.0;
    const STEPS: u8 = 84;
    const WIDE: f32 = 0.012;
    let corner = |step: u8, out: f32| {
        let share = f32::from(step) / f32::from(STEPS);
        let at = Vec2::from_angle(share * TURNS * TAU) * (share * (radius - WIDE) + out);
        (Vec3::new(0.0, at.x, at.y), Vec3::X)
    };
    let mut shape = Shape::default();
    for step in 0..STEPS {
        let next = step + 1;
        shape.face(
            [corner(step, 0.0), corner(step, WIDE), corner(next, WIDE), corner(next, 0.0)],
            CLOTH[1],
        );
    }
    shape
}

/// The strips of rubber that hold this thing on the rack, seen from its lowest point.
pub(super) fn strips(piece: Piece) -> Shape {
    let (half, radius, middle) = match piece {
        Piece::Suitcase => (Vec2::new(SUITCASE.y, SUITCASE.z) / 2.0, 0.05, SUITCASE.y / 2.0),
        Piece::Bag => (Vec2::new(BAG.y, BAG.z) / 2.0, 0.075, BAG.y / 2.0),
        Piece::Sack => (heavy::SACK.yz() / 2.0, 0.09, heavy::SACK.y / 2.0),
        Piece::Fridge => (heavy::FRIDGE.yz() / 2.0, 0.03, heavy::FRIDGE.y / 2.0),
        // It has its own ropes.
        Piece::Mattress => return Shape::default(),
        Piece::Pig => (PIG, PIG.min_element() * 0.98, PIG_MIDDLE),
    };
    let mut all = Shape::default();
    for x in [-0.15, 0.15] {
        all.add(&Shape::strip(x, half, radius), Transform::from_xyz(0.0, middle, 0.0));
    }
    all
}

/// The carrier behind the seat, seen from the middle of its top. The bike looks towards `-z`. Its struts
/// are only there when it is a `fine` one.
pub(super) fn carrier(fine: bool) -> Shape {
    let mut all = Shape::default();
    let tube = |length: f32| Shape::plain(Vec3::new(length, 0.022, 0.022), 0.0105, STEEL);
    let (long, wide) = (tube(0.44), tube(2.0 * CARRIER));
    let along = Quat::from_rotation_y(FRAC_PI_2);
    for x in [0.012 - CARRIER, CARRIER - 0.012] {
        all.add(&long, Transform::from_xyz(x, -0.033, 0.0).with_rotation(along));
    }
    for z in [-0.17, 0.0, 0.17] {
        all.add(&wide, Transform::from_xyz(0.0, -0.011, z));
    }
    if !fine {
        return all;
    }
    let strut = tube(0.52);
    for x in [-0.09, 0.09] {
        let place = Transform::from_xyz(x, -0.19, -0.08)
            .with_rotation(Quat::from_rotation_x(-0.75) * along);
        all.add(&strut, place);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const THINGS: [Piece; 3] = [Piece::Suitcase, Piece::Bag, Piece::Mattress];

    fn triangles(shape: &Shape) -> impl Iterator<Item = ([Vec3; 3], [Vec3; 3])> + '_ {
        let (corners, _) = shape.corners.as_chunks::<3>();
        let (normals, _) = shape.normals.as_chunks::<3>();
        corners.iter().copied().zip(normals.iter().copied())
    }

    #[test]
    fn every_face_looks_outwards() {
        for shape in THINGS.map(|it| thing(it, 0, true)).into_iter().chain([carrier(true)]) {
            for (at, normals) in triangles(&shape) {
                let face = (at[1] - at[0]).cross(at[2] - at[0]);
                let normal: Vec3 = normals.iter().sum();
                assert!(face.length() < 1e-9 || face.dot(normal) > 0.0, "{at:?} {normals:?}");
            }
        }
    }

    #[test]
    fn each_thing_stands_on_the_one_below() {
        for piece in THINGS {
            let lowest = |fine| {
                let shape = thing(piece, 0, fine);
                shape.corners.iter().map(|it| it.y).fold(f32::MAX, f32::min)
            };
            assert!([true, false].map(lowest).iter().all(|low| low.abs() < 0.004), "{piece:?}");
        }
    }

    #[test]
    fn no_thing_has_more_triangles_than_its_limit() {
        for piece in THINGS {
            let count = |fine| thing(piece, 0, fine).corners.len() / 3;
            let (most, light) =
                if piece == Piece::Suitcase { (1_500, 300) } else { (4_500, 1_200) };
            assert!(count(true) <= most, "{piece:?}: {}", count(true));
            assert!(count(false) <= light, "{piece:?}: {}", count(false));
        }
    }
}
