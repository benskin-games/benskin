//! The village of the fishermen, in the south-east: small houses down to the edge of the lake.

use super::{Area, Quarter, Zone, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (350.0, 560.0), high: (730.0, 800.0) };

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        lane(&[(400.0, 500.0), (412.0, 580.0), (400.0, 650.0), (520.0, 720.0)], 0.1, Life::Lowland),
        lane(
            &[(520.0, 720.0), (640.0, 650.0), (628.0, 580.0), (640.0, 500.0)],
            0.2,
            Life::OldHomes,
        ),
    ];
    let places = vec![Place { kind: PlaceKind::FishingVillage, at: (520.0, 720.0) }];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Winding, soil: Soil::ValleyClay },
        lanes,
    }
}
