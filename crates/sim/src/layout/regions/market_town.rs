//! The market town, Mbouda: one of the largest markets of the highlands, where the roads to four
//! other towns meet.
//!
//! It takes the spirit of the real town and is no copy of it. `scripts/town/mbouda.py` draws its
//! streets. The market lies between the main street and the street behind it. The road of the other
//! towns comes in over a brook, between bananas. The way over the high plateau
//! leads down to the town on the lake.

use super::{Area, Field, Gate, Plan, Point, Region, Standing, Zone, drawn};
use crate::{
    map::{BuildingKind, BumpKind, Crop, Hill, Layout, Place, PlaceKind, SpeedBump},
    soil::Soil,
    water::River,
};

/// Every street, as `scripts/town/export.py` wrote it.
const STREETS: &str = include_str!("../../../../../data/towns/mbouda.toml");

/// The quarters in the west, on red clay.
const WEST: Area = Area { low: (-910.0, -840.0), high: (-90.0, 300.0) };
/// The low ground around the pond.
const LOW: Area = Area { low: (-910.0, 300.0), high: (-90.0, 780.0) };
/// The market, the main street and the high plateau.
const CENTRE: Area = Area { low: (-90.0, -840.0), high: (290.0, 780.0) };
/// The newer quarters, down to the brook with the bananas.
const EAST: Area = Area { low: (290.0, -840.0), high: (950.0, 780.0) };

/// Where the road from the mountain town comes in, and the corner after it.
const GATE: [Point; 2] = [(928.0, 322.0), (870.0, 339.0)];

/// Where the road to the town on the lake leaves, over the high plateau, and the corner before it.
const TO_THE_LAKE: [Point; 2] = [(-565.0, -812.0), (-548.0, -778.3)];

/// The brook with the bananas. It is too deep to ride through. It is the start of the great river, and
/// flows to the village in the forest.
const BROOK: [Point; 12] = [
    (758.0, 840.0),
    (805.0, 620.0),
    (742.0, 480.0),
    (772.0, 330.0),
    (828.0, 180.0),
    (890.0, 30.0),
    (838.0, -130.0),
    (850.0, -270.0),
    (762.0, -400.0),
    (790.0, -560.0),
    (738.0, -720.0),
    (800.0, -880.0),
];
/// The small one in the west. One can walk through it.
const SMALL_BROOK: [Point; 11] = [
    (-940.0, -330.0),
    (-800.0, -338.0),
    (-690.0, -250.0),
    (-712.0, -110.0),
    (-668.0, 20.0),
    (-712.0, 160.0),
    (-668.0, 300.0),
    (-600.0, 420.0),
    (-632.0, 560.0),
    (-560.0, 690.0),
    (-610.0, 840.0),
];

/// The four lanes of the market, along the main street.
const LANES: [f32; 4] = [63.0, 113.0, 163.0, 213.0];
const LEFT: Point = (-1.0, 0.0);
const RIGHT: Point = (1.0, 0.0);
/// Where the roofs of the market stand along its lanes.
const ROOFS: [f32; 5] = [134.2, 103.1, 72.0, 40.9, 9.8];
/// Two small stands fill the ground after a roof. A bike slips through beside each of them.
const AFTER_A_ROOF: [f32; 2] = [12.45, 18.65];

const fn at(kind: BuildingKind, x: f32, z: f32, towards: Point) -> Standing {
    Standing { kind, at: (x, z), towards }
}

/// The roofs and the stands of the market, then the animals, then the high houses of the centre.
pub(super) const STANDING: [Standing; 122] = {
    use BuildingKind::{
        BananaShed, BananaTree, Bank, CattlePen, CattleRamp, CattleShed, CocoaDryer, CocoaTree,
        DrumMonument, MarketShed, RiderMonument, Stall, TallBuilding, TraderStatue, ZebuStatue,
    };
    let mut all = [at(Bank, 16.4, 121.0, LEFT); 122];
    let mut number = 0;
    let mut lane = 0;
    while lane < 2 * LANES.len() {
        // One row on each side: the front of a roof is 8 m from the lane, and of a stand 7 m.
        let towards = if lane % 2 == 0 { RIGHT } else { LEFT };
        let x = LANES[lane / 2];
        let mut roof = 0;
        while roof < ROOFS.len() {
            all[number] = at(MarketShed, x - 12.2 * towards.0, ROOFS[roof], towards);
            number += 1;
            let mut stand = 0;
            // No stand is on the street after the last roof.
            while stand < AFTER_A_ROOF.len() && roof + 1 < ROOFS.len() {
                let z = ROOFS[roof] - AFTER_A_ROOF[stand];
                all[number] = at(Stall, x - 8.3 * towards.0, z, towards);
                number += 1;
                stand += 1;
            }
            roof += 1;
        }
        lane += 1;
    }
    let rest = [
        at(CattleShed, 652.5, 232.0, LEFT),
        at(CattlePen, 652.0, 260.0, LEFT),
        at(CattlePen, 652.0, 272.0, LEFT),
        at(CattlePen, 628.0, 260.0, RIGHT),
        at(CattleRamp, 626.5, 244.0, RIGHT),
        at(ZebuStatue, 627.0, 222.0, RIGHT),
        // They show from the roads that come in.
        at(TallBuilding, -17.0, 38.0, RIGHT),
        at(TallBuilding, -17.0, 96.0, RIGHT),
        at(TallBuilding, 17.0, -66.6, LEFT),
        // The landmark, where the roads to the other towns meet.
        at(RiderMonument, 0.0, -150.0, (0.0, 1.0)),
        // On the corner where the main street comes to the market.
        at(DrumMonument, 17.2, 163.0, LEFT),
        // Where the street behind the market comes to it.
        at(TraderStatue, 281.0, 156.0, LEFT),
        // The farms behind the brook.
        at(BananaShed, 880.0, 351.0, (0.0, -1.0)),
        at(CocoaDryer, 850.0, 326.0, (0.0, 1.0)),
        at(CocoaDryer, 864.0, 322.0, (0.0, 1.0)),
        // Each beside the building that takes its fruit.
        at(BananaTree, 868.0, 351.0, (0.0, -1.0)),
        at(CocoaTree, 838.0, 326.0, (0.0, 1.0)),
    ];
    let mut other = 0;
    while other < rest.len() {
        all[number + other] = rest[other];
        other += 1;
    }
    all
};

const fn bananas(low: Point, high: Point) -> Field {
    Field { plant: Crop::Banana, area: Area { low, high }, apart: 9.0 }
}

/// What grows behind the brook.
pub(super) const FIELDS: [Field; 5] = [
    bananas((810.0, 366.0), (858.0, 420.0)),
    bananas((870.0, 372.0), (922.0, 440.0)),
    bananas((880.0, 230.0), (924.0, 300.0)),
    bananas((868.0, -90.0), (924.0, -30.0)),
    Field {
        plant: Crop::Cocoa,
        area: Area { low: (818.0, 470.0), high: (920.0, 560.0) },
        apart: 12.0,
    },
];

pub(super) fn plan() -> Plan {
    let zone = |area, layout, soil| Zone { area, layout, soil };
    // A test reads the file, so it never fails in the game.
    let lanes = drawn::town(STREETS).map(|town| town.lanes).unwrap_or_default();
    Plan {
        zones: vec![
            zone(CENTRE, Layout::Mixed, Soil::Laterite),
            zone(WEST, Layout::Winding, Soil::RedClay),
            zone(LOW, Layout::Winding, Soil::ValleyClay),
            zone(EAST, Layout::Mixed, Soil::RedClay),
        ],
        open: Vec::new(),
        places: vec![
            Place { kind: PlaceKind::Market, at: (LANES[1], 150.0) },
            Place { kind: PlaceKind::CattleMarket, at: (640.0, 250.0) },
            Place { kind: PlaceKind::BusStation, at: (-250.0, -287.0) },
        ],
        lit: vec![(0.0, 190.0), (0.0, 150.0), (0.0, -40.0), (0.0, -130.0)],
        bumps: [130.0, 15.0, -75.0]
            .map(|z| SpeedBump { kind: BumpKind::Laid, at: (0.0, z), ahead: (0.0, 1.0) })
            .to_vec(),
        gates: vec![
            Gate::new(GATE[0], GATE[1], Region::SecondRoad),
            Gate::new(TO_THE_LAKE[0], TO_THE_LAKE[1], Region::LakeTown),
        ],
        lanes,
        kiosk: Some((16.0, 90.0)),
        workshop: Some((-16.0, -85.0)),
        // The high plateau, and two backs of land in the south.
        hills: vec![
            Hill { middle: (-110.0, -650.0), radius: 165.0, height: 11.0 },
            Hill { middle: (430.0, -640.0), radius: 170.0, height: 9.0 },
            Hill { middle: (-250.0, 610.0), radius: 145.0, height: 8.0 },
            Hill { middle: (420.0, 610.0), radius: 145.0, height: 9.0 },
        ],
        land: None,
        rivers: vec![
            River::through(&BROOK, 2.4, 1.6, 2.6),
            River::through(&SMALL_BROOK, 1.0, 0.35, 3.7),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_of_the_streets_is_read() {
        assert!(drawn::town(STREETS).unwrap().lanes.len() > 400);
    }
}
