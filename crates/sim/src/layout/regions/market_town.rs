//! The market town: a large weekly market, with cattle. What is here now is the least that a rider
//! needs to go through it. The road ends here.

use super::{Area, Field, Gate, Plan, Region, Standing, Zone, ground_beside, lane};
use crate::{
    map::{BuildingKind, Crop, Layout, Life, Place, PlaceKind, Street},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (-310.0, -300.0), high: (310.0, 300.0) };

/// What people built at a spot of its own.
pub(super) const STANDING: [Standing; 11] = {
    use BuildingKind::{
        BananaShed, BananaTree, CattlePen, CattleRamp, CattleShed, CocoaDryer, CocoaTree,
        DrumMonument, RiderMonument, TraderStatue, ZebuStatue,
    };
    const NORTH: (f32, f32) = (0.0, -1.0);
    const SOUTH: (f32, f32) = (0.0, 1.0);
    [
        Standing { kind: RiderMonument, at: (-300.0, -4.0), towards: SOUTH },
        Standing { kind: DrumMonument, at: (100.0, -4.0), towards: SOUTH },
        Standing { kind: ZebuStatue, at: (60.0, 224.0), towards: NORTH },
        Standing { kind: CattleShed, at: (80.0, 224.0), towards: NORTH },
        Standing { kind: CattlePen, at: (100.0, 224.0), towards: NORTH },
        Standing { kind: CattleRamp, at: (120.0, 224.0), towards: NORTH },
        Standing { kind: CocoaDryer, at: (-60.0, 224.0), towards: NORTH },
        Standing { kind: BananaShed, at: (-100.0, 224.0), towards: NORTH },
        // Where the street of the traders meets the main street.
        Standing { kind: TraderStatue, at: (14.0, 196.0), towards: (-1.0, 0.0) },
        // In line with the fronts of the shops, so that no wall hides them.
        Standing { kind: CocoaTree, at: (-49.0, 219.5), towards: NORTH },
        Standing { kind: BananaTree, at: (-88.0, 219.5), towards: NORTH },
    ]
};

/// Plants in rows.
pub(super) const FIELDS: [Field; 1] = [Field {
    plant: Crop::Cocoa,
    area: Area { low: (-150.0, 240.0), high: (-60.0, 290.0) },
    apart: 7.0,
}];

pub(super) fn plan() -> Plan {
    let main = Street::new((0.0, 280.0), (0.0, -280.0), 0.4, Life::Homes).main();
    let west = (-440.0, 10.0);
    let lanes = vec![
        vec![main],
        lane(&[west, (200.0, 10.0)], 0.6, Life::Avenue),
        lane(&[(-200.0, 210.0), (200.0, 210.0)], 0.2, Life::Trade),
        lane(&[(-200.0, -210.0), (200.0, -210.0)], 0.2, Life::OldHomes),
        lane(&[(-200.0, 210.0), (-188.0, 110.0), (-200.0, 10.0)], 0.2, Life::OldHomes),
        lane(&[(-200.0, 10.0), (-210.0, -100.0), (-200.0, -210.0)], 0.1, Life::Quiet),
        lane(&[(200.0, 210.0), (212.0, 110.0), (200.0, 10.0)], 0.2, Life::OldHomes),
        lane(&[(200.0, 10.0), (188.0, -100.0), (200.0, -210.0)], 0.1, Life::OldHomes),
    ];
    Plan {
        zones: vec![Zone { area: AREA, layout: Layout::Mixed, soil: Soil::Laterite }],
        open: ground_beside(&lanes, 30.0, &[AREA]),
        places: vec![Place { kind: PlaceKind::CattleMarket, at: (0.0, 210.0) }],
        lit: vec![(0.0, 10.0)],
        bumps: Vec::new(),
        gates: vec![Gate::new(west, (200.0, 10.0), Region::SecondRoad)],
        lanes,
        kiosk: Some((16.0, 60.0)),
        workshop: Some((-16.0, -60.0)),
        hills: Vec::new(),
        rivers: Vec::new(),
    }
}
