//! The ground beside one straight part of a course: flat pieces between its heights.
//!
//! A river is not as wide everywhere, so a strip between two heights is wider at one end than at the
//! other. Two triangles make it, because four corners do not always lie in one plane.

use super::course::Course;

/// A straight line on the ground, `a * x + b * z + c`, which is 0 on it. Also a flat piece of ground:
/// then it is the height at each place.
pub(super) type Line = [f64; 3];

/// Distances that differ by less than this count as the same, in metres.
const SAME: f32 = 1e-4;

/// What the line says about a place.
pub(super) fn at(line: Line, x: f64, z: f64) -> f64 {
    line[0] * x + line[1] * z + line[2]
}

/// The line through two places: more than 0 on the right of who goes from the first to the second.
fn through(one: (f64, f64), other: (f64, f64)) -> Line {
    let (x, z) = (other.0 - one.0, other.1 - one.1);
    [-z, x, z * one.0 - x * one.1]
}

/// The height `low` on the line, and `high` at a place beside it.
fn climbs(line: Line, beside: (f64, f64), low: f64, high: f64) -> Line {
    let by = (high - low) / at(line, beside.0, beside.1);
    [line[0] * by, line[1] * by, line[2] * by + low]
}

/// The flat ground through three places, each with its height.
fn flat([one, two, three]: [((f64, f64), f64); 3]) -> Line {
    let from = |((x, z), height): ((f64, f64), f64)| {
        (x - one.0.0, z - one.0.1, height - one.1)
    };
    let ((x, z, high), (other_x, other_z, other)) = (from(two), from(three));
    let size = x * other_z - z * other_x;
    let (a, b) = ((high * other_z - other * z) / size, (other * x - high * other_x) / size);
    [a, b, one.1 - a * one.0.0 - b * one.0.1]
}

/// The strips along one straight part, from the left of its line to the right.
pub(super) struct Strips<'a> {
    pub(super) course: &'a Course,
    /// The number of the straight part.
    pub(super) at: usize,
}

/// One strip: one flat piece, or two with the line between them.
pub(super) enum Strip {
    Even(Line),
    /// The line, then the ground on its right and on its left.
    Split(Line, [Line; 2]),
}

impl Strips<'_> {
    /// How many heights the course has.
    pub(super) fn count(&self) -> usize {
        self.course.heights.len()
    }

    /// Where the ground has this height of the profile.
    pub(super) fn line(&self, column: usize) -> Line {
        through(self.course.beside(self.at, column), self.course.beside(self.at + 1, column))
    }

    /// The ground on the left of a height, up to the one before it. Outside of all, it is level.
    pub(super) fn before(&self, column: usize) -> Strip {
        let level = |height: f32| Strip::Even([0.0, 0.0, f64::from(height)]);
        let heights = &self.course.heights;
        let Some(&height) = heights.get(column) else {
            return level(heights.last().copied().unwrap_or(0.0));
        };
        let Some(left) = column.checked_sub(1) else { return level(height) };
        if [self.at, self.at + 1].iter().any(|at| self.course.deep[*at] < 1.0) {
            return self.near_a_spring(left);
        }
        if heights[left].to_bits() == height.to_bits() {
            return level(height);
        }
        let (low, high) = (f64::from(heights[left]), f64::from(height));
        let (at, next) = (self.at, self.at + 1);
        let one = climbs(self.line(left), self.course.beside(next, column), low, high);
        let wide = |at: usize| self.course.aways[at][column] - self.course.aways[at][left];
        let moves = |column: usize| self.course.aways[next][column] - self.course.aways[at][column];
        if (wide(next) - wide(at)).abs() < SAME && moves(column).abs() < SAME {
            return Strip::Even(one);
        }
        let other = climbs(self.line(column), self.course.beside(at, left), high, low);
        let between = through(self.course.beside(at, left), self.course.beside(next, column));
        Strip::Split(between, [other, one])
    }

    /// The ground between a height and the next one, where the course is not as deep yet as it gets.
    fn near_a_spring(&self, left: usize) -> Strip {
        let corner = |at: usize, column: usize| {
            let height = f64::from(self.course.heights[column]) * f64::from(self.course.deep[at]);
            (self.course.beside(at, column), height)
        };
        let (at, next, right) = (self.at, self.at + 1, left + 1);
        let (first, last) = (corner(at, left), corner(next, right));
        let grounds = [corner(at, right), corner(next, left)].map(|it| flat([first, last, it]));
        Strip::Split(through(first.0, last.0), grounds)
    }

    /// The height of the ground at a place beside this straight part.
    pub(super) fn height(&self, x: f64, z: f64) -> f64 {
        let column = (0..self.count()).find(|it| at(self.line(*it), x, z) < 0.0);
        match self.before(column.unwrap_or(self.count())) {
            Strip::Even(ground) => at(ground, x, z),
            Strip::Split(line, [right, left]) => {
                at(if at(line, x, z) >= 0.0 { right } else { left }, x, z)
            }
        }
    }
}
