//! The quarter of the mosque, in the east: tailors, grilled meat in the evening, and lanes that bend
//! between old houses.

use super::{Area, Point, Quarter, Rng, Standing, Zone, lane, winding};
use crate::{
    map::{BuildingKind, Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (790.0, 0.0), high: (1190.0, 380.0) };
/// The part where nobody planned the lanes.
const LANES: Area = Area { low: (790.0, 60.0), high: (1110.0, 380.0) };
/// Where these lanes start: on the road in the east, on both ends of the street of the mosque.
const INTO_THE_LANES: [(Point, Life); 3] = [
    ((790.0, 200.0), Life::Crafts),
    ((940.0, 60.0), Life::Crafts),
    ((1110.0, 240.0), Life::Crafts),
];

/// What stands at one spot.
pub(super) const STANDING: [Standing; 4] = [
    // Beyond the road in the east, the large mosque closes the view along its street: a rider sees
    // the dome from the other end.
    Standing { kind: BuildingKind::Mosque, at: (1150.4, 40.0), towards: (-1.0, 0.0) },
    // The gate beside it leads into the court, where people wash.
    Standing { kind: BuildingKind::MosqueGate, at: (1140.7, 74.0), towards: (-1.0, 0.0) },
    Standing { kind: BuildingKind::MosqueWash, at: (1150.4, 64.2), towards: (-1.0, 0.0) },
    // The first mosque of the quarter, where the lanes start.
    Standing { kind: BuildingKind::OldMosque, at: (955.0, 25.0), towards: (0.0, 1.0) },
];

pub(super) fn quarter(rng: &mut Rng) -> Quarter {
    let mut lanes = vec![
        // The street of the mosque.
        lane(&[(760.0, 40.0), (940.0, 40.0), (1130.0, 40.0)], 0.45, Life::Crafts),
        lane(&[(760.0, 200.0), (790.0, 200.0)], 0.2, Life::Crafts),
        lane(&[(940.0, 40.0), (940.0, 60.0)], 0.2, Life::Crafts),
        lane(&[(1110.0, 240.0), (1130.0, 240.0)], 0.2, Life::Crafts),
    ];
    lanes.extend(winding(&LANES, &INTO_THE_LANES, rng, |rng| match rng.u8(0..10) {
        0 | 1 => Life::OldHomes,
        _ => Life::Crafts,
    }));
    let places = vec![Place { kind: PlaceKind::MosqueQuarter, at: (940.0, 40.0) }];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Winding, soil: Soil::Laterite },
        lanes,
    }
}
