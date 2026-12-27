//! The large town: the centre with its crossroads, the quarters around it, the rivers and the sea.
//!
//! Its streets are in `data/towns/large-town.toml`: large roads that follow the rivers and the hills,
//! and small streets between them. `docs/reference/town-plan.md` says where everything is.

use std::sync::OnceLock;

use super::{Point, Standing, drawn, drawn::Town, regions::Plan};
use crate::{
    map::{
        Area, BuildingKind, BumpKind, KIOSK, Layout, Place, PlaceKind, SpeedBump, WORKSHOP, Zone,
    },
    region::{Gate, Region},
    soil::Soil,
    warnings::Warned,
};

/// All of its ground: one square, because the town and its rivers fill it.
pub(super) const GROUND: Area = Area { low: (-770.0, -1160.0), high: (1190.0, 800.0) };

/// Where the road to the other towns leaves the map.
const TOLL: Point = (1185.0, -1010.0);

/// The landmarks: each one shows from far away, so that a rider finds the way without the map.
pub(super) const LANDMARKS: [Standing; 8] = [
    standing(BuildingKind::MarketHall, (51.4, 458.6), (0.9565, -0.2918)),
    standing(BuildingKind::StationGate, (2.8, -1033.0), (-0.9641, 0.2655)),
    standing(BuildingKind::WaterTower, (748.2, -483.2), (0.9860, 0.1667)),
    standing(BuildingKind::ChiefHall, (-637.4, 357.6), (-0.3862, -0.9224)),
    standing(BuildingKind::HillMast, (-283.0, -379.0), (0.3714, -0.9285)),
    standing(BuildingKind::MinistryTower, (441.5, -480.0), (-0.4814, 0.8765)),
    // The statue on the way down to the fishermen.
    standing(BuildingKind::FisherStatue, (439.3, 678.5), (0.0739, -0.9973)),
    // Above the beach, with its back to the sea.
    standing(BuildingKind::Lighthouse, (514.6, 680.7), (-0.0484, -0.9988)),
];

/// The road works, the bus and the signs.
pub(super) const WARNED: Warned =
    Warned { works: (194.3, -125.5), bus: (36.0, -830.0), bad_road: (385.9, -455.9) };

const fn standing(kind: BuildingKind, at: Point, towards: Point) -> Standing {
    Standing { kind, at, towards }
}

/// What its file says. The map is asked for often, so the file is read once.
fn town() -> &'static Town {
    static TOWN: OnceLock<Town> = OnceLock::new();
    // A test reads the same file, so a town without streets never ships.
    TOWN.get_or_init(|| {
        drawn::town(include_str!("../../../../data/towns/large-town.toml")).unwrap_or_default()
    })
}

/// The large power lines, each from its source to its end. The first ones start at the power station.
pub(super) fn power_lines() -> &'static [Vec<Point>] {
    &town().power
}

/// The places with a name. Each one is on a street.
fn places() -> Vec<Place> {
    use PlaceKind::{
        BusStation, CattleMarket, Crossroads, Factories, FishingVillage, Hill, Hospital,
        HousingEstate, Lowland, Market, Ministries, MosqueQuarter, Plantation, PoliceCheck, Port,
        Quarry, Scrapyards, SmallMarket, Stadium, Toll, University,
    };
    let places = [
        (Crossroads, (0.0, -150.0)),
        // The good road out is the trap: the police wait there.
        (PoliceCheck, (7.4, -429.65)),
        (Market, (60.0, 430.0)),
        (BusStation, (-6.9, -1030.3)),
        (HousingEstate, (760.0, -470.0)),
        (Lowland, (-648.6, 345.5)),
        (Hill, (-268.0, -392.0)),
        (SmallMarket, (-270.0, -593.0)),
        (University, (-390.0, -882.0)),
        (Ministries, (420.0, -470.0)),
        (Factories, (326.0, -815.0)),
        // In front of the gate of the stadium, and of the shed of the market beside it.
        (Stadium, (385.0, 400.0)),
        (SmallMarket, (385.0, 471.0)),
        (Plantation, (-430.0, 362.0)),
        (CattleMarket, (-300.0, 372.0)),
        (FishingVillage, (540.0, 668.0)),
        (Hospital, (995.6, -250.4)),
        (MosqueQuarter, (861.9, 153.4)),
        (Port, (1000.0, 650.0)),
        (Quarry, (1002.0, -1001.9)),
        (Scrapyards, (897.5, -876.0)),
        (Toll, TOLL),
    ];
    places.map(|(kind, at)| Place { kind, at }).to_vec()
}

/// The earth of each part, and how its streets lie. Together they cover all of the ground.
///
/// The town stands on hills of red earth. The old quarter lies in the valley, where the clay is grey,
/// and the diggers of the new quarter have just cut into the red clay of a hill.
fn zones() -> Vec<Zone> {
    let zone = |low, high, layout, soil| Zone { area: Area { low, high }, layout, soil };
    vec![
        // The centre comes first.
        zone((-150.0, -240.0), (190.0, 240.0), Layout::Mixed, Soil::Laterite),
        // The old quarter, and the hill north of it.
        zone((-770.0, -240.0), (-150.0, 240.0), Layout::Winding, Soil::ValleyClay),
        zone((-770.0, -620.0), (-110.0, -240.0), Layout::Winding, Soil::RedClay),
        // The university.
        zone((-770.0, -1160.0), (-110.0, -620.0), Layout::Winding, Soil::ValleyClay),
        // The lowland, where water stands after every rain, and the plantations.
        zone((-770.0, 240.0), (-150.0, 800.0), Layout::Winding, Soil::ValleyClay),
        // The market.
        zone((-150.0, 240.0), (330.0, 800.0), Layout::Mixed, Soil::Laterite),
        // From the centre to the bus station.
        zone((-110.0, -1160.0), (190.0, -240.0), Layout::Mixed, Soil::Laterite),
        // The factories, then the ministries.
        zone((190.0, -1160.0), (570.0, -620.0), Layout::Grid, Soil::RedClay),
        zone((190.0, -620.0), (570.0, -240.0), Layout::Grid, Soil::Laterite),
        // The new quarter.
        zone((190.0, -240.0), (570.0, 240.0), Layout::Grid, Soil::RedClay),
        // The stadium, then the village of the fishermen.
        zone((330.0, 240.0), (710.0, 560.0), Layout::Mixed, Soil::Laterite),
        zone((330.0, 560.0), (710.0, 800.0), Layout::Winding, Soil::PaleSand),
        // The scrapyards, the housing estate and the quarry.
        zone((570.0, -1160.0), (1190.0, -740.0), Layout::Mixed, Soil::RedClay),
        zone((570.0, -740.0), (990.0, -340.0), Layout::Grid, Soil::RedClay),
        zone((990.0, -740.0), (1190.0, -340.0), Layout::Winding, Soil::RedClay),
        // The hospital, the mosque and the port.
        zone((570.0, -340.0), (1190.0, 0.0), Layout::Mixed, Soil::Laterite),
        zone((570.0, 0.0), (1190.0, 240.0), Layout::Winding, Soil::Laterite),
        zone((710.0, 240.0), (1190.0, 380.0), Layout::Winding, Soil::Laterite),
        zone((710.0, 380.0), (1190.0, 800.0), Layout::Grid, Soil::Laterite),
    ]
}

/// The speed bumps. Two of them lie on the main street, where the people who live there built them.
fn bumps() -> Vec<SpeedBump> {
    // Half way between two places on the same straight part of a street.
    let laid = |from: Point, to: Point| {
        let (x, z) = (to.0 - from.0, to.1 - from.1);
        let long = x.hypot(z);
        SpeedBump {
            kind: BumpKind::Laid,
            at: (f32::midpoint(from.0, to.0), f32::midpoint(from.1, to.1)),
            ahead: (x / long, z / long),
        }
    };
    vec![
        SpeedBump::built(-46.0),
        SpeedBump::built(-105.0),
        // On the avenue to the east, before the traders of the centre and after them.
        laid((73.8, -136.3), (130.0, -128.0)),
        laid((194.3, -125.5), (238.2, -124.6)),
        // Before and after the police.
        laid((1.4, -352.5), (4.8, -409.3)),
        laid((17.4, -480.3), (45.0, -580.0)),
    ]
}

pub(super) fn plan() -> Plan {
    Plan {
        zones: zones(),
        open: Vec::new(),
        places: places(),
        lanes: town().lanes.clone(),
        lit: vec![
            (0.0, -150.0),
            (0.0, 91.2),
            (130.0, -128.0),
            (440.0, -92.0),
            (345.0, 150.0),
            (60.0, 430.0),
            (0.0, -930.0),
        ],
        bumps: bumps(),
        gates: vec![Gate::new(TOLL, (1138.0, -1007.9), Region::FirstRoad)],
        kiosk: Some(KIOSK),
        workshop: Some(WORKSHOP),
        hills: super::QUARTER.to_vec(),
        land: super::plateaus::PLATEAUS.clone(),
        // They have mouths and a sea: see `layout::waters`.
        rivers: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game goes on without the streets of a file that it cannot read, so it must be able to.
    #[test]
    fn the_file_of_the_town_is_valid() {
        let town = drawn::town(include_str!("../../../../data/towns/large-town.toml")).unwrap();
        assert!(town.lanes.len() > 300 && town.power.len() > 5);
    }

    #[test]
    fn the_parts_of_the_town_cover_its_ground_without_an_overlap() {
        let size = |area: &Area| area.size().0 * area.size().1;
        let zones = zones();
        for (at, zone) in zones.iter().enumerate() {
            assert!(zones[..at].iter().all(|it| !it.area.overlaps(&zone.area)), "{:?}", zone.area);
        }
        let sum: f32 = zones.iter().map(|zone| size(&zone.area)).sum();
        assert_eq!(sum, size(&GROUND));
    }
}
