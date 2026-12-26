//! The quarter of the mosque, in the east: tailors, grilled meat in the evening, and lanes that bend
//! between old houses.

use super::Standing;
use crate::map::BuildingKind;

/// What stands at one spot.
pub(super) const STANDING: [Standing; 4] = [
    // Beyond the road to the port, the large mosque closes the view along a street from the west: a
    // rider sees the dome from its other end.
    Standing { kind: BuildingKind::Mosque, at: (886.2, 159.2), towards: (-0.9727, -0.2322) },
    // People wash beside it, and the gate leads into the court.
    Standing { kind: BuildingKind::MosqueWash, at: (886.0, 130.6), towards: (-0.9189, -0.3945) },
    Standing { kind: BuildingKind::MosqueGate, at: (894.3, 108.5), towards: (-0.9189, -0.3945) },
    // The first mosque of the quarter closes the view along a lane.
    Standing { kind: BuildingKind::OldMosque, at: (970.6, 199.7), towards: (-0.1851, 0.9827) },
];
