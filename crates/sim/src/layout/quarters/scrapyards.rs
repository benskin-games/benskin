//! The scrapyards, between the two roads to the toll: wrecks, mechanics and cheap parts.
//! `crate::scrapyards` builds the yards beside the crossing in the middle.

use super::{Area, Quarter, Zone, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (790.0, -980.0), high: (1130.0, -860.0) };

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        // Between the wrecks, from the old road to the new one.
        lane(&[(880.0, -810.0), (890.0, -900.0), (880.0, -1010.0)], 0.1, Life::OldHomes),
        lane(&[(760.0, -920.0), (890.0, -900.0)], 0.1, Life::OldHomes),
        lane(&[(890.0, -900.0), (1020.0, -920.0)], 0.1, Life::Trade),
        lane(&[(1000.0, -832.0), (1020.0, -920.0), (1010.0, -1010.0)], 0.15, Life::Quiet),
    ];
    let places = vec![Place { kind: PlaceKind::Scrapyards, at: (890.0, -900.0) }];
    Quarter { places, zone: Zone { area: AREA, layout: Layout::Mixed, soil: Soil::RedClay }, lanes }
}
