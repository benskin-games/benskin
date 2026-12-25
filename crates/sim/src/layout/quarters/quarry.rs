//! The quarry, behind the housing estate: a hill that people cut away, dust, and trucks of sand.

use super::{Area, Quarter, Zone, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (970.0, -680.0), high: (1190.0, -340.0) };

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        // The track of the trucks, from the estate around the cut and down to the hospital.
        lane(
            &[
                (920.0, -550.0),
                (1010.0, -560.0),
                (1120.0, -600.0),
                (1140.0, -480.0),
                (1130.0, -280.0),
            ],
            0.15,
            Life::Quiet,
        ),
        // Through the cut.
        lane(&[(1010.0, -560.0), (1050.0, -430.0), (1130.0, -280.0)], 0.05, Life::OpenRoad),
    ];
    let places = vec![Place { kind: PlaceKind::Quarry, at: (1010.0, -560.0) }];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Winding, soil: Soil::RedClay },
        lanes,
    }
}
