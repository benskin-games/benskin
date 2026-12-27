//! The road between the mountain town and the market town: 4 km of good asphalt over the grass of the
//! highlands. It goes up and down over the hills. Two villages live from it, one in each large bend.
//! Between the bends, an old earth track goes straight over the back of a hill: short, steep and bad.
//! Herders meet their buyers in the first village.

use super::{Area, Field, Gate, Plan, Point, Region, Standing, Zone, ground_beside, lane};
use crate::{
    map::{BuildingKind, Crop, Hill, Layout, Life, Place, PlaceKind, Street},
    region::RoadVillage,
    soil::Soil,
};

/// From the mountain town, in the west, to the first village.
const FIRST: [Point; 8] = [
    (-900.0, -690.0),
    (-740.0, -690.0),
    (-560.0, -715.0),
    (-340.0, -680.0),
    (-140.0, -660.0),
    (60.0, -720.0),
    (260.0, -670.0),
    (460.0, -620.0),
];
/// Through the first village.
const MARKET_VILLAGE: [Point; 3] = [(460.0, -620.0), (580.0, -470.0), (540.0, -290.0)];
/// Over the high grass, to the second village.
const SECOND: [Point; 6] = [
    (540.0, -290.0),
    (380.0, -190.0),
    (180.0, -220.0),
    (-20.0, -160.0),
    (-220.0, -200.0),
    (-400.0, -110.0),
];
/// Through the second village.
const OLD_VILLAGE: [Point; 3] = [(-400.0, -110.0), (-480.0, 60.0), (-400.0, 230.0)];
/// Down to the market town.
const THIRD: [Point; 6] = [
    (-400.0, 230.0),
    (-220.0, 310.0),
    (0.0, 270.0),
    (220.0, 340.0),
    (420.0, 310.0),
    (600.0, 310.0),
];

/// The ground of the two villages.
const VILLAGES: [Area; 2] = [
    Area { low: (430.0, -640.0), high: (710.0, -260.0) },
    Area { low: (-590.0, -100.0), high: (-370.0, 260.0) },
];

/// The names of the villages: the cattle of the first one, and the baobab of the second one.
pub(super) const NAMED: [RoadVillage; 2] = [
    RoadVillage { name: "Grandes Cornes", area: VILLAGES[0] },
    RoadVillage { name: "Vieille Ombre", area: VILLAGES[1] },
];

/// The hills. No two of them overlap, so each one is as steep as it says.
const HILLS: [(Point, f32, f32); 8] = [
    ((-640.0, -705.0), 170.0, 12.0),
    ((-250.0, -680.0), 180.0, 13.0),
    ((150.0, -705.0), 160.0, 11.0),
    ((325.0, -430.0), 160.0, 12.0),
    ((80.0, -190.0), 180.0, 14.0),
    ((-250.0, 60.0), 150.0, 11.5),
    ((-105.0, 305.0), 130.0, -8.0),
    ((320.0, 325.0), 180.0, 12.0),
];

/// The lane of the small market is not straight across: this is the way from its left to its right.
const ACROSS: (f32, f32) = (-0.132_163_7, 0.991_227_9);

/// The roofs of the small market, the pens beside it, and the tree of the other village.
pub(super) const STANDING: [Standing; 6] = {
    use BuildingKind::{CattlePen, CattleRamp, MarketShed, OldBaobab};
    const RIGHT: (f32, f32) = ACROSS;
    const LEFT: (f32, f32) = (-ACROSS.0, -ACROSS.1);
    [
        Standing { kind: MarketShed, at: (605.4, -478.92), towards: RIGHT },
        Standing { kind: MarketShed, at: (602.18, -454.74), towards: LEFT },
        Standing { kind: CattlePen, at: (620.1, -452.95), towards: LEFT },
        Standing { kind: CattlePen, at: (631.0, -451.5), towards: LEFT },
        Standing { kind: CattleRamp, at: (624.88, -473.7), towards: RIGHT },
        // The second village meets under it.
        Standing { kind: OldBaobab, at: (-443.5, 22.0), towards: (-0.905, -0.426) },
    ]
};

/// Bananas behind the houses of the second village.
pub(super) const FIELDS: [Field; 1] = [Field {
    plant: Crop::Banana,
    area: Area { low: (-450.0, 60.0), high: (-400.0, 130.0) },
    apart: 7.0,
}];

pub(super) fn plan() -> Plan {
    // The whole road is one lane: who lives beside it changes.
    let parts = [
        (&FIRST[..], Life::OpenRoad),
        (&MARKET_VILLAGE, Life::Homes),
        (&SECOND, Life::OpenRoad),
        (&OLD_VILLAGE, Life::OldHomes),
        (&THIRD, Life::OpenRoad),
    ];
    let road: Vec<Street> =
        parts.into_iter().flat_map(|(points, life)| lane(points, 0.86, life)).collect();
    let lanes = vec![
        road,
        // Behind the first village, past its market.
        lane(
            &[(580.0, -470.0), (670.0, -458.0), (650.0, -360.0), (540.0, -290.0)],
            0.15,
            Life::OldHomes,
        ),
        // Behind the second one.
        lane(
            &[(-480.0, 60.0), (-545.0, 100.0), (-530.0, 190.0), (-400.0, 230.0)],
            0.1,
            Life::OldHomes,
        ),
        // The old tracks, straight over the hills.
        lane(
            &[(260.0, -670.0), (290.0, -540.0), (325.0, -430.0), (340.0, -300.0), (380.0, -190.0)],
            0.05,
            Life::OpenRoad,
        ),
        lane(
            &[(-220.0, -200.0), (-245.0, -60.0), (-250.0, 60.0), (-215.0, 190.0), (-220.0, 310.0)],
            0.05,
            Life::OpenRoad,
        ),
    ];
    let [market, old] = VILLAGES;
    Plan {
        open: ground_beside(&lanes, 40.0, &VILLAGES),
        zones: vec![
            Zone { area: market, layout: Layout::Winding, soil: Soil::Laterite },
            Zone { area: old, layout: Layout::Winding, soil: Soil::Laterite },
        ],
        places: vec![Place { kind: PlaceKind::SmallMarket, at: (580.0, -470.0) }],
        lit: Vec::new(),
        bumps: Vec::new(),
        gates: vec![
            Gate::new(FIRST[0], FIRST[1], Region::MountainTown),
            Gate::new(THIRD[5], THIRD[4], Region::MarketTown),
        ],
        lanes,
        kiosk: None,
        workshop: None,
        hills: HILLS.map(|(middle, radius, height)| Hill { middle, radius, height }).to_vec(),
        land: None,
        rivers: Vec::new(),
    }
}
