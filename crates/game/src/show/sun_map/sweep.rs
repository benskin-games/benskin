//! How high the shade reaches over each place, when the sun stands there.

use bevy::prelude::*;

use super::heights::Heights;

/// The sun casts no longer shade than from this height, as its rise for each metre.
const LOWEST_SUN: f32 = 0.12;
/// A shade that ends lower than this above the ground does not show, in metres.
const LOWEST_SHADE: f32 = 0.15;
/// Where there is no shade, the picture holds a height so far below the ground, in metres.
const NO_SHADE: f32 = 1.0;
/// How far around a place its neighbours take light of the sky from it, in cells.
const CLOSE: usize = 4;

/// For each cell: the top of the shade of what is solid, the top and the bottom of the shade of the
/// leaves, and the mean height around it, all in metres. The picture repeats: each cell of the map
/// has its place in it, wherever the player is.
pub(super) fn shade(heights: &Heights, to_sun: Vec3) -> Vec<[f32; 4]> {
    let side = heights.side;
    let flat = to_sun.xz().length().max(1e-3);
    let away = -to_sun.xz() / flat;
    let is_along_x = away.x.abs() >= away.y.abs();
    let (major, minor) = if is_along_x { (away.x, away.y) } else { (away.y, away.x) };
    let slope = minor / major.abs();
    let fall = (to_sun.y / flat).max(LOWEST_SUN) * super::heights::CELL / major.abs();
    // One ray for each cell of the first row, and for those that come in from the side.
    let beside = (slope.abs() * side as f32).ceil() as i32 + 1;
    let rays = side + 2 * beside as usize;
    let mut solid = vec![f32::NEG_INFINITY; rays];
    let mut leaves: Vec<Option<(f32, f32)>> = vec![None; rays];

    let around = heights.around(CLOSE);
    let mut all = vec![[0.0; 4]; side * side];
    for step in 0..side {
        let row = if major > 0.0 { step } else { side - 1 - step };
        let cell_of =
            |column: usize| if is_along_x { column * side + row } else { row * side + column };
        let shift = slope * step as f32;
        for ray in 0..rays {
            let column = (ray as i32 - beside) as f32 + shift;
            let there = usize::try_from(column.round() as i32).ok().filter(|it| *it < side);
            let Some(cell) = there.map(cell_of) else {
                (solid[ray], leaves[ray]) = (f32::NEG_INFINITY, None);
                continue;
            };
            solid[ray] = heights.solid[cell].max(solid[ray] - fall);
            let ground = heights.ground[cell];
            let falls = leaves[ray]
                .map(|(top, bottom)| (top - fall, bottom - fall))
                .filter(|(top, _)| *top > ground);
            let grows = Some(heights.crowns[cell]).filter(|(top, _)| *top > ground);
            leaves[ray] = match (falls, grows) {
                (Some(one), Some(other)) => Some((one.0.max(other.0), one.1.min(other.1))),
                (one, other) => one.or(other),
            };
        }
        for column in 0..side {
            let cell = cell_of(column);
            let ground = heights.ground[cell];
            let ray = column as f32 - shift + beside as f32;
            let (near, share) = (ray.floor() as usize, ray.fract());
            let next = (near + 1).min(rays - 1);
            // Small bumps rise over the ground that the grid knows. They are no shade.
            let high = |ray: usize| {
                if solid[ray] > ground + LOWEST_SHADE { solid[ray] } else { ground - NO_SHADE }
            };
            let leaf = |ray: usize| leaves[ray].unwrap_or(no_leaf(ground));
            let (one, other) = (leaf(near), leaf(next));
            all[wrapped(heights, cell)] = [
                high(near).lerp(high(next), share),
                one.0.lerp(other.0, share),
                one.1.lerp(other.1, share),
                around[cell],
            ];
        }
    }
    all
}

/// Where a cell of the window lies in the picture.
fn wrapped(heights: &Heights, cell: usize) -> usize {
    let side = heights.side as i32;
    let at = heights.from + IVec2::new(cell as i32 % side, cell as i32 / side);
    (at.y.rem_euclid(side) * side + at.x.rem_euclid(side)) as usize
}

/// What the picture holds where no leaf casts a shade: both ends lie below the ground.
fn no_leaf(ground: f32) -> (f32, f32) {
    (ground - NO_SHADE, ground - NO_SHADE)
}

/// A number in 16 bits, as graphics chips read it.
pub(super) fn half(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = (bits >> 16) & 0x8000;
    let power = ((bits >> 23) & 0xff) as i32 - 112;
    let half = match power {
        ..=0 => 0,
        // Rounds up into the next power where it has to.
        1..=30 => (((power as u32) << 10) | ((bits >> 13) & 0x3ff)) + ((bits >> 12) & 1),
        _ => 0x7bff,
    };
    (sign | half) as u16
}
