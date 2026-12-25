//! The hospital and the schools, in the east: people in a hurry at any hour, and pupils at noon.
//!
//! The hospital fills a block: its main house, its gate and the way in for emergencies look at the
//! street, and its wards look at the lane behind. The lycée is on that same lane, further west.

use super::{Area, Quarter, Standing, Zone, lane};
use crate::{
    map::{BuildingKind, Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (790.0, -340.0), high: (1190.0, 0.0) };

const NORTH: (f32, f32) = (0.0, -1.0);
const SOUTH: (f32, f32) = (0.0, 1.0);

/// The hospital, its pharmacies and the schools.
pub(super) const STANDING: [Standing; 16] = [
    // On the street of the hospital.
    stands(BuildingKind::Pharmacy, (955.0, -266.4), NORTH),
    stands(BuildingKind::Hospital, (983.5, -260.7), NORTH),
    stands(BuildingKind::HospitalGate, (1021.0, -269.7), NORTH),
    stands(BuildingKind::Emergency, (1048.5, -263.3), NORTH),
    stands(BuildingKind::Stretcher, (1036.8, -264.5), NORTH),
    stands(BuildingKind::Pharmacy, (1012.0, -293.5), SOUTH),
    // On the lane behind it. The covered way joins the two wards.
    stands(BuildingKind::Ward, (1004.0, -240.3), SOUTH),
    stands(BuildingKind::Walkway, (1018.9, -241.0), SOUTH),
    stands(BuildingKind::Ward, (1033.8, -240.3), SOUTH),
    // The lycée, with its yard behind the gate.
    stands(BuildingKind::Lycee, (902.5, -211.3), NORTH),
    stands(BuildingKind::LyceeGate, (868.5, -216.1), NORTH),
    stands(BuildingKind::Classrooms, (841.5, -212.5), NORTH),
    stands(BuildingKind::FlagMast, (867.0, -208.0), NORTH),
    stands(BuildingKind::SchoolBell, (878.6, -207.5), NORTH),
    // They close the yard, and look at the good road.
    stands(BuildingKind::Classrooms, (851.0, -167.2), SOUTH),
    stands(BuildingKind::Classrooms, (881.0, -167.2), SOUTH),
];

const fn stands(kind: BuildingKind, at: (f32, f32), towards: (f32, f32)) -> Standing {
    Standing { kind, at, towards }
}

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        // The street of the hospital, with its pharmacies and its traders of food.
        lane(&[(760.0, -280.0), (940.0, -280.0), (1130.0, -280.0)], 0.5, Life::Trade),
        lane(&[(1130.0, -280.0), (1130.0, -150.0)], 0.4, Life::Homes),
        // Past the schools: short, and full of holes.
        lane(
            &[(940.0, -280.0), (932.0, -226.0), (930.0, -188.0), (940.0, -150.0)],
            0.1,
            Life::NewHomes,
        ),
        lane(&[(940.0, -150.0), (930.0, -90.0), (940.0, -30.0), (940.0, 40.0)], 0.2, Life::Homes),
        // Traders wait for the pupils at the gate of the lycée. Behind the wards it is calm.
        lane(&[(760.0, -226.0), (932.0, -226.0)], 0.3, Life::Trade),
        lane(&[(932.0, -226.0), (1130.0, -226.0)], 0.3, Life::OldHomes),
        // Small houses in rows, so that no block is empty in its middle.
        lane(&[(930.0, -188.0), (1130.0, -188.0)], 0.15, Life::OldHomes),
        lane(&[(760.0, -90.0), (930.0, -90.0), (1130.0, -90.0)], 0.2, Life::OldHomes),
        lane(&[(760.0, -30.0), (940.0, -30.0), (1130.0, -30.0)], 0.3, Life::Homes),
    ];
    let places = vec![Place { kind: PlaceKind::Hospital, at: (940.0, -280.0) }];
    Quarter { places, zone: Zone { area: AREA, layout: Layout::Grid, soil: Soil::Laterite }, lanes }
}
