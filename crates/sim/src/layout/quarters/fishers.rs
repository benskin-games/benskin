//! The village of the fishermen, in the south-east: low homes down to the beach, as in Londji near
//! Kribi. The beach starts at about `z` = 740, so no street goes past 725.

use super::{Area, Quarter, Standing, Zone, lane};
use crate::{
    map::{BuildingKind, Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (350.0, 560.0), high: (730.0, 800.0) };

/// Beside the lighthouse, along the road on the shore, with their backs to the sea.
pub(super) const STANDING: [Standing; 3] = {
    const TO_THE_ROAD: (f32, f32) = (0.0, -1.0);
    [
        Standing { kind: BuildingKind::FishShelter, at: (531.0, 723.5), towards: TO_THE_ROAD },
        Standing { kind: BuildingKind::BeachBar, at: (506.5, 723.0), towards: TO_THE_ROAD },
        Standing { kind: BuildingKind::Smokehouse, at: (542.5, 722.0), towards: TO_THE_ROAD },
    ]
};

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        // The good way goes around, along the shore. The lorries of the fish traders take it.
        lane(&[(400.0, 500.0), (410.0, 570.0), (402.0, 640.0), (430.0, 700.0)], 0.55, Life::Homes),
        lane(&[(430.0, 700.0), (520.0, 712.0), (612.0, 700.0)], 0.4, Life::Fishers),
        lane(&[(612.0, 700.0), (638.0, 640.0), (630.0, 570.0), (640.0, 500.0)], 0.55, Life::Homes),
        // Straight through the village: shorter, but full of holes.
        lane(&[(410.0, 570.0), (468.0, 632.0), (520.0, 712.0)], 0.05, Life::Fishers),
        // Between the homes behind the beach.
        lane(&[(468.0, 632.0), (550.0, 660.0), (638.0, 640.0)], 0.1, Life::Fishers),
    ];
    let places = vec![Place { kind: PlaceKind::FishingVillage, at: (520.0, 712.0) }];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Winding, soil: Soil::CoastSand },
        lanes,
    }
}
