//! The village of the fishermen, in the south-east: low homes of old boards down to the beach. The coast
//! road leads past it, and the beach starts about 7 metres south of that road.

use super::Standing;
use crate::map::BuildingKind;

/// Beside the lighthouse, along the coast road, with their backs to the sea. The lighthouse is the
/// landmark, in `layout/large_town.rs`.
pub(super) const STANDING: [Standing; 3] = {
    const TO_THE_ROAD: (f32, f32) = (-0.0484, -0.9988);
    [
        Standing { kind: BuildingKind::FishersBar, at: (501.5, 680.9), towards: TO_THE_ROAD },
        Standing { kind: BuildingKind::FishShelter, at: (526.6, 680.2), towards: TO_THE_ROAD },
        Standing { kind: BuildingKind::Smokehouse, at: (538.0, 678.1), towards: TO_THE_ROAD },
    ]
};
