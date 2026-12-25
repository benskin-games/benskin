//! The university, in the north-west: lecture halls far from each other, between lawns.
//!
//! The avenue comes from the boulevard to the faculty. An old tarred road goes around the lawns, and the
//! students' own way goes straight across them. Behind the lecture halls, students rent rooms.

use super::{Area, Quarter, Standing, Zone, lane};
use crate::{
    map::{BuildingKind, Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (-510.0, -960.0), high: (-190.0, -680.0) };
/// Where the avenue ends, in front of the faculty.
const FACULTY: (f32, f32) = (-350.0, -800.0);
/// Behind the lawns, where the two sides of the ring meet.
const BEHIND: (f32, f32) = (-335.0, -930.0);
/// The corner of the ring where the track to the west starts.
const WEST: (f32, f32) = (-455.0, -790.0);

/// The gate, beside the boulevard. Behind it, a lawn leads to the faculty.
pub(super) const STANDING: [Standing; 1] =
    [Standing { kind: BuildingKind::CampusGate, at: (-389.0, -661.0), towards: (0.0, 1.0) }];

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        lane(&[(-350.0, -650.0), (-350.0, -760.0), FACULTY], 0.5, Life::Campus),
        lane(&[FACULTY, WEST, (-472.0, -860.0), (-430.0, -920.0), BEHIND], 0.5, Life::Campus),
        lane(
            &[FACULTY, (-285.0, -803.0), (-266.0, -852.0), (-285.0, -908.0), BEHIND],
            0.5,
            Life::Students,
        ),
        // Straight across the lawns: short, and only earth.
        lane(&[FACULTY, (-342.0, -865.0), BEHIND], 0.1, Life::Quiet),
        // Its end keeps its place: a house beside the ring moves with it, and then those after it.
        lane(&[BEHIND, (-305.0, -940.0), (-300.0, -1000.0)], 0.5, Life::Students),
        lane(&[WEST, (-490.0, -755.0), (-610.0, -740.0)], 0.15, Life::Quiet),
    ];
    Quarter {
        places: vec![Place { kind: PlaceKind::University, at: FACULTY }],
        zone: Zone { area: AREA, layout: Layout::Mixed, soil: Soil::ValleyClay },
        lanes,
    }
}
