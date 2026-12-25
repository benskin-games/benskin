//! The ministries, north of the new quarter: broad avenues between large buildings.

use super::{Area, Quarter, Zone, lane};
use crate::{
    map::{Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (30.0, -620.0), high: (550.0, -200.0) };

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        // The avenue. It bends around the quarter, and the police know it.
        lane(
            &[(480.0, -150.0), (480.0, -390.0), (400.0, -470.0), (400.0, -650.0)],
            0.95,
            Life::Avenue,
        ),
        // Straight through, but broken and dark.
        lane(
            &[(480.0, -310.0), (360.0, -320.0), (240.0, -470.0), (240.0, -650.0)],
            0.15,
            Life::OldHomes,
        ),
        lane(
            &[(120.0, -650.0), (120.0, -470.0), (120.0, -310.0), (240.0, -290.0), (360.0, -320.0)],
            0.5,
            Life::Homes,
        ),
        lane(&[(120.0, -470.0), (400.0, -470.0)], 0.7, Life::Homes),
    ];
    let places = vec![Place { kind: PlaceKind::Ministries, at: (400.0, -470.0) }];
    Quarter { places, zone: Zone { area: AREA, layout: Layout::Grid, soil: Soil::Laterite }, lanes }
}
