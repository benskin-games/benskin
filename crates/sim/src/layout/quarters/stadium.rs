//! The quarter of the stadium, in the south-east: people everywhere on the day of a match.

use super::{Area, Quarter, Zone, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (350.0, 200.0), high: (730.0, 560.0) };

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        lane(&[(320.0, 310.0), (400.0, 310.0), (640.0, 310.0)], 0.8, Life::Homes),
        lane(&[(400.0, 310.0), (400.0, 500.0)], 0.3, Life::Trade),
        lane(&[(400.0, 500.0), (640.0, 500.0), (640.0, 310.0)], 0.6, Life::Homes),
        // The short way between the two corners.
        lane(&[(400.0, 500.0), (490.0, 410.0), (640.0, 310.0)], 0.05, Life::OldHomes),
        lane(&[(620.0, 90.0), (590.0, 180.0), (480.0, 310.0), (490.0, 410.0)], 0.2, Life::NewHomes),
    ];
    let places = vec![
        Place { kind: PlaceKind::Stadium, at: (490.0, 410.0) },
        Place { kind: PlaceKind::SmallMarket, at: (400.0, 405.0) },
    ];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Mixed, soil: Soil::Laterite },
        lanes,
    }
}
