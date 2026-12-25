//! The university, in the north-west: wide lawns, and lecture halls far from each other.

use super::{Area, Quarter, Zone, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (-510.0, -960.0), high: (-190.0, -680.0) };

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        lane(
            &[(-350.0, -650.0), (-350.0, -760.0), (-310.0, -880.0), (-300.0, -1000.0)],
            0.5,
            Life::Estate,
        ),
        lane(
            &[(-350.0, -760.0), (-450.0, -760.0), (-450.0, -880.0), (-310.0, -880.0)],
            0.5,
            Life::Quiet,
        ),
        lane(&[(-450.0, -760.0), (-610.0, -740.0)], 0.15, Life::Quiet),
    ];
    let places = vec![Place { kind: PlaceKind::University, at: (-350.0, -760.0) }];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Mixed, soil: Soil::ValleyClay },
        lanes,
    }
}
