//! The hospital and the schools, in the east: people in a hurry at any hour, and pupils at noon.
//!
//! The hospital fills a block: its main house, its gate and the way in for emergencies look at the road
//! to the hills, and its wards look at the street behind. The lycée looks at the avenue to the east.

use super::{Point, Standing, moved::Moved};
use crate::map::BuildingKind;

const NORTH: (f32, f32) = (0.0, -1.0);
const SOUTH: (f32, f32) = (0.0, 1.0);

/// The hospital and its pharmacies, beside a street to the east at `z` -280.
const HOSPITAL: [Standing; 6] = [
    stands(BuildingKind::Pharmacy, (955.0, -266.4), NORTH),
    stands(BuildingKind::Hospital, (983.5, -260.7), NORTH),
    stands(BuildingKind::HospitalGate, (1021.0, -269.7), NORTH),
    stands(BuildingKind::Emergency, (1048.5, -261.3), NORTH),
    stands(BuildingKind::Stretcher, (1036.8, -262.5), NORTH),
    stands(BuildingKind::Pharmacy, (1012.0, -298.0), SOUTH),
];

/// Its wards, beside a street at `z` -226. The covered way joins the two.
const WARDS: [Standing; 3] = [
    stands(BuildingKind::Ward, (1004.0, -240.3), SOUTH),
    stands(BuildingKind::Walkway, (1018.9, -241.0), SOUTH),
    stands(BuildingKind::Ward, (1033.8, -240.3), SOUTH),
];

/// The lycée with its yard behind the gate, beside a street at `z` -226.
const SCHOOLS: [Standing; 7] = [
    stands(BuildingKind::Lycee, (902.5, -211.3), NORTH),
    stands(BuildingKind::LyceeGate, (868.5, -216.1), NORTH),
    stands(BuildingKind::Classrooms, (841.5, -212.5), NORTH),
    stands(BuildingKind::FlagMast, (867.0, -208.0), NORTH),
    stands(BuildingKind::SchoolBell, (878.6, -207.5), NORTH),
    // They close the yard, and look at the street behind it.
    stands(BuildingKind::Classrooms, (851.0, -167.2), SOUTH),
    stands(BuildingKind::Classrooms, (881.0, -167.2), SOUTH),
];

const fn stands(kind: BuildingKind, at: (f32, f32), towards: (f32, f32)) -> Standing {
    Standing { kind, at, towards }
}

/// Each group stands along a road of the town, as it stood in the plan of the quarter.
pub(super) fn standing() -> impl Iterator<Item = Standing> {
    const EAST: Point = (1.0, 0.0);
    // On the road of the hospital, on the street behind it, and on the avenue.
    let hospital =
        Moved { from: (1003.0, -280.0), to: (991.8, -238.0), along: (EAST, (49.2, -128.6)) };
    let wards =
        Moved { from: (1019.0, -226.0), to: (1084.8, -216.6), along: (EAST, (39.8, -95.1)) };
    let schools =
        Moved { from: (876.0, -226.0), to: (884.7, -73.6), along: (EAST, (-110.3, -28.1)) };
    let of = |group: &'static [Standing], to: Moved| group.iter().map(move |it| to.standing(*it));
    of(&HOSPITAL, hospital).chain(of(&WARDS, wards)).chain(of(&SCHOOLS, schools))
}
