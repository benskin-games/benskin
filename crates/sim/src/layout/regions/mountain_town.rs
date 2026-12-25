//! The mountain town: cooler and greener, below a mountain, with a railway station. What is here now
//! is the least that a rider needs to go through it.

use super::{Area, Field, Gate, Plan, Region, Standing, Zone, ground_beside, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind, Street},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (-310.0, -300.0), high: (310.0, 300.0) };

/// What people built at a spot of its own.
pub(super) const STANDING: [Standing; 0] = [];

/// Plants in rows.
pub(super) const FIELDS: [Field; 0] = [];

pub(super) fn plan() -> Plan {
    let main = Street::new((0.0, 280.0), (0.0, -280.0), 0.5, Life::Homes).main();
    // The road goes through it from west to east.
    let (west, east) = ((-440.0, 10.0), (440.0, 10.0));
    let lanes = vec![
        vec![main],
        lane(&[west, east], 0.8, Life::Avenue),
        lane(&[(-200.0, 210.0), (200.0, 210.0)], 0.3, Life::OldHomes),
        lane(&[(-200.0, -210.0), (200.0, -210.0)], 0.3, Life::OldHomes),
        lane(&[(-200.0, 210.0), (-212.0, 110.0), (-200.0, 10.0)], 0.2, Life::OldHomes),
        lane(&[(-200.0, 10.0), (-190.0, -100.0), (-200.0, -210.0)], 0.2, Life::Quiet),
        lane(&[(200.0, 210.0), (190.0, 110.0), (200.0, 10.0)], 0.4, Life::Trade),
        lane(&[(200.0, 10.0), (212.0, -100.0), (200.0, -210.0)], 0.2, Life::OldHomes),
    ];
    Plan {
        zones: vec![Zone { area: AREA, layout: Layout::Mixed, soil: Soil::RedClay }],
        open: ground_beside(&lanes, 30.0, &[AREA]),
        places: vec![Place { kind: PlaceKind::SmallMarket, at: (200.0, 210.0) }],
        lit: vec![(0.0, 10.0)],
        bumps: Vec::new(),
        gates: vec![
            Gate::new(west, east, Region::FirstRoad),
            Gate::new(east, west, Region::SecondRoad),
        ],
        lanes,
        kiosk: Some((16.0, 60.0)),
        workshop: Some((-16.0, -60.0)),
        hills: Vec::new(),
    }
}
