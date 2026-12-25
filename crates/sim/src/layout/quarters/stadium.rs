//! The quarter of the stadium, in the south-east: people everywhere on the day of a match.
//!
//! A good road goes around it. A track of earth cuts the corner behind the stadium, and whoever rides
//! through the gate and over the pitch comes out on it: `arena.rs` builds the wall with its openings.

use super::{Area, Quarter, Zone, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (350.0, 200.0), high: (730.0, 560.0) };

/// In front of the gate of the stadium.
const STADIUM: (f32, f32) = (400.0, 374.0);
/// In front of the shed of the market.
const MARKET: (f32, f32) = (400.0, 445.0);

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        lane(&[(320.0, 310.0), (400.0, 310.0), (640.0, 310.0)], 0.8, Life::Homes),
        // Traders and bars, between the gate and the market.
        lane(&[(400.0, 310.0), (400.0, 500.0)], 0.6, Life::Trade),
        lane(&[(400.0, 500.0), (640.0, 500.0), (640.0, 310.0)], 0.7, Life::Homes),
        // Behind the terraces: short, and only earth.
        lane(&[(400.0, 500.0), (556.0, 450.0), (640.0, 310.0)], 0.05, Life::OldHomes),
        lane(&[(620.0, 90.0), (590.0, 180.0), (480.0, 310.0)], 0.2, Life::NewHomes),
    ];
    let places = vec![
        Place { kind: PlaceKind::Stadium, at: STADIUM },
        Place { kind: PlaceKind::SmallMarket, at: MARKET },
    ];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Mixed, soil: Soil::Laterite },
        lanes,
    }
}
