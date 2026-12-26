//! The hospital and the schools, in the east: people in a hurry at any hour, and pupils at noon.

use super::{Area, Quarter, Zone, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (790.0, -340.0), high: (1190.0, 0.0) };

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        // The street of the hospital, with its pharmacies and its traders of food.
        lane(&[(760.0, -280.0), (940.0, -280.0), (1130.0, -280.0)], 0.5, Life::Trade),
        lane(&[(1130.0, -280.0), (1130.0, -150.0)], 0.4, Life::Homes),
        // Past the schools: short, and full of holes.
        lane(&[(940.0, -280.0), (930.0, -210.0), (940.0, -150.0)], 0.1, Life::NewHomes),
        lane(&[(940.0, -150.0), (930.0, -90.0), (940.0, -30.0), (940.0, 40.0)], 0.2, Life::Homes),
    ];
    let places = vec![Place { kind: PlaceKind::Hospital, at: (940.0, -280.0) }];
    Quarter { places, zone: Zone { area: AREA, layout: Layout::Grid, soil: Soil::Laterite }, lanes }
}
