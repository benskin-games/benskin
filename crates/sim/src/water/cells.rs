//! Cuts the ground beside and under the water into flat pieces.
//!
//! Each course of water splits a square into straight strips along it: bank, slope, bed. Where two
//! courses meet, the lower ground wins. All pieces are flat and convex, and together they cover the
//! square once, so what the player sees and what the bike rides on are the same.

use super::{
    LEVEL, Waters,
    course::{Course, Point},
    strips::{self, Line, Strip, Strips},
};
use crate::map::Area;

/// A smaller piece is a mistake of rounding, in square metres.
const SMALLEST: f64 = 1e-4;

/// A corner: `x`, height and `z`. Numbers of 64 bits, so that two neighbours cut at one place.
type Corner = [f64; 3];

/// A flat piece of the ground: the corners around it, each as `x`, height and `z`.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// Seen from above, with `x` to the right and `z` down, they follow each other counter-clockwise.
    pub corners: Vec<[f32; 3]>,
}

impl Cell {
    fn new(corners: &[Corner]) -> Self {
        Self { corners: corners.iter().map(|it| it.map(|part| part as f32)).collect() }
    }

    /// Whether water covers it.
    #[must_use]
    pub fn is_under_water(&self) -> bool {
        // The line of the water is a border between two pieces.
        let middle = self.corners.iter().map(|it| it[1]).sum::<f32>() / self.corners.len() as f32;
        middle < LEVEL - 1e-3
    }
}

impl Waters {
    /// The ground of a square, cut along the water.
    #[must_use]
    pub fn cells(&self, square: &Area) -> Vec<Cell> {
        let (low, high) = (square.low, square.high);
        let around = [(low.0, low.1), (low.0, high.1), (high.0, high.1), (high.0, low.1)];
        self.cells_in(square, vec![around.to_vec()])
    }

    /// The same for a square on a hill, where the ground is flat only in each of its `parts`: they go
    /// around counter-clockwise from above, and cover it once.
    pub(crate) fn cells_in(&self, square: &Area, parts: Vec<Vec<Point>>) -> Vec<Cell> {
        let (low, high) = (square.low, square.high);
        let corners = [(low.0, low.1), (low.0, high.1), (high.0, high.1), (high.0, low.1)];
        let level = |part: Vec<Point>| part.into_iter().map(|(x, z)| [x, 0.0, z]).collect();
        // The town on a lake is level, so a square with the lake in it has one part.
        let pieces = self.lake.as_ref().and_then(|lake| lake.pieces(square));
        let pieces = pieces.unwrap_or_else(|| parts.into_iter().map(level).collect());
        let wide = |piece: Vec<[f32; 3]>| piece.iter().map(|at| at.map(f64::from)).collect();
        let mut pieces: Vec<Vec<Corner>> = pieces.into_iter().map(wide).collect();
        for course in self.courses() {
            let bed = course.level_bed(square, corners);
            let near = if bed.is_some() { Vec::new() } else { course.within(square) };
            if near.is_empty() {
                let (x, z) = square.middle();
                let bed = f64::from(bed.unwrap_or_else(|| course.height(x, z)));
                pieces = pieces.iter().flat_map(|piece| sunk(piece, |_| bed)).collect();
            }
            for course in near {
                pieces = pieces.iter().flat_map(|piece| lowered(piece, &course)).collect();
            }
        }
        // A river can lie under the level of the sea and the other way round, so ask again where the
        // water starts.
        let surface = |it: &Corner| it[1] - f64::from(LEVEL);
        let cut = pieces.iter().flat_map(|piece| {
            let (above, below) = split(piece, surface);
            [above, below]
        });
        cut.filter(|piece| size(piece) > SMALLEST).map(|piece| Cell::new(&piece)).collect()
    }
}

/// Twice the size of a piece is the sum of its triangles.
fn size(piece: &[Corner]) -> f64 {
    let Some((first, rest)) = piece.split_first() else { return 0.0 };
    let triangles = rest.windows(2).map(|it| {
        (it[0][2] - first[2]) * (it[1][0] - first[0])
            - (it[0][0] - first[0]) * (it[1][2] - first[2])
    });
    triangles.sum::<f64>() / 2.0
}

/// The parts of a piece where `side` is more than 0, and less than 0.
fn split(piece: &[Corner], side: impl Fn(&Corner) -> f64) -> (Vec<Corner>, Vec<Corner>) {
    const ON_IT: f64 = 1e-7;
    let (mut more, mut less) = (Vec::new(), Vec::new());
    for (at, corner) in piece.iter().enumerate() {
        let next = &piece[(at + 1) % piece.len()];
        let (here, there) = (side(corner), side(next));
        if here >= -ON_IT {
            more.push(*corner);
        }
        if here <= ON_IT {
            less.push(*corner);
        }
        if (here > ON_IT && there < -ON_IT) || (here < -ON_IT && there > ON_IT) {
            let share = here / (here - there);
            let middle = std::array::from_fn(|it| corner[it] + (next[it] - corner[it]) * share);
            more.push(middle);
            less.push(middle);
        }
    }
    // A line that only touches the piece leaves nothing on one side.
    more.retain(|_| piece.iter().any(|it| side(it) > ON_IT));
    less.retain(|_| piece.iter().any(|it| side(it) < -ON_IT));
    if more.is_empty() && less.is_empty() {
        return (piece.to_vec(), less);
    }
    (more, less)
}

/// The piece, at this height where that is lower. Where another course is lower, its ground stays.
fn sunk(piece: &[Corner], height: impl Fn(&Corner) -> f64) -> [Vec<Corner>; 2] {
    let (above, stays) = split(piece, |it| it[1] - height(it));
    [above.into_iter().map(|it| [it[0], height(&it), it[2]]).collect(), stays]
}

fn on(line: Line) -> impl Fn(&Corner) -> f64 {
    move |it| strips::at(line, it[0], it[2])
}

/// The piece, lowered to a course where that is lower.
fn lowered(piece: &[Corner], course: &Course) -> Vec<Vec<Corner>> {
    let points: Vec<_> = course.points.iter().map(|&(x, z)| (f64::from(x), f64::from(z))).collect();
    let ways: Vec<_> = points
        .windows(2)
        .map(|ends| {
            let (x, z) = (ends[1].0 - ends[0].0, ends[1].1 - ends[0].1);
            let long = x.hypot(z);
            (x / long, z / long)
        })
        .collect();
    // A line across the course at each of its points, in the middle between its two directions.
    let across = |at: usize| -> Line {
        let before = ways[at.saturating_sub(1)];
        let after = ways[at.min(ways.len() - 1)];
        let (x, z) = (before.0 + after.0, before.1 + after.1);
        [x, z, -(x * points[at].0 + z * points[at].1)]
    };
    let mut done = Vec::new();
    let mut left = piece.to_vec();
    for at in 0..points.len() {
        let (after, before) = split(&left, on(across(at)));
        if at == 0 {
            done.push(before);
        } else {
            done.extend(cut(&before, &Strips { course, at: at - 1 }));
        }
        left = after;
    }
    done.push(left);
    done.retain(|piece| piece.len() > 2);
    done
}

/// A piece beside one straight part of a course, cut into the strips of its profile.
fn cut(piece: &[Corner], strips: &Strips) -> Vec<Vec<Corner>> {
    let mut done = Vec::new();
    let mut left = piece.to_vec();
    for column in 0..=strips.count() {
        let inside = if column < strips.count() {
            let (rest, inside) = split(&left, on(strips.line(column)));
            left = rest;
            inside
        } else {
            std::mem::take(&mut left)
        };
        if inside.len() < 3 {
            continue;
        }
        match strips.before(column) {
            Strip::Even(ground) => done.extend(sunk(&inside, on(ground))),
            Strip::Split(line, [right, left]) => {
                let (one, other) = split(&inside, on(line));
                for (part, ground) in [(one, right), (other, left)] {
                    if part.len() > 2 {
                        done.extend(sunk(&part, on(ground)));
                    }
                }
            }
        }
    }
    done
}
