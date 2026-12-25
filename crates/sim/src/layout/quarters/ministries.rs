//! The ministries, north of the new quarter: broad avenues between large buildings.

use super::{Area, Point, Quarter, Standing, Zone, lane};
use crate::{
    map::{BuildingKind, Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (90.0, -620.0), high: (550.0, -200.0) };

/// The roundabout: its middle has the carved poles. The avenue and the street from the west end on
/// its points, which stand 20 metres from the middle.
const RING: [Point; 8] = [
    (420.0, -470.0),
    (414.14, -455.86),
    (400.0, -450.0),
    (385.86, -455.86),
    (380.0, -470.0),
    (385.86, -484.14),
    (400.0, -490.0),
    (414.14, -484.14),
];

/// What stands at one spot. The tower is the landmark, in `map/landmark.rs`.
pub(super) const STANDING: [Standing; 3] = [
    // The middle of the roundabout.
    Standing { kind: BuildingKind::CarvedPoles, at: (400.0, -470.0), towards: (0.0, 1.0) },
    Standing { kind: BuildingKind::CouncilHall, at: (400.0, -430.0), towards: (0.0, -1.0) },
    // A ministry that stands alone, among the houses in the west. Nobody cleans around it.
    Standing { kind: BuildingKind::MinistryOffice, at: (139.0, -560.0), towards: (-1.0, 0.0) },
];

pub(super) fn quarter() -> Quarter {
    let [east, south_east, _, _, west, _, north, _] = RING;
    let around: Vec<Point> = RING.into_iter().chain([east]).collect();
    let lanes = vec![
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
        lane(&[(120.0, -470.0), (240.0, -470.0)], 0.7, Life::Homes),
        // The good roads come last: the last one keeps its asphalt where two meet.
        // The avenue. It bends around the quarter, and the police know it.
        lane(&[(480.0, -150.0), (480.0, -310.0)], 1.0, Life::Avenue),
        // From here on, the town keeps it clean.
        lane(&[(480.0, -310.0), (480.0, -390.0), south_east], 1.0, Life::Ministries),
        lane(&around, 1.0, Life::Ministries),
        lane(&[north, (400.0, -650.0)], 1.0, Life::Ministries),
        lane(&[(240.0, -470.0), west], 1.0, Life::Ministries),
    ];
    let places = vec![Place { kind: PlaceKind::Ministries, at: east }];
    Quarter { places, zone: Zone { area: AREA, layout: Layout::Grid, soil: Soil::Laterite }, lanes }
}
