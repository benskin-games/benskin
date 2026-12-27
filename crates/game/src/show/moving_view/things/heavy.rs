//! What only goes in the box of a tricycle: a full sack and a fridge.

use bevy::prelude::*;

use super::{DARK, STEEL, Shape};

/// A sack of fifty kilograms, and a fridge on its back. Each is its size, in metres.
pub(super) const SACK: Vec3 = Vec3::new(0.86, 0.20, 0.44);
pub(super) const FRIDGE: Vec3 = Vec3::new(1.14, 0.53, 0.47);

/// Woven plastic, its faded bands, and the thread that closes it.
const WOVEN: [Color; 2] = [Color::srgb(0.80, 0.77, 0.68), Color::srgb(0.75, 0.71, 0.61)];
const BAND: Color = Color::srgb(0.24, 0.42, 0.36);
const THREAD: Color = Color::srgb(0.62, 0.20, 0.17);
/// How far each end of a sack sticks out, sewn flat, in metres.
const SEWN: f32 = 0.05;

const ENAMEL: Color = Color::srgb(0.84, 0.85, 0.83);
const DOOR: f32 = 0.07;
/// The gap around the doors, and where the small one ends, from the top of the fridge, in metres.
const GAP: f32 = 0.012;
const FREEZER: f32 = 0.33;

/// It lies along `x`, full in the middle and flat at both ends.
pub(super) fn sack(fine: bool) -> Shape {
    let full = SACK - Vec3::X * 2.0 * SEWN;
    let cells = if fine { UVec3::new(11, 1, 2) } else { UVec3::new(5, 1, 1) };
    let steps = if fine { 4 } else { 1 };
    let middle = Transform::from_xyz(0.0, SACK.y / 2.0, 0.0);
    let mut all = Shape::default();
    let color = |at: Vec3, number: UVec2| {
        let is_a_band = (0.13..0.20).contains(&at.x.abs());
        if is_a_band { BAND } else { WOVEN[((number.x + number.y) % 2) as usize] }
    };
    all.add(&Shape::rounded(full, 0.095, (steps, cells), color), middle);
    for side in [-1.0, 1.0] {
        let end = Shape::plain(Vec3::new(2.4 * SEWN, 0.024, SACK.z - 0.12), 0.011, WOVEN[1]);
        let at = side * (SACK.x / 2.0 - 1.2 * SEWN);
        all.add(&end, middle.with_translation(Vec3::new(at, SACK.y / 2.0, 0.0)));
        if fine {
            let seam = Shape::plain(Vec3::new(0.008, 0.030, SACK.z - 0.13), 0.0035, THREAD);
            let at = side * (SACK.x / 2.0 - 0.45 * SEWN);
            all.add(&seam, middle.with_translation(Vec3::new(at, SACK.y / 2.0, 0.0)));
        }
    }
    all
}

/// It lies on its back along `x`, so its two doors look up.
pub(super) fn fridge(fine: bool) -> Shape {
    let steps = if fine { 3 } else { 1 };
    let enamel = |size: Vec3| Shape::rounded(size, 0.022, (steps, UVec3::ONE), |_, _| ENAMEL);
    let mut all = Shape::default();
    let body = FRIDGE.y - DOOR - GAP;
    all.add(&enamel(FRIDGE.with_y(body)), Transform::from_xyz(0.0, body / 2.0, 0.0));
    // The rubber between the body and the doors.
    let rubber = Vec3::new(FRIDGE.x - 0.03, 0.05, FRIDGE.z - 0.03);
    all.add(&Shape::plain(rubber, 0.01, DARK), Transform::from_xyz(0.0, body + GAP / 2.0, 0.0));
    let top = -FRIDGE.x / 2.0;
    for (from, to) in [(0.0, FREEZER), (FREEZER + GAP, FRIDGE.x)] {
        let door = Vec3::new(to - from, DOOR, FRIDGE.z);
        let at = Vec3::new(top + f32::midpoint(from, to), FRIDGE.y - DOOR / 2.0, 0.0);
        all.add(&enamel(door), Transform::from_translation(at));
    }
    if fine {
        // Each handle is on the side of a door, so that something can lie on it.
        for (at, long) in [(FREEZER - 0.12, 0.13), (FREEZER + 0.19, 0.24)] {
            let handle = Shape::plain(Vec3::new(long, 0.022, 0.016), 0.007, STEEL);
            let place = Vec3::new(top + at, FRIDGE.y - DOOR / 2.0, FRIDGE.z / 2.0 + 0.006);
            all.add(&handle, Transform::from_translation(place));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heavy_things_have_their_size_and_few_triangles() {
        for (draw, size) in [(sack as fn(bool) -> Shape, SACK), (fridge, FRIDGE)] {
            for (fine, most) in [(true, 2_600), (false, 450)] {
                let shape = draw(fine);
                let start = (Vec3::MAX, Vec3::MIN);
                let corners = shape.corners.iter();
                let (low, high) =
                    corners.fold(start, |(low, high), &it| (low.min(it), high.max(it)));
                assert!((high - low).abs_diff_eq(size, 0.02), "{} not {size}", high - low);
                assert!(low.y.abs() < 0.004, "it stands on the ground: {low}");
                let triangles = shape.corners.len() / 3;
                assert!(triangles <= most, "{triangles} triangles");
            }
        }
    }
}
