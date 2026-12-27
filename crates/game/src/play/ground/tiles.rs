//! Hills with few triangles, and without a gap between them.

use std::collections::BTreeSet;

use benskin_sim::{map::Area, relief::Relief};
use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

use super::{PIECE_LENGTH, YARD_CELLS, blocks, is_sloped, smooth_grid};

/// Two triangles are one where the ground between their corners is at most this much higher or lower than a
/// straight line, in metres. Nobody sees it from near.
const NEAR_BULGE: f32 = 0.03;
/// The same from far: about two dots on a phone.
pub const FAR_BULGE: f32 = 0.35;
/// The same for ground that is more than 300 metres away.
pub const DISTANT_BULGE: f32 = 0.6;

/// The number of a cell along `x` and along `z`.
type Number = (i32, i32);

/// The middles of squares.
type Squares = Vec<(f32, f32)>;

/// Corners around the origin of the map, and triangles between them.
type Made = (Vec<Vec3>, Vec<[u32; 3]>);

/// The smooth ground of these squares from near, as [`smooth_grid`] makes it. Where the ground is nearly
/// straight, all cells of a square on a slope share their triangles. The squares come row by row: `z` changes
/// last.
#[must_use]
pub fn near_grid(relief: &Relief, squares: &[(f32, f32)]) -> Made {
    let (sloped, level): (Vec<_>, Vec<_>) =
        squares.iter().partition(|&&middle| is_sloped(relief, middle));
    let mut made = smooth_grid(relief, &level, YARD_CELLS);
    let slopes = tiled(|x, z| relief.lifted(x, z), &sloped, YARD_CELLS, NEAR_BULGE);
    let first = made.0.len() as u32;
    made.0.extend(slopes.0);
    made.1.extend(slopes.1.into_iter().map(|it| it.map(|corner| corner + first)));
    made
}

/// These squares from far, with at most this bulge. `height` says how high the corners of the squares are.
pub fn far_grid(height: impl Fn(f32, f32) -> f32, squares: &[(f32, f32)], bulge: f32) -> Made {
    let (ragged, whole) = ragged_and_whole(&height, squares);
    let mut made = tiled(&height, &whole, 1, bulge);
    for Area { low, high } in blocks(&ragged) {
        let first = made.0.len() as u32;
        let corners = [(low.0, low.1), (high.0, low.1), (low.0, high.1), (high.0, high.1)];
        made.0.extend(corners.map(|(x, z)| Vec3::new(x, height(x, z), z)));
        made.1.extend([[first, first + 2, first + 1], [first + 1, first + 2, first + 3]]);
    }
    made
}

/// The level squares beside a river or at the edge, row by row, and the other ones. Triangles of all sizes
/// would become small there. Long blocks are fewer.
fn ragged_and_whole(
    height: impl Fn(f32, f32) -> f32,
    squares: &[(f32, f32)],
) -> (Squares, Squares) {
    let Some(&first) = squares.first() else { return default() };
    let origin = origin(first);
    let number = |(x, z): (f32, f32)| {
        let at = (Vec2::new(x, z) - origin) / PIECE_LENGTH;
        at.round().as_ivec2().div_euclid(IVec2::splat(RAGGED))
    };
    let mut full: HashMap<IVec2, i32> = HashMap::default();
    for &square in squares {
        *full.entry(number(square)).or_default() += 1;
    }
    let half = PIECE_LENGTH / 2.0;
    let is_level = |(x, z): (f32, f32)| {
        let around = [(half, -half), (-half, half), (half, half)];
        let corner = height(x - half, z - half);
        around.iter().all(|it| (height(x + it.0, z + it.1) - corner).abs() < 1e-3)
    };
    let (mut ragged, whole): (Squares, Squares) = squares
        .iter()
        .partition(|&&it| full.get(&number(it)) != Some(&(RAGGED * RAGGED)) && is_level(it));
    ragged.sort_by(|one, other| one.1.total_cmp(&other.1).then(one.0.total_cmp(&other.0)));
    (ragged, whole)
}

/// All squares of a map lie on one grid. This is the middle of its first one, the same for any of them.
fn origin((x, z): (f32, f32)) -> Vec2 {
    Vec2::new(x.rem_euclid(PIECE_LENGTH), z.rem_euclid(PIECE_LENGTH))
}

/// So many squares side by side must be there for large triangles.
const RAGGED: i32 = 4;

/// These squares, each with so many cells on each side. Large triangles are cut in two again and again, where
/// the ground is not straight. Both triangles beside a cut are cut at the same corner, so no gap opens.
fn tiled(
    height: impl Fn(f32, f32) -> f32,
    squares: &[(f32, f32)],
    cells: u16,
    bulges: f32,
) -> Made {
    let Some(&first) = squares.first() else { return default() };
    let side = PIECE_LENGTH / f32::from(cells);
    let origin = origin(first);
    let number = |(x, z): (f32, f32)| -> Number {
        let at = (Vec2::new(x, z) - origin) / PIECE_LENGTH;
        (at.round().as_ivec2() * i32::from(cells)).into()
    };
    let cells_of = |(x, z): Number| {
        let cells = i32::from(cells);
        (0..cells).flat_map(move |row| (0..cells).map(move |column| (x + column, z + row)))
    };
    let all: HashSet<Number> = squares.iter().flat_map(|&it| cells_of(number(it))).collect();
    let low = origin - PIECE_LENGTH / 2.0;
    let mut known: HashMap<Number, Vec3> = HashMap::default();
    let mut corner = |it: Number| {
        *known.entry(it).or_insert_with(|| {
            let at = low + IVec2::from(it).as_vec2() * side;
            Vec3::new(at.x, height(at.x, at.y), at.y)
        })
    };
    let largest: BTreeSet<Number> =
        all.iter().map(|it| (it.0.div_euclid(LARGEST), it.1.div_euclid(LARGEST))).collect();
    let whole = |&(x, z): &Number| {
        let at = |right, down| ((x + right) * LARGEST, (z + down) * LARGEST);
        [Triangle([at(0, 0), at(1, 1), at(1, 0)]), Triangle([at(1, 1), at(0, 0), at(0, 1)])]
    };

    // From the smallest triangles to the largest: whether each lies on the squares, and where it is cut.
    let mut sizes: Vec<Vec<Triangle>> = vec![largest.iter().flat_map(whole).collect()];
    while sizes[sizes.len() - 1][0].cut().is_some() {
        let smaller = sizes[sizes.len() - 1].iter().flat_map(|it| it.cut().into_iter().flatten());
        sizes.push(smaller.collect());
    }
    let mut lies: Vec<Lies> = Vec::new();
    let mut cuts: HashSet<Number> = HashSet::default();
    for triangles in sizes.iter().rev() {
        let mut these = Vec::with_capacity(triangles.len());
        for (index, triangle) in triangles.iter().enumerate() {
            let Some(parts) = triangle.cut() else {
                these.push(if all.contains(&triangle.cell()) { Lies::On } else { Lies::Beside });
                continue;
            };
            let on =
                if lies[2 * index] == lies[2 * index + 1] { lies[2 * index] } else { Lies::Both };
            these.push(on);
            let Triangle([one, other, _]) = *triangle;
            let middle = triangle.middle();
            let is_cut = |it: &Triangle| it.cut().is_some() && cuts.contains(&it.middle());
            let is_bent = |corner: &mut dyn FnMut(Number) -> Vec3, bulges: f32| {
                let straight = corner(one).midpoint(corner(other)).y;
                (straight - corner(middle).y).abs() >= bulges
            };
            let around = [(-1, -1), (0, -1), (-1, 0), (0, 0)];
            let is_edge = || {
                (one.0 == other.0 || one.1 == other.1)
                    && !around.iter().all(|it| all.contains(&(middle.0 + it.0, middle.1 + it.1)))
            };
            if on == Lies::Both
                || on == Lies::On
                    && (parts.iter().any(is_cut)
                        || is_bent(&mut corner, if is_edge() { 0.001 } else { bulges }))
            {
                cuts.insert(middle);
            }
        }
        lies = these;
    }

    let (mut corners, mut triangles) = (Vec::new(), Vec::new());
    let mut places: HashMap<Number, u32> = HashMap::default();
    let mut left: Vec<Triangle> = largest.iter().flat_map(whole).collect();
    while let Some(triangle) = left.pop() {
        match triangle.cut() {
            Some(parts) if cuts.contains(&triangle.middle()) => left.extend(parts),
            _ if all.contains(&triangle.cell()) => triangles.push(triangle.0.map(|it| {
                *places.entry(it).or_insert_with(|| {
                    corners.push(corner(it));
                    corners.len() as u32 - 1
                })
            })),
            _ => {}
        }
    }
    (corners, triangles)
}

/// The most cells along one side of a triangle.
const LARGEST: i32 = 16;

/// Whether a triangle lies on the squares of a mesh.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lies {
    On,
    Beside,
    Both,
}

/// Half of a square, by its corners, clockwise in numbers. The right angle is at the last one.
#[derive(Clone, Copy)]
struct Triangle([Number; 3]);

impl Triangle {
    /// The middle of its longest side, where it is cut.
    fn middle(&self) -> Number {
        let [one, other, _] = self.0;
        ((one.0 + other.0) / 2, (one.1 + other.1) / 2)
    }

    /// Its two halves. Half of a cell stays whole.
    fn cut(&self) -> Option<[Self; 2]> {
        let [one, other, last] = self.0;
        let is_half_a_cell = (one.0 - other.0).abs() == 1;
        let middle = self.middle();
        (!is_half_a_cell).then_some([Self([last, one, middle]), Self([other, last, middle])])
    }

    /// A cell under it.
    fn cell(&self) -> Number {
        let sum = |of: fn(&Number) -> i32| self.0.iter().map(of).sum::<i32>().div_euclid(3);
        (sum(|it| it.0), sum(|it| it.1))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use benskin_sim::{map::Map, region::Region};

    use super::*;

    /// The sides that only one triangle has, in pieces of this length, and how high their two ends are.
    fn open_sides((corners, triangles): &Made, length: f32) -> BTreeMap<[[i32; 2]; 2], [f32; 2]> {
        let at = |it: Vec3| it.xz().round().as_ivec2().to_array();
        let mut sides = BTreeMap::new();
        for triangle in triangles {
            let [one, two, three] = triangle.map(|it| corners[it as usize]);
            for (from, to) in [(one, two), (two, three), (three, one)] {
                let count = ((to - from).xz().abs().max_element() / length).round() as u16;
                for piece in 0..count {
                    let [start, end] = [piece, piece + 1]
                        .map(|it| from.lerp(to, f32::from(it) / f32::from(count)));
                    if sides.remove(&[at(end), at(start)]).is_none() {
                        sides.insert([at(start), at(end)], [start.y, end.y]);
                    }
                }
            }
        }
        sides
    }

    #[test]
    fn hills_have_fewer_triangles_and_no_new_gap() {
        let map = Map::of(Region::MountainTown, 21);
        let relief = Relief::of(&map);
        let squares = (0..40).flat_map(|row| (0..40).map(move |column| (row, column)));
        let squares: Vec<_> = squares
            .map(|(row, column)| (column as f32 * 20.0 - 390.0, row as f32 * 20.0 - 390.0))
            .filter(|&it| is_sloped(&relief, it))
            .collect();
        let height = |x: f32, z: f32| relief.lifted(x, z);
        for (cells, bulges, most) in [(YARD_CELLS, NEAR_BULGE, 90), (1, FAR_BULGE, 70)] {
            let side = PIECE_LENGTH / f32::from(cells);
            let all = smooth_grid(&relief, &squares, cells);
            let few = tiled(height, &squares, cells, bulges);
            assert!(few.1.len() * 100 < all.1.len() * most, "{} of {}", few.1.len(), all.1.len());
            let (few_sides, all_sides) = (open_sides(&few, side), open_sides(&all, side));
            assert!(few_sides.keys().eq(all_sides.keys()), "a gap, or ground where none was");
            let mut heights = few_sides.values().flatten().zip(all_sides.values().flatten());
            assert!(heights.all(|(one, other)| (one - other).abs() < 0.01), "a gap at the edge");
            for [one, two, three] in few.1 {
                let [one, two, three] = [one, two, three].map(|it| few.0[it as usize]);
                assert!((two - one).cross(three - one).y > 1.0, "a triangle lies upside down");
            }
        }
    }
}
