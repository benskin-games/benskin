//! Moves and turns a group of buildings as a whole, so that a quarter that someone built at one place
//! can stand along another road.

use super::{Point, Standing};

/// Where a group goes: the point `from` of its own plan comes to `to`, and all turns around it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Moved {
    pub(super) from: Point,
    pub(super) to: Point,
    /// Along the street that it looks at, in the old plan and in the new one.
    pub(super) along: (Point, Point),
}

impl Moved {
    /// The same direction after the turn.
    pub(super) fn turn(&self, (x, z): (f32, f32)) -> (f32, f32) {
        let ((ax, az), (bx, bz)) = self.along;
        let length = ax.hypot(az) * bx.hypot(bz);
        let (cos, sin) = ((ax * bx + az * bz) / length, (ax * bz - az * bx) / length);
        (x * cos - z * sin, x * sin + z * cos)
    }

    pub(super) fn point(&self, (x, z): Point) -> Point {
        let (x, z) = self.turn((x - self.from.0, z - self.from.1));
        (self.to.0 + x, self.to.1 + z)
    }

    pub(super) fn standing(&self, it: Standing) -> Standing {
        Standing { at: self.point(it.at), towards: self.turn(it.towards), ..it }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_street_that_goes_north_turns_what_stood_beside_one_to_the_east() {
        let moved =
            Moved { from: (10.0, 0.0), to: (100.0, 50.0), along: ((1.0, 0.0), (0.0, -2.0)) };
        // It stood south of its street, and now it stands east of it.
        let (x, z) = moved.point((15.0, 8.0));
        assert!((x - 108.0).abs() < 1e-4 && (z - 45.0).abs() < 1e-4, "{x}, {z}");
        let (x, z) = moved.turn((0.0, -1.0));
        assert!((x + 1.0).abs() < 1e-6 && z.abs() < 1e-6, "{x}, {z}");
    }
}
