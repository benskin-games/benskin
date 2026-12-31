//! A stone bridge is narrower than its road, so the cars go nearer to the middle there.

use super::{Lane, Point, away};
use crate::{
    cars::{BESIDE, DRIVES, LINE},
    water::Bridge,
};

/// A driver starts to go aside this far before the bridge, in metres.
const BEFORE: f32 = 12.0;
/// More room than a driver wants beside the rail, in metres. The car still turns at the start of the bridge.
const SPARE: f32 = 0.25;
/// The lane of a bridge is this much further from it than from the middle of the road at most, in metres.
const ON_IT: f32 = 0.5;

/// How far aside the widest car drives on this bridge, if that is less than elsewhere.
fn aside(bridge: &Bridge) -> Option<f32> {
    let widest = DRIVES.iter().map(|it| it.size().1 / 2.0).fold(0.0, f32::max);
    let aside = bridge.half_width - widest - BESIDE - SPARE;
    (aside < LINE).then_some(aside)
}

/// Whether the bridge is as wide as two of the widest cars. Those of planks are not.
pub(super) fn has_two_lanes(bridge: &Bridge) -> bool {
    let widest = DRIVES.iter().map(|it| it.size().1).fold(0.0, f32::max);
    bridge.half_width > widest
}

impl Lane {
    /// The same lane with room beside the rails of each narrow bridge.
    pub(super) fn over(mut self, bridges: &[Bridge]) -> Self {
        for bridge in bridges {
            let Some(aside) = aside(bridge) else { continue };
            let (middle, far) = self.locate(bridge.at);
            if far > LINE + ON_IT {
                continue;
            }
            let (from, to) = (middle - bridge.half_length, middle + bridge.half_length);
            let goes_over = |at: Point| (bridge.locate(at.0, at.1).1.abs() - LINE).abs() < ON_IT;
            if goes_over(self.at(from)) && goes_over(self.at(to)) {
                self.narrow(bridge, aside, (from, to));
            }
        }
        self
    }

    /// Goes over the bridge this far from its middle, between two places along the lane.
    fn narrow(&mut self, bridge: &Bridge, aside: f32, (from, to): (f32, f32)) {
        let [Some(first), Some(last)] = [self.points.first(), self.points.last()] else { return };
        let (first, last) = (first.1, last.1);
        let on_it = |along: f32| {
            let (ahead, across) = bridge.locate(self.at(along).0, self.at(along).1);
            (bridge.point(ahead, across.signum() * aside), along)
        };
        let outside = |along: f32| (self.at(along), along);
        let mut points: Vec<(Point, f32)> =
            self.points.iter().copied().filter(|it| it.1 < from || it.1 > to).collect();
        points.extend([from, to].map(on_it));
        let ends = [from - BEFORE, to + BEFORE];
        points.extend(ends.into_iter().filter(|it| (first..last).contains(it)).map(outside));
        points.sort_by(|one, other| one.1.total_cmp(&other.1));
        // Two points at one place have no way between them.
        points.dedup_by(|next, before| next.1 - before.1 < 0.1 || away(next.0, before.0) < 0.1);
        self.points = points.into();
    }
}
