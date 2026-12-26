//! The university, in the north-west: lecture halls far from each other, between lawns.
//!
//! Its paths are in the file of the large town, with the lives `campus` and `students`. A tarred path goes
//! around the lawns, and the students' own way goes straight across them.

use super::Standing;
use crate::map::BuildingKind;

pub(super) const STANDING: [Standing; 2] = [
    // Beside the avenue. Behind it, a lawn leads to the faculty.
    Standing { kind: BuildingKind::CampusGate, at: (-375.4, -780.6), towards: (-0.5860, 0.8103) },
    Standing { kind: BuildingKind::Faculty, at: (-361.0, -898.5), towards: (0.0, 1.0) },
];
