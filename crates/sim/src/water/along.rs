//! Places along a river, by how far down it they are.

use super::{River, Waters, course::Point};

/// A place near a river.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beside {
    /// The number of the river in [`Waters::rivers`].
    pub river: usize,
    /// How far down the river it is, in metres from its first point.
    pub along: f32,
    /// Whether it is on the right of who looks down the river.
    pub is_on_the_right: bool,
}

impl Waters {
    /// The nearest river, when its bank is less than this many metres away.
    #[must_use]
    pub fn beside(&self, x: f32, z: f32, metres: f32) -> Option<Beside> {
        if !self.is_beside_a_river(x, z, metres) {
            return None;
        }
        let away = |river: &River| river.course.distance(x, z);
        let rivers = self.rivers.iter().enumerate();
        let nearest = rivers.min_by(|one, other| away(one.1).total_cmp(&away(other.1)));
        let (river, _) = nearest?;
        let stream = self.reach_at(x, z)?.at(x, z);
        Some(Beside { river, along: stream.along, is_on_the_right: stream.aside > 0.0 })
    }
}

impl River {
    /// How long it is, in metres.
    #[must_use]
    pub fn length(&self) -> f32 {
        self.points().len().checked_sub(1).map_or(0.0, |last| self.course.along(last))
    }

    /// The place so many metres down the river, and this share of the way from its middle to the edge of
    /// the water: 1 on the right, -1 on the left. More than 1 is on the bank.
    #[must_use]
    pub fn place(&self, along: f32, share: f32) -> Option<Point> {
        let last = self.points().len().checked_sub(2)?;
        let at = (0..=last).rev().find(|at| self.course.along(*at) <= along).unwrap_or(0);
        let (from, to) = (self.points()[at], self.points()[at + 1]);
        let (start, end) = (self.course.along(at), self.course.along(at + 1));
        let part = ((along - start) / (end - start).max(f32::MIN_POSITIVE)).clamp(0.0, 1.0);
        let (left, right) = self.edges_at(at, part);
        let out = share * if share < 0.0 { left } else { right };
        let (one, next) = (self.course.right(at), self.course.right(at + 1));
        let between = |one: f32, other: f32| one + (other - one) * part;
        Some((
            between(from.0, to.0) + out * between(one.0, next.0),
            between(from.1, to.1) + out * between(one.1, next.1),
        ))
    }
}

#[cfg(test)]
mod tests {
    use crate::map::Map;

    #[test]
    fn a_place_down_a_river_is_found_again() {
        let waters = Map::first(21).waters;
        for (number, river) in waters.rivers.iter().enumerate() {
            // Its end lies in the sea or in another river.
            for step in 1..9u8 {
                let along = river.length() * f32::from(step) / 10.0;
                for share in [-0.6, 0.6] {
                    let Some((x, z)) = river.place(along, share) else { unreachable!() };
                    assert!(waters.depth(x, z) > 0.0, "{x}, {z} is dry");
                    let Some(beside) = waters.beside(x, z, 1.0) else { unreachable!() };
                    assert_eq!(beside.river, number);
                    assert_eq!(beside.is_on_the_right, share > 0.0);
                    assert!((beside.along - along).abs() < 1.5, "{} for {along}", beside.along);
                }
            }
        }
    }

    #[test]
    fn a_place_far_from_every_river_is_beside_none() {
        let waters = Map::first(21).waters;
        assert_eq!(waters.beside(200.0, 0.0, 30.0), None);
    }
}
