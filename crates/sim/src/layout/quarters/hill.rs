//! The hill, north of the old quarter: many small houses close to each other, and lanes that bend.

use super::{Area, Point, Quarter, Rng, Zone, lane, winding};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (-510.0, -620.0), high: (-110.0, -200.0) };
/// The part where nobody planned the lanes.
const LANES: Area = Area { low: (-510.0, -620.0), high: (-190.0, -200.0) };
/// Where these lanes start: on the road over the hill, and on the boulevard.
const INTO_THE_LANES: [(Point, Life); 3] = [
    ((-190.0, -330.0), Life::OldHomes),
    ((-190.0, -540.0), Life::OldHomes),
    ((-350.0, -620.0), Life::OldHomes),
];

pub(super) fn quarter(rng: &mut Rng) -> Quarter {
    let mut lanes = vec![
        // Straight over the hill: shorter than the main street and the boulevard, but dark.
        lane(
            &[
                (-120.0, -150.0),
                (-150.0, -230.0),
                (-190.0, -330.0),
                (-174.0, -440.0),
                (-190.0, -540.0),
                (-150.0, -650.0),
            ],
            0.15,
            Life::OldHomes,
        ),
        lane(&[(-350.0, -620.0), (-350.0, -650.0)], 0.3, Life::OldHomes),
    ];
    lanes.extend(winding(&LANES, &INTO_THE_LANES, rng, |rng| match rng.u8(0..10) {
        0 | 1 => Life::Quiet,
        _ => Life::OldHomes,
    }));
    let places = vec![
        Place { kind: PlaceKind::Hill, at: (-190.0, -330.0) },
        Place { kind: PlaceKind::SmallMarket, at: (-190.0, -540.0) },
    ];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Winding, soil: Soil::RedClay },
        lanes,
    }
}
