//! Short lanes between two quarters, dark and in a bad state. A careful driver mostly goes around
//! them on better roads, so a rider who knows them often has the shorter way.

use super::{super::outskirts::nearest_stop, Area, Point, Street, lane};
use crate::map::Life;

/// The ground of these lanes. No two areas of the map overlap.
pub(in crate::layout) const OPEN: [Area; 4] = [
    Area { low: (-550.0, 100.0), high: (-510.0, 200.0) },
    Area { low: (-550.0, -420.0), high: (-510.0, -340.0) },
    Area { low: (190.0, 300.0), high: (290.0, 380.0) },
    Area { low: (-190.0, -860.0), high: (-90.0, -780.0) },
];

/// From the edge of a quarter to its first lane, about, in metres.
const INSIDE: f32 = 40.0;

/// The lanes. Those that end in a quarter whose lanes wind look for the nearest one of `others`.
pub(in crate::layout) fn lanes(others: &[Vec<Street>]) -> Vec<Vec<Street>> {
    let into = |from: Point, edge: Point| {
        let mut points = vec![from, edge];
        points.extend(nearest_stop(others, (edge.0 + INSIDE, edge.1)));
        lane(&points, 0.1, Life::Quiet)
    };
    vec![
        // From the track in the bush into the old quarter, on the way from the lowland.
        into((-590.0, 170.0), (-510.0, 150.0)),
        // From the same track up to the hill.
        into((-612.0, -380.0), (-510.0, -380.0)),
        // Behind the market, from the road to the stadium.
        lane(&[(320.0, 310.0), (230.0, 336.0), (140.0, 350.0)], 0.1, Life::Quiet),
        // Into the back of the bus station, from the houses behind the boulevard.
        lane(&[(-150.0, -740.0), (-138.0, -820.0), (-120.0, -910.0)], 0.1, Life::Quiet),
    ]
}
