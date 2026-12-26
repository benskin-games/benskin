//! The plantations, between the old quarter and the market: banana and cocoa along earth tracks.

use super::{Area, Field, Quarter, Standing, Zone, lane};
use crate::{
    map::{BuildingKind, Crop, Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (-450.0, 200.0), high: (-190.0, 400.0) };

/// The house of the planter.
pub(super) const STANDING: [Standing; 1] =
    [Standing { kind: BuildingKind::House, at: (-232.0, 302.0), towards: (0.0, 1.0) }];

/// The bananas behind that house, and the cocoa across the track.
pub(super) const FIELDS: [Field; 2] = [
    Field {
        plant: Crop::Banana,
        area: Area { low: (-242.0, 272.0), high: (-222.0, 290.0) },
        apart: 9.0,
    },
    Field {
        plant: Crop::Cocoa,
        area: Area { low: (-290.0, 345.0), high: (-240.0, 385.0) },
        apart: 8.0,
    },
];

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
