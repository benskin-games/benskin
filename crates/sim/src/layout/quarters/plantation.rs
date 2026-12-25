//! The plantations, between the old quarter and the market: bananas, cocoa, and the cattle market.
//!
//! A good road goes around them. The old lane goes straight through, and is short and in a bad
//! state. A deep river passes in the west, outside of the good road.

use super::{Area, Field, Quarter, Standing, Zone, lane};
use crate::{
    map::{BuildingKind, Layout, Life, ObjectKind, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (-450.0, 200.0), high: (-190.0, 400.0) };

/// What people built here: the cattle market first, then the dryers and the shed for bananas.
pub(super) const STANDING: [Standing; 10] = {
    use BuildingKind::{BananaShed, CattlePen, CattleRamp, CattleShed, CocoaDryer, ZebuStatue};
    [
        Standing { kind: ZebuStatue, at: (-323.0, 344.0), towards: (0.0, -1.0) },
        Standing { kind: CattlePen, at: (-338.0, 343.0), towards: (0.0, -1.0) },
        Standing { kind: CattlePen, at: (-350.5, 355.0), towards: (-1.0, 0.0) },
        Standing { kind: CattlePen, at: (-349.5, 343.0), towards: (0.0, -1.0) },
        Standing { kind: CattleShed, at: (-326.0, 363.0), towards: (1.0, 0.0) },
        Standing { kind: CattleRamp, at: (-347.0, 370.0), towards: (-1.0, 0.0) },
        Standing { kind: CocoaDryer, at: (-268.0, 311.0), towards: (0.0, 1.0) },
        Standing { kind: CocoaDryer, at: (-281.0, 313.0), towards: (0.0, 1.0) },
        Standing { kind: CocoaDryer, at: (-294.0, 315.0), towards: (0.0, 1.0) },
        Standing { kind: BananaShed, at: (-217.0, 290.0), towards: (1.0, 0.0) },
    ]
};

/// Bananas, and cocoa.
pub(super) const FIELDS: [Field; 3] = [
    Field {
        plant: ObjectKind::BananaPlant,
        area: Area { low: (-246.0, 234.0), high: (-216.0, 308.0) },
        apart: 9.0,
    },
    Field {
        plant: ObjectKind::BananaPlant,
        area: Area { low: (-302.0, 334.0), high: (-212.0, 394.0) },
        apart: 9.0,
    },
    // Cocoa grows in the shade, as low trees.
    Field {
        plant: ObjectKind::SmallTree,
        area: Area { low: (-352.0, 244.0), high: (-264.0, 304.0) },
        apart: 12.0,
    },
];

pub(super) fn quarter() -> Quarter {
    let lanes = vec![
        // Straight through, past the cattle market.
        lane(
            &[(-320.0, 420.0), (-310.0, 330.0), (-255.0, 320.0), (-200.0, 310.0)],
            0.1,
            Life::Quiet,
        ),
        // Around the fields. The trucks take this one.
        lane(
            &[
                (-320.0, 420.0),
                (-352.0, 386.6),
                (-375.0, 330.0),
                (-360.0, 272.0),
                (-315.0, 232.0),
                (-250.0, 222.0),
                (-205.0, 252.0),
                (-200.0, 310.0),
                (-140.0, 350.0),
            ],
            0.5,
            Life::OpenRoad,
        ),
        lane(&[(-375.0, 330.0), (-310.0, 330.0)], 0.3, Life::OpenRoad),
        // Between the bananas and the cocoa.
        lane(&[(-250.0, 222.0), (-255.0, 320.0)], 0.05, Life::Quiet),
    ];
    let places = vec![
        Place { kind: PlaceKind::Plantation, at: (-200.0, 310.0) },
        Place { kind: PlaceKind::CattleMarket, at: (-310.0, 330.0) },
    ];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Winding, soil: Soil::ValleyClay },
        lanes,
    }
}
