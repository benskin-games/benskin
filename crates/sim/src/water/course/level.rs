//! Where the bed is level, so that a square of it is one flat piece.

use super::{Course, Point};
use crate::map::Area;

impl Course {
    /// The bed of the sea or of a lake where all of this square with these corners is far out. It is
    /// level there, so one piece is enough. At sea, the strips along the shore would not even cover it:
    /// they cross each other far outside a bend.
    pub(in crate::water) fn level_bed(&self, square: &Area, places: [Point; 4]) -> Option<f32> {
        let bed = *self.heights.last()?;
        if self.has_an_end() {
            // The level bed is between the two heights in the middle.
            let right = self.heights.len() / 2;
            let near = self.within(square);
            let sides = near.iter().flat_map(|it| &it.aways).map(|it| (it[right - 1], it[right]));
            let (from, to) = sides.reduce(|one, it| (one.0.max(it.0), one.1.min(it.1)))?;
            let is_level = places.iter().all(|&(x, z)| (from..to).contains(&self.aside(x, z)));
            return is_level.then_some(self.heights[right]);
        }
        let is_far_out = |&(x, z): &Point| self.aside(x, z) > self.reach();
        places.iter().all(is_far_out).then_some(bed)
    }
}
