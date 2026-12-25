//! The factories, in the north: the power station, a bottling works, stores, and trucks that wait at
//! the gates.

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
        lane(&[(400.0, -650.0), (400.0, -1010.0)], 0.6, Life::Works),
        lane(&[(240.0, -650.0), (240.0, -830.0), (400.0, -830.0)], 0.3, Life::Works),
        lane(&[(400.0, -830.0), (520.0, -830.0)], 0.4, Life::Works),
        // Where the workers live.
        lane(&[(520.0, -830.0), (520.0, -650.0)], 0.4, Life::Homes),
        // Behind the stores: dark, short, and in a bad state.
        lane(&[(240.0, -740.0), (320.0, -772.0), (400.0, -748.0)], 0.1, Life::Quiet),
        lane(&[(520.0, -830.0), (520.0, -1010.0)], 0.2, Life::Works),
    ];
    let places = vec![Place { kind: PlaceKind::Factories, at: (400.0, -830.0) }];
    Quarter { places, zone: Zone { area: AREA, layout: Layout::Grid, soil: Soil::RedClay }, lanes }
}
