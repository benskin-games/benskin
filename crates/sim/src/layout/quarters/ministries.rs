//! The ministries, north of the new quarter: broad avenues between large buildings, and a roundabout
//! 20 metres wide on each side of its middle, which has the carved poles.

use super::Standing;
use crate::map::BuildingKind;

/// What stands at one spot. The tower is the landmark, in `layout/large_town.rs`.
pub(super) const STANDING: [Standing; 3] = [
    // The middle of the roundabout.
    Standing { kind: BuildingKind::CarvedPoles, at: (400.0, -470.0), towards: (0.0, 1.0) },
    Standing { kind: BuildingKind::CouncilHall, at: (390.4, -419.9), towards: (-0.8270, -0.5622) },
    // A ministry that stands alone, among the houses in the west. Nobody cleans around it.
    Standing {
        kind: BuildingKind::MinistryOffice,
        at: (182.9, -570.7),
        towards: (-0.3473, 0.9378),
    },
];
