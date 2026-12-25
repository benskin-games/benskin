//! The quarter of the mosque, in the east: tailors, grilled meat in the evening, and lanes that bend
//! between old houses.

use super::{Area, Point, Quarter, Rng, Zone, lane, winding};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (790.0, 0.0), high: (1190.0, 380.0) };
/// The part where nobody planned the lanes.
const LANES: Area = Area { low: (790.0, 60.0), high: (1110.0, 380.0) };
/// Where these lanes start: on the road in the east, on both ends of the street of the mosque.
const INTO_THE_LANES: [(Point, Life); 3] = [
    ((790.0, 200.0), Life::OldHomes),
    ((940.0, 60.0), Life::Trade),
    ((1110.0, 240.0), Life::OldHomes),
];

pub(super) fn quarter(rng: &mut Rng) -> Quarter {
    let mut lanes = vec![
        // The street of the mosque.
        lane(&[(760.0, 40.0), (940.0, 40.0), (1130.0, 40.0)], 0.4, Life::Trade),
        lane(&[(760.0, 200.0), (790.0, 200.0)], 0.2, Life::OldHomes),
        lane(&[(940.0, 40.0), (940.0, 60.0)], 0.2, Life::OldHomes),
        lane(&[(1110.0, 240.0), (1130.0, 240.0)], 0.2, Life::OldHomes),
    ];
    lanes.extend(winding(&LANES, &INTO_THE_LANES, rng, |rng| match rng.u8(0..10) {
        0 | 1 => Life::Trade,
        2 => Life::Quiet,
        _ => Life::OldHomes,
    }));
    let places = vec![Place { kind: PlaceKind::MosqueQuarter, at: (940.0, 40.0) }];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Winding, soil: Soil::Laterite },
        lanes,
    }
}
