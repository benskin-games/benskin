//! Hills as they look from far: with few triangles, and without a gap between them.

use std::collections::HashSet;

use benskin_sim::{map::Area, relief::Relief};
use bevy::prelude::*;

use super::{PIECE_LENGTH, smooth_grid};

/// Four squares are one tile where the ground between its corners is at most this much higher or lower than a
/// straight line, in metres. From so far, that is about two dots on a phone.
const BULGES: f32 = 0.35;

/// The number of a square along `x` and along `z`.
type Number = (i32, i32);

/// The smooth ground of these squares from far, as corners around the origin of the map. Where the ground is
/// nearly straight, four squares on a hill share their triangles. Two tiles beside each other agree on the
/// corners between them, so no gap opens. The squares come row by row: `z` changes last.
#[must_use]
pub fn far_grid(relief: &Relief, squares: &[(f32, f32)]) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let half = PIECE_LENGTH / 2.0;
    let Some(&first) = squares.first() else { return default() };
    let number = |(x, z): (f32, f32)| -> Option<Number> {
        let at = ((Vec2::new(x, z) - Vec2::from(first)) / PIECE_LENGTH).as_dvec2();
        ((at - at.round()).abs().max_element() < 0.01).then(|| at.round().as_ivec2().into())
    };
    let is_hilly = |middle: (f32, f32)| relief.is_hilly(&Area::around(middle, (half, half)));
    let hilly: HashSet<Number> =
        squares.iter().filter(|it| is_hilly(**it)).filter_map(|&it| number(it)).collect();
    let is_whole = |(x, z): Number| {
        [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|it| hilly.contains(&(x + it.0, z + it.1)))
    };
    let corner = |x: i32, z: i32| {
        let at = Vec2::from(first) + IVec2::new(x, z).as_vec2() * PIECE_LENGTH - half;
        Vec3::new(at.x, relief.lifted(at.x, at.y), at.y)
    };
    let is_straight =
        |one: Vec3, at: Vec3, other: Vec3| (one.midpoint(other).y - at.y).abs() < BULGES;

    let mut tiles = Vec::new();
    for &(x, z) in &hilly {
        let is_first = x.rem_euclid(2) == 0 && z.rem_euclid(2) == 0;
        if !is_first || !is_whole((x, z)) {
            continue;
        }
        let middle = corner(x + 1, z + 1);
        let crosses = [[(0, 0), (2, 2)], [(2, 0), (0, 2)]];
        if crosses.iter().all(|[one, other]| {
            is_straight(corner(x + one.0, z + one.1), middle, corner(x + other.0, z + other.1))
        }) {
            tiles.push((x, z));
        }
    }
    tiles.sort_unstable();
    let in_a_tile: HashSet<Number> =
        tiles.iter().flat_map(|&(x, z)| [(x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1)]).collect();
    let alone: Vec<_> = squares
        .iter()
        .copied()
        .filter(|&it| number(it).is_none_or(|it| !in_a_tile.contains(&it)))
        .collect();

    let (mut corners, mut triangles) = smooth_grid(relief, &alone, 1);
    for (x, z) in tiles {
        // Counter-clockwise from above, each side with the tile behind it.
        let sides = [
            ((0, 0), (0, 2), (-2, 0)),
            ((0, 2), (2, 2), (0, 2)),
            ((2, 2), (2, 0), (2, 0)),
            ((2, 0), (0, 0), (0, -2)),
        ];
        let mut around = Vec::with_capacity(8);
        // The triangles start in the middle of a side, if one is left: from a corner, some would be a line.
        let mut start = 0;
        for (from, to, next) in sides {
            let [one, other] = [from, to].map(|it: Number| corner(x + it.0, z + it.1));
            let between = corner(x + (from.0 + to.0) / 2, z + (from.1 + to.1) / 2);
            around.push(one);
            let is_shared = in_a_tile.contains(&(x + next.0, z + next.1));
            if !is_shared || !is_straight(one, between, other) {
                start = around.len();
                around.push(between);
            }
        }
        around.rotate_left(start);
        let first = corners.len() as u32;
        let count = around.len() as u32;
        corners.append(&mut around);
        triangles.extend((2..count).map(|it| [first, first + it - 1, first + it]));
    }
    (corners, triangles)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use benskin_sim::{map::Map, region::Region};

    use super::*;

    /// How often each side of a triangle is there, in the direction that it goes around it.
    fn open_sides((corners, triangles): &(Vec<Vec3>, Vec<[u32; 3]>)) -> HashSet<[[i32; 3]; 2]> {
        let at = |it: u32| (corners[it as usize] * 100.0).round().as_ivec3().to_array();
        let mut sides: HashMap<[[i32; 3]; 2], i32> = HashMap::new();
        for [one, two, three] in triangles {
            for (from, to) in [(one, two), (two, three), (three, one)] {
                *sides.entry([at(*from), at(*to)]).or_default() += 1;
            }
        }
        let is_open = |side: &[[i32; 3]; 2]| !sides.contains_key(&[side[1], side[0]]);
        sides.keys().filter(|side| is_open(side)).copied().collect()
    }

    #[test]
    fn hills_from_far_have_fewer_triangles_and_no_new_gap() {
        let map = Map::of(Region::MountainTown, 21);
        let relief = Relief::of(&map);
        let squares: Vec<_> = (0..40)
            .flat_map(|row| (0..40).map(move |column| (row, column)))
            .map(|(row, column)| (column as f32 * 20.0 - 390.0, row as f32 * 20.0 - 390.0))
            .collect();
        let half = PIECE_LENGTH / 2.0;
        let is_hilly = |it: &(f32, f32)| relief.is_hilly(&Area::around(*it, (half, half)));
        let squares: Vec<_> = squares.into_iter().filter(is_hilly).collect();
        let (all, few) = (smooth_grid(&relief, &squares, 1), far_grid(&relief, &squares));
        assert!(few.1.len() * 4 < all.1.len() * 3, "{} of {}", few.1.len(), all.1.len());
        assert_eq!(open_sides(&few), open_sides(&all));
        for [one, two, three] in few.1 {
            let [one, two, three] = [one, two, three].map(|it| few.0[it as usize]);
            assert!((two - one).cross(three - one).y > 1.0, "a triangle lies upside down");
        }
    }
}
