//! The factories, in the north: warehouses, a brewery, and trucks that wait at the gates.

use super::{Area, Quarter, Zone, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (190.0, -980.0), high: (610.0, -680.0) };

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        // The road of the trucks.
        lane(&[(400.0, -650.0), (400.0, -1010.0)], 0.6, Life::Station),
        lane(&[(240.0, -650.0), (240.0, -830.0), (400.0, -830.0)], 0.3, Life::Quiet),
        lane(&[(400.0, -830.0), (520.0, -830.0), (520.0, -650.0)], 0.4, Life::Homes),
        lane(&[(520.0, -830.0), (520.0, -1010.0)], 0.2, Life::Quiet),
    ];
    let places = vec![Place { kind: PlaceKind::Factories, at: (400.0, -830.0) }];
    Quarter { places, zone: Zone { area: AREA, layout: Layout::Grid, soil: Soil::RedClay }, lanes }
}
