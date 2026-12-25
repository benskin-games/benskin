//! The plantations, between the old quarter and the market: banana and cocoa along earth tracks.

use super::{Area, Quarter, Zone, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (-450.0, 200.0), high: (-190.0, 400.0) };

pub(super) fn quarter() -> Quarter {
    let lanes = vec![lane(
        &[(-320.0, 420.0), (-310.0, 330.0), (-200.0, 310.0), (-140.0, 350.0)],
        0.1,
        Life::Quiet,
    )];
    let places = vec![
        Place { kind: PlaceKind::Plantation, at: (-200.0, 310.0) },
        Place { kind: PlaceKind::CattleMarket, at: (-310.0, 330.0) },
    ];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Winding, soil: Soil::ValleyClay },
        lanes,
    }
}
