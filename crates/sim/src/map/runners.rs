//! Where someone who runs away can go.

use super::{Map, Street, street::SETBACK};
use crate::runaway::Bounds;

/// A runner stays this close to the middle of the main street, in metres.
const RUNS_BESIDE: f32 = 12.0;
/// How close to the end of a street a runner goes, in metres.
const RUNS_UP_TO: f32 = 10.0;

impl Map {
    /// Where someone who runs away at `x`, `z` can go: along the nearest street, between the
    /// houses.
    #[must_use]
    pub fn open_street(&self, x: f32, z: f32) -> Bounds {
        let far = |street: &Street| {
            let place = street.locate(x, z);
            let far = place.across.abs().max(place.beyond);
            // Where a lane leaves the main street, a runner stays on the main street.
            if street.main && far < RUNS_BESIDE { 0.0 } else { far }
        };
        let nearest = self.streets.iter().min_by(|one, other| far(one).total_cmp(&far(other)));
        let Some(nearest) = nearest else {
            let half = (f32::MAX, f32::MAX);
            return Bounds { middle: (x, z), half, ahead: (1.0, 0.0) };
        };
        // The main streets follow each other.
        let mut same: Vec<&Street> = vec![nearest];
        if nearest.main {
            same.extend(self.streets.iter().filter(|street| street.main));
        }
        // They turn back before the end of a street, but not where a lane bends.
        let end = |end: (f32, f32), side: f32| {
            let goes_on = |it: &&Street| it.lane == nearest.lane && it.arms(end) == 1;
            let bends = self.streets.iter().filter(goes_on).count() > 1;
            nearest.locate(end.0, end.1).along + if bends { 0.0 } else { side * RUNS_UP_TO }
        };
        let ends = || same.iter().flat_map(|street| [street.from, street.to]);
        let first = ends().map(|it| end(it, 1.0)).fold(f32::MAX, f32::min);
        let last = ends().map(|it| end(it, -1.0)).fold(f32::MIN, f32::max);
        let half_width = if nearest.main { RUNS_BESIDE } else { SETBACK };
        Bounds {
            middle: nearest.point(f32::midpoint(first, last), 0.0),
            half: ((last - first) / 2.0, half_width),
            ahead: nearest.ahead,
        }
    }
}
