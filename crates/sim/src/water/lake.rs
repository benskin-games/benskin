//! A lake: water with a shore all around it, of any shape, with islands.
//!
//! A river and the sea follow a line. The shore of a lake turns back on itself, so its ground is known at
//! the corners of a fine grid instead. Between them, it is flat triangles: the player sees them, and the
//! bike rides on the same ones.

use std::sync::Arc;

use super::{LEVEL, Waters, course::Point};
use crate::map::{Area, Lot};

/// From one corner of the grid to the next, in metres. A square of the ground has whole cells of it.
const STEP: f32 = 4.0;
/// The borders of the squares of the ground lie this far past a multiple of 20 metres.
const BORDERS: Point = (10.0, 0.0);
/// Side of a square of the ground, in metres.
const SQUARE: f32 = 20.0;
/// Height of the ground, by how far out from the shore it is: the bank, mud that one sees through the
/// water, then the bed.
const PROFILE: [(f32, f32); 5] =
    [(-5.0, 0.0), (-2.0, -0.35), (0.0, LEVEL), (2.5, LEVEL - 0.25), (11.0, LEVEL - 2.3)];

/// A lake.
#[derive(Debug, Clone)]
pub(super) struct Lake {
    /// The first corner of the grid.
    low: Point,
    /// So many corners are in a row.
    columns: usize,
    /// How far out from the nearest shore each corner is, row by row: less than 0 on land.
    outs: Arc<[f32]>,
    /// The shore, then the islands.
    shores: Arc<[Vec<Point>]>,
}

impl PartialEq for Lake {
    /// The shores say all the rest.
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.shores, &other.shores) || self.shores == other.shores
    }
}

/// A piece of the ground of a lake: its corners, counter-clockwise from above.
pub(super) type Piece = Vec<[f32; 3]>;

/// How high the ground is, so far out from the shore.
fn profile(out: f32) -> f32 {
    let ([(first, highest), ..], [.., (last, lowest)]) = (PROFILE, PROFILE);
    if out <= first {
        return highest;
    }
    let part = PROFILE.windows(2).find(|ends| out < ends[1].0);
    part.filter(|_| out < last).map_or(lowest, |ends| {
        let ((from, high), (to, low)) = (ends[0], ends[1]);
        high + (low - high) * (out - from) / (to - from)
    })
}

/// How far a place is from the part between two points.
fn away((x, z): Point, from: Point, to: Point) -> f32 {
    let (dx, dz) = (to.0 - from.0, to.1 - from.1);
    let long = (dx * dx + dz * dz).max(f32::MIN_POSITIVE);
    let share = (((x - from.0) * dx + (z - from.1) * dz) / long).clamp(0.0, 1.0);
    (x - from.0 - share * dx).hypot(z - from.1 - share * dz)
}

/// The parts of a shore: from each point to the next one, and from the last one to the first.
fn parts(shore: &[Point]) -> impl Iterator<Item = (Point, Point)> {
    shore.iter().copied().zip(shore.iter().copied().cycle().skip(1))
}

/// How far out from the nearest of these shores a place is.
fn out(shores: &[Vec<Point>], at: Point) -> f32 {
    let (mut nearest, mut is_wet) = (f32::MAX, false);
    for (from, to) in shores.iter().flat_map(|shore| parts(shore)) {
        nearest = nearest.min(away(at, from, to));
        // A line from here to the east crosses the shore once more: we are on its other side.
        let is_between = (from.1 > at.1) != (to.1 > at.1);
        if is_between && at.0 < from.0 + (to.0 - from.0) * (at.1 - from.1) / (to.1 - from.1) {
            is_wet = !is_wet;
        }
    }
    if is_wet { nearest } else { -nearest }
}

impl Lake {
    /// The water inside the first of these shores and outside of the others. `None` without a shore.
    pub(super) fn inside(shores: &[Vec<Point>]) -> Option<Self> {
        let shore = shores.first().filter(|shore| shore.len() > 2)?;
        let ends = |along: fn(&Point) -> f32, border: f32| {
            let low = shore.iter().map(along).fold(f32::MAX, f32::min);
            let high = shore.iter().map(along).fold(f32::MIN, f32::max);
            let first = ((low - SQUARE - border) / SQUARE).floor() * SQUARE + border;
            (first, ((high + SQUARE - first) / SQUARE).ceil() * (SQUARE / STEP))
        };
        let (left, columns) = ends(|it| it.0, BORDERS.0);
        let (top, rows) = ends(|it| it.1, BORDERS.1);
        let (columns, rows) = (columns as u16 + 1, rows as u16 + 1);
        let corner =
            |column: u16, row: u16| (left + f32::from(column) * STEP, top + f32::from(row) * STEP);
        let outs = (0..rows)
            .flat_map(|row| (0..columns).map(move |column| (column, row)))
            .map(|(column, row)| out(shores, corner(column, row)));
        Some(Self {
            low: (left, top),
            columns: usize::from(columns),
            outs: outs.collect(),
            shores: shores.into(),
        })
    }

    /// The shore, then the islands. The last point of each joins the first one.
    pub(super) fn shores(&self) -> &[Vec<Point>] {
        &self.shores
    }

    fn rows(&self) -> usize {
        self.outs.len() / self.columns
    }

    /// The area of the grid.
    fn area(&self) -> Area {
        let size = |count: usize| (count - 1) as f32 * STEP;
        let (x, z) = self.low;
        Area { low: self.low, high: (x + size(self.columns), z + size(self.rows())) }
    }

    fn out_at(&self, column: usize, row: usize) -> f32 {
        self.outs[row * self.columns + column]
    }

    /// The three corners around a place inside the grid: what `of` says of each, by its share.
    fn mixed(&self, (x, z): Point, of: impl Fn(f32) -> f32) -> f32 {
        let place = |at: f32, low: f32, count: usize| {
            let cells = (at - low) / STEP;
            let cell = (cells.max(0.0) as usize).min(count - 2);
            (cell, cells - cell as f32)
        };
        let (column, across) = place(x, self.low.0, self.columns);
        let (row, along) = place(z, self.low.1, self.rows());
        let corner = |right: usize, down: usize| of(self.out_at(column + right, row + down));
        // The two triangles of a cell meet between its first and its last corner.
        if across > along {
            corner(0, 0) * (1.0 - across) + corner(1, 0) * (across - along) + corner(1, 1) * along
        } else {
            corner(0, 0) * (1.0 - along) + corner(0, 1) * (along - across) + corner(1, 1) * across
        }
    }

    /// The height of the bank or of the bed: 0 on level ground.
    pub(super) fn height(&self, x: f32, z: f32) -> f32 {
        if self.area().contains(x, z) { self.mixed((x, z), profile) } else { 0.0 }
    }

    /// How far out from the nearest shore a place is, in metres: less than 0 on land.
    pub(super) fn out(&self, x: f32, z: f32) -> f32 {
        let area = self.area();
        let inside = (x.clamp(area.low.0, area.high.0), z.clamp(area.low.1, area.high.1));
        self.mixed(inside, |out| out) - area.distance(x, z)
    }

    /// Distance to the ground that is not level: 0 on it. Never more than it is.
    pub(super) fn distance(&self, x: f32, z: f32) -> f32 {
        // A triangle is not level when one of its corners is not.
        let bank = STEP * std::f32::consts::SQRT_2 - PROFILE[0].0;
        (-bank - self.out(x, z)).max(0.0)
    }

    /// Whether some of a rectangle is not level.
    pub(super) fn is_in(&self, lot: &Lot) -> bool {
        let ((x, z), (width, length)) = (lot.middle(), lot.size());
        if self.distance(x, z) > width.hypot(length) / 2.0 {
            return false;
        }
        let steps = |metres: f32| (metres / 2.0).ceil().max(1.0) as u16;
        let (columns, rows) = (steps(width), steps(length));
        let [one, next, _, last] = lot.corners();
        (0..=rows).any(|row| {
            (0..=columns).any(|column| {
                let across = f32::from(column) / f32::from(columns);
                let along = f32::from(row) / f32::from(rows);
                let at = |of: fn(Point) -> f32| {
                    of(one) + (of(next) - of(one)) * across + (of(last) - of(one)) * along
                };
                self.distance(at(|it| it.0), at(|it| it.1)) == 0.0
            })
        })
    }

    /// The corners of the grid in this square, by their column and row.
    fn cells(&self, square: &Area) -> Option<(usize, usize, usize)> {
        let (x, z) = square.middle();
        if !self.area().contains(x, z) {
            return None;
        }
        let first = |at: f32, low: f32| ((at - low) / STEP).round() as usize;
        let count = (square.size().0 / STEP).round() as usize;
        Some((first(square.low.0, self.low.0), first(square.low.1, self.low.1), count))
    }

    /// Whether some of a square of the ground is not level.
    pub(super) fn touches(&self, square: &Area) -> bool {
        let Some((column, row, count)) = self.cells(square) else { return false };
        (row..=row + count).any(|row| {
            (column..=column + count).any(|column| self.out_at(column, row) > PROFILE[0].0)
        })
    }

    /// The ground of a square, as flat pieces. `None` where all of it is level at height 0.
    pub(super) fn pieces(&self, square: &Area) -> Option<Vec<Piece>> {
        let (first, top, count) = self.cells(square).filter(|_| self.touches(square))?;
        let corner = |column: usize, row: usize| {
            let x = square.low.0 + (column - first) as f32 * STEP;
            let z = square.low.1 + (row - top) as f32 * STEP;
            [x, profile(self.out_at(column, row)), z]
        };
        let around = |(left, right): (usize, usize), (back, front): (usize, usize)| {
            [corner(left, back), corner(left, front), corner(right, front), corner(right, back)]
        };
        let whole = (first, first + count);
        // Far out, the bed is level, and one piece is enough for all of it.
        let is_level = |rows: (usize, usize), columns: (usize, usize)| {
            let height = corner(columns.0, rows.0)[1];
            (rows.0..=rows.1)
                .all(|row| (columns.0..=columns.1).all(|it| corner(it, row)[1] == height))
        };
        if is_level((top, top + count), whole) {
            return Some(vec![around(whole, (top, top + count)).to_vec()]);
        }
        let mut pieces = Vec::new();
        for row in top..top + count {
            let mut column = first;
            while column < first + count {
                let rows = (row, row + 1);
                let mut end = column + 1;
                if is_level(rows, (column, end)) {
                    while end < first + count && is_level(rows, (column, end + 1)) {
                        end += 1;
                    }
                    pieces.push(around((column, end), rows).to_vec());
                } else {
                    let [one, two, three, four] = around((column, end), rows);
                    pieces.extend([vec![one, two, three], vec![one, three, four]]);
                }
                column = end;
            }
        }
        Some(pieces)
    }
}

impl Waters {
    /// The same waters with a lake inside the first of these shores and outside of the others. The last
    /// point of each joins the first one.
    pub(crate) fn with_lake(self, shores: &[Vec<Point>]) -> Self {
        Self { lake: Lake::inside(shores), ..self }
    }

    /// The shore of the lake, then the islands in it. The last point of each joins the first one. Empty
    /// without a lake.
    #[must_use]
    pub fn lake_shores(&self) -> &[Vec<Point>] {
        self.lake.as_ref().map_or(&[], Lake::shores)
    }

    /// How far out from the nearest shore of the lake a place is: less than 0 on land. Without a lake,
    /// every place is far inland.
    #[must_use]
    pub fn out_on_the_lake(&self, x: f32, z: f32) -> f32 {
        self.lake.as_ref().map_or(f32::MIN, |lake| lake.out(x, z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lake of 200 metres on each side, with a tongue of land and an island.
    fn lake() -> Lake {
        let shore = vec![
            (0.0, 0.0),
            (90.0, 0.0),
            (95.0, 90.0),
            (110.0, 90.0),
            (115.0, 0.0),
            (200.0, 0.0),
            (200.0, 200.0),
            (0.0, 200.0),
        ];
        let island = vec![(140.0, 140.0), (170.0, 140.0), (170.0, 170.0), (140.0, 170.0)];
        Lake::inside(&[shore, island]).unwrap()
    }

    #[test]
    fn the_tongue_and_the_island_are_dry_and_the_rest_is_deep() {
        let lake = lake();
        for (x, z) in [(102.0, 20.0), (102.0, 60.0), (155.0, 155.0), (-30.0, 50.0), (900.0, 0.0)] {
            assert!(lake.height(x, z) > LEVEL && lake.out(x, z) < 0.0, "{x}, {z}");
        }
        for (x, z) in [(50.0, 50.0), (102.0, 120.0), (160.0, 60.0), (185.0, 100.0)] {
            assert!(lake.height(x, z) < LEVEL - 1.5 && lake.out(x, z) > 0.0, "{x}, {z}");
        }
    }

    #[test]
    fn the_pieces_of_a_square_are_the_ground_that_the_lake_says() {
        let lake = lake();
        for square in [(90.0, 80.0), (-10.0, 0.0), (130.0, 140.0), (50.0, 100.0)] {
            let square = Area { low: square, high: (square.0 + 20.0, square.1 + 20.0) };
            let pieces = lake.pieces(&square).unwrap();
            let mut size = 0.0;
            for piece in &pieces {
                let count = piece.len() as f32;
                let middle: [f32; 3] = std::array::from_fn(|part| {
                    piece.iter().map(|it| it[part]).sum::<f32>() / count
                });
                assert!((lake.height(middle[0], middle[2]) - middle[1]).abs() < 1e-3, "{piece:?}");
                for ends in piece[1..].windows(2) {
                    let (one, other) = (
                        [ends[0][0] - piece[0][0], ends[0][2] - piece[0][2]],
                        [ends[1][0] - piece[0][0], ends[1][2] - piece[0][2]],
                    );
                    // Counter-clockwise from above.
                    let twice = one[1] * other[0] - one[0] * other[1];
                    assert!(twice > 0.0, "{piece:?}");
                    size += twice / 2.0;
                }
            }
            assert!((size - 400.0).abs() < 0.1, "{size}");
        }
        // Far out and on dry land there is nothing to cut.
        let far = Area { low: (50.0, 100.0), high: (70.0, 120.0) };
        assert_eq!(lake.pieces(&far).unwrap().len(), 1);
        assert_eq!(lake.pieces(&Area { low: (-90.0, 0.0), high: (-70.0, 20.0) }), None);
    }

    #[test]
    fn what_is_near_the_lake_is_never_called_far() {
        let lake = lake();
        for place in 0..3_000_u16 {
            let (x, z) = (f32::from(place % 60) * 4.3 - 30.0, f32::from(place / 60) * 4.7 - 20.0);
            if lake.height(x, z) < 0.0 {
                assert_eq!(lake.distance(x, z), 0.0, "{x}, {z}");
            }
        }
        assert!((lake.distance(-60.0, 100.0) - 49.0).abs() < 1.0);
    }
}
