//! The grids of the ground: fine on a road, and wide beside it.

use std::collections::HashSet;

use benskin_sim::{
    map::{Area, Lot, Map, STRIP, Street},
    relief::{Relief, SIDE_STREET},
};
use bevy::prelude::*;

use super::{HALF_PIECE, PIECE_LENGTH, Piece, Road, Stretch};

/// The most pieces in a stretch of the main street.
const PIECES: usize = 5;
/// The same for the other streets, where many stretches lie side by side.
const PIECES_BESIDE: usize = 2;
/// Rows of cells along a piece of the collider: 25 cm each.
pub const ROWS: u16 = 80;
/// Columns of cells across the road of the collider: 25 cm each.
const ROAD_COLUMNS: u16 = 48;
/// The road is this wide on each side of the middle, in metres.
const ROAD: f32 = 6.0;
/// Beside the road, the columns move apart: distances from the middle, in metres.
const BESIDE: [f32; 4] = [8.0, 11.5, 19.0, STRIP];
/// The same where another street leaves: closer to each other, because the bike rides there. They
/// hold the usual ones, so that two pieces meet.
pub const WITH_A_STREET: [f32; 12] =
    [7.0, 8.0, 9.75, 11.5, 13.25, 15.0, 17.0, 19.0, 21.5, 24.25, 27.0, STRIP];
/// Cells on each side of a square of smooth ground on a hill.
pub(crate) const YARD_CELLS: u16 = 2;
/// Cells on each side of a piece of another street: 50 cm each.
pub const SIDE_CELLS: u16 = 40;

/// Where the corners of the collider are across the main street, from left to right.
#[must_use]
pub fn columns() -> Vec<f32> {
    main_columns(false, false)
}

pub(super) fn main_columns(left: bool, right: bool) -> Vec<f32> {
    let road = (0..=ROAD_COLUMNS)
        .map(|column| ROAD * (2.0 * f32::from(column) / f32::from(ROAD_COLUMNS) - 1.0));
    let beside = |street: bool| -> Vec<f32> {
        if street { WITH_A_STREET.to_vec() } else { BESIDE.to_vec() }
    };
    let left = beside(left).into_iter().rev().map(|side| -side);
    left.chain(road).chain(beside(right)).collect()
}

/// The borders of this many cells of the same length along a piece, around its middle.
#[must_use]
pub fn even(cells: u16) -> Vec<f32> {
    let share = |cell| f32::from(cell) / f32::from(cells) - 0.5;
    (0..=cells).map(|cell| PIECE_LENGTH * share(cell)).collect()
}

/// The corners and triangles of a piece, around its origin.
pub struct Grid {
    /// Corners, row by row along the piece.
    pub corners: Vec<Vec3>,
    /// Corners of each triangle, counter-clockwise from above.
    pub triangles: Vec<[u32; 3]>,
    /// Corners in a row, from left to right.
    pub columns: u32,
}

impl Grid {
    /// The piece centred at `middle`, with corners at these places along `x` and along `z` around
    /// it.
    #[must_use]
    pub fn over(relief: &Relief, middle: (f32, f32), columns: &[f32], rows: &[f32]) -> Self {
        let exact = |x: f32, z: f32| relief.ground(middle.0 + x, middle.1 + z);
        let is_main = columns.last() == Some(&STRIP);
        // Beside the main road, the ground is straight over the cells of another street, so that
        // the player sees the ground that the bike rides on.
        let height = |x: f32, z: f32| {
            if !is_main || x.abs() <= ROAD {
                return exact(x, z);
            }
            let cell = PIECE_LENGTH / f32::from(SIDE_CELLS);
            let from = (z / cell).floor() * cell;
            let share = (z - from) / cell;
            if share == 0.0 {
                return exact(x, z);
            }
            exact(x, from) + (exact(x, from + cell) - exact(x, from)) * share
        };
        // The next piece may have only the usual columns: no step may show between the two.
        let shared = |x: f32, z: f32| {
            if !is_main || x.abs() <= ROAD {
                return height(x, z);
            }
            let after = BESIDE.iter().position(|&side| side >= x.abs()).unwrap_or_default();
            let from = if after == 0 { ROAD } else { BESIDE[after - 1] };
            let share = (x.abs() - from) / (BESIDE[after] - from);
            let at = |side: f32| height(side.copysign(x), z);
            at(from) + (at(BESIDE[after]) - at(from)) * share
        };
        let ends = [rows.first(), rows.last()];
        let mut corners = Vec::with_capacity(columns.len() * rows.len());
        for z in rows {
            let is_end = ends.contains(&Some(z));
            corners.extend(
                columns
                    .iter()
                    .map(|&x| Vec3::new(x, if is_end { shared(x, *z) } else { height(x, *z) }, *z)),
            );
        }

        let columns = columns.len() as u32;
        let mut triangles = Vec::new();
        for row in 0..rows.len().saturating_sub(1) as u32 {
            for column in 0..columns - 1 {
                let corner = row * columns + column;
                let next = corner + columns;
                triangles.push([corner, next, corner + 1]);
                triangles.push([corner + 1, next, next + 1]);
            }
        }
        Self { corners, triangles, columns }
    }
}

/// Every stretch of road of a map.
#[must_use]
pub fn stretches(map: &Map) -> Vec<Stretch> {
    let others: Vec<&Street> = map.streets.iter().filter(|street| !street.main).collect();
    // The ground of a street is uneven up to there.
    let sides: Vec<Lot> = others.iter().map(|street| street.area(0.0).grown(SIDE_STREET)).collect();

    let (far, near) = ends_of_the_strip(map);
    let pieces: Vec<_> = middles(far, near)
        .map(|z| {
            let leaves = |side: f32| {
                let beside = Area::around((side * STRIP / 2.0, z), (STRIP / 2.0, HALF_PIECE));
                sides.iter().any(|street| street.overlaps(beside))
            };
            Piece { road: Road::Main { left: leaves(-1.0), right: leaves(1.0) }, middle: (0.0, z) }
        })
        .collect();
    let mut stretches: Vec<Stretch> =
        pieces.chunks(PIECES).map(|part| Stretch::new(part.to_vec())).collect();

    let pieces: Vec<Piece> = squares(map)
        .into_iter()
        .filter_map(|middle| {
            let square = Area::around(middle, (HALF_PIECE, HALF_PIECE));
            let mut here = others.iter().zip(&sides).filter(|(_, side)| side.overlaps(square));
            let (street, _) = here.next()?;
            let ahead = street.ahead();
            let is_alone = here.next().is_none() && street.passes(middle);
            let road = match (is_alone, ahead.0 == 0.0, ahead.1 == 0.0) {
                (true, true, _) => Road::Along,
                (true, _, true) => Road::Across,
                _ => Road::Crossing,
            };
            Some(Piece { road, middle })
        })
        .collect();
    let follows = |one: &Piece, other: &Piece| {
        let step = (other.middle.0 - one.middle.0, other.middle.1 - one.middle.1);
        one.road == other.road && step.0.max(step.1) < PIECE_LENGTH * 1.5
    };
    // Each stretch is one row of squares, so that its ground is a rectangle.
    let (mut along, across): (Vec<Piece>, Vec<Piece>) =
        pieces.into_iter().partition(|piece| piece.road == Road::Along);
    along.sort_by(|one, other| one.middle.0.total_cmp(&other.middle.0));
    for row in across
        .chunk_by(|one, other| one.middle.1 == other.middle.1 && follows(one, other))
        .chain(along.chunk_by(|one, other| one.middle.0 == other.middle.0 && follows(one, other)))
    {
        stretches.extend(row.chunks(PIECES_BESIDE).map(|part| Stretch::new(part.to_vec())));
    }
    stretches
}

/// Where the ground of the main street starts and ends along `z`: the lowest place first.
pub(super) fn ends_of_the_strip(map: &Map) -> (f32, f32) {
    let main = map.streets.iter().filter(|street| street.main);
    let ends = main.flat_map(|street| [street.from.1, street.to.1]);
    let (far, near) = ends.fold((0.0f32, 0.0f32), |(far, near), z| (far.min(z), near.max(z)));
    // It takes whole squares of the ground, also where the street ends within one.
    let first = map.ground.first().map_or(0.0, |area| area.low.1);
    let squares = |z: f32| (z - first) / PIECE_LENGTH;
    (first + squares(far).floor() * PIECE_LENGTH, first + squares(near).ceil() * PIECE_LENGTH)
}

/// The squares beside the strip of the main street, by their middle, row by row: `z` changes last.
pub(crate) fn squares(map: &Map) -> Vec<(f32, f32)> {
    let mut squares = Vec::new();
    for area in &map.ground {
        for z in middles(area.low.1, area.high.1) {
            squares.extend(middles(area.low.0, area.high.0).map(|x| (x, z)));
        }
    }
    let (far, near) = ends_of_the_strip(map);
    squares.retain(|&(x, z)| x.abs() > STRIP || !(far..near).contains(&z));
    squares.sort_by(|one, other| one.1.total_cmp(&other.1).then(one.0.total_cmp(&other.0)));
    // Two areas of the ground may have the same square.
    squares.dedup();
    // `banks.rs` cuts the others along the water.
    let whole = |(x, z): (f32, f32)| (x as i32, z as i32);
    let cut: HashSet<_> = map.waters.squares().iter().map(|cut| whole(cut.middle())).collect();
    squares.retain(|&square| !cut.contains(&whole(square)));
    squares
}

/// The middle of each piece between two places.
fn middles(from: f32, to: f32) -> impl Iterator<Item = f32> {
    let pieces = ((to - from) / PIECE_LENGTH).floor() as u16;
    (0..pieces).map(move |piece| from + (f32::from(piece) + 0.5) * PIECE_LENGTH)
}

/// The squares of level ground that no street covers, by their middle. They are as large as the
/// piece of a street.
#[must_use]
pub fn yards(map: &Map) -> Vec<(f32, f32)> {
    let covered: HashSet<(i32, i32)> = stretches(map)
        .iter()
        .flat_map(|stretch| &stretch.pieces)
        .map(|piece| (piece.middle.0 as i32, piece.middle.1 as i32))
        .collect();
    let mut yards = squares(map);
    yards.retain(|(x, z)| !covered.contains(&(*x as i32, *z as i32)));
    yards
}

/// The yards of the map, as corners around the origin of the map.
#[must_use]
pub fn yards_grid(relief: &Relief, map: &Map) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    smooth_grid(relief, &yards(map), YARD_CELLS)
}

/// Whether the smooth ground of the square around this middle climbs. The top of a plateau does not.
pub(super) fn is_sloped(relief: &Relief, (x, z): (f32, f32)) -> bool {
    const SIDES: [f32; 3] = [-HALF_PIECE, 0.0, HALF_PIECE];
    let half = PIECE_LENGTH / 2.0;
    if !relief.is_hilly(&Area::around((x, z), (half, half))) {
        return false;
    }
    let height = relief.lifted(x, z);
    let around = SIDES.iter().flat_map(|right| SIDES.map(|down| (x + right, z + down)));
    around.into_iter().any(|(x, z)| (relief.lifted(x, z) - height).abs() > 1e-3)
}

/// The smooth ground of these squares, as corners around the origin of the map. Level ground has two
/// triangles for each block: one large triangle looks the same as many small ones. On a hill, each
/// square has this many cells on each side. The squares come row by row: `z` changes last.
#[must_use]
pub fn smooth_grid(
    relief: &Relief,
    squares: &[(f32, f32)],
    cells: u16,
) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (hilly, level): (Vec<_>, Vec<_>) =
        squares.iter().copied().partition(|&middle| is_sloped(relief, middle));
    let borders = even(cells);
    let cells = hilly.iter().flat_map(|(x, z)| {
        let rows = borders.windows(2);
        rows.flat_map(|row| borders.windows(2).map(move |column| (row, column))).map(
            move |(row, column)| Area {
                low: (x + column[0], z + row[0]),
                high: (x + column[1], z + row[1]),
            },
        )
    });
    let (mut corners, mut triangles) = (Vec::new(), Vec::new());
    for block in blocks(&level).into_iter().chain(cells) {
        let first = corners.len() as u32;
        let (low, high) = (block.low, block.high);
        corners.extend(
            [(low.0, low.1), (high.0, low.1), (low.0, high.1), (high.0, high.1)]
                .map(|(x, z)| Vec3::new(x, relief.lifted(x, z), z)),
        );
        triangles.push([first, first + 2, first + 1]);
        triangles.push([first + 1, first + 2, first + 3]);
    }
    (corners, triangles)
}

/// The rows of these squares, and rows with the same two ends as one block. The squares come row by
/// row: `z` changes last.
pub(super) fn blocks(yards: &[(f32, f32)]) -> Vec<Area> {
    let half = PIECE_LENGTH / 2.0;
    let next = |one: &(f32, f32), other: &(f32, f32)| {
        one.1 == other.1 && other.0 - one.0 < PIECE_LENGTH * 1.5
    };
    let mut blocks: Vec<Area> = Vec::new();
    for row in yards.chunk_by(next) {
        let (Some(&(left, z)), Some(&(right, _))) = (row.first(), row.last()) else { continue };
        let (left, right) = (left - half, right + half);
        let above = blocks
            .iter_mut()
            .find(|above| above.high.1 == z - half && above.low.0 == left && above.high.0 == right);
        match above {
            Some(above) => above.high.1 = z + half,
            None => {
                blocks.push(Area { low: (left, z - half), high: (right, z + half) });
            }
        }
    }
    blocks
}
