//! The mountain town, Nkongsamba: cooler and greener, below a mountain, with the old railway station
//! where the line from the coast ended.
//!
//! The national road goes through it from west to east and meets the main street at the crossroads
//! of Lele. South-west of there lies the quarter of the station with its warehouses, and between the
//! two, the central market. In the north-west, the houses of the old administration look over the
//! town from the plateau of Poola. In the north-east, the cathedral stands on a hill of its own. The
//! planned quarters, which have numbers and no names, fill the south-east around a round church.

use super::{Area, Field, Gate, Plan, Point, Region, Standing, Zone, ground_beside, lane};
use crate::{
    map::{BuildingKind, BumpKind, Hill, Layout, Life, Place, PlaceKind, SpeedBump, Street},
    soil::Soil,
};

const CENTRE: Area = Area { low: (-190.0, -200.0), high: (190.0, 300.0) };
/// The quarter of the station.
const STATION: Area = Area { low: (-490.0, 0.0), high: (-190.0, 480.0) };
const POOLA: Area = Area { low: (-490.0, -480.0), high: (-190.0, 0.0) };
/// The cathedral, its schools and gardens.
const MISSION: Area = Area { low: (190.0, -480.0), high: (510.0, 60.0) };
/// The quarters with numbers.
const NUMBERED: Area = Area { low: (190.0, 60.0), high: (510.0, 480.0) };
const NORTH: Area = Area { low: (-190.0, -480.0), high: (190.0, -200.0) };
/// The low ground in the south.
const SOUTH: Area = Area { low: (-190.0, 300.0), high: (190.0, 480.0) };

/// The plateau, and the hill of the cathedral. The ground is level again before the edge of the map.
const HILLS: [Hill; 2] = [
    Hill { middle: (-317.0, -206.0), radius: 170.0, height: 12.0 },
    Hill { middle: (361.0, -302.0), radius: 145.0, height: 9.0 },
];

/// What people built at one spot each.
pub(super) const STANDING: [Standing; 12] = {
    use BuildingKind::{
        Cathedral, CoveredMarket, GoodsShed, LeleMonument, MarketGate, OldWagon, ParadeStand,
        RailwayStation, RoundChurch, TownHall,
    };
    const NORTH: Point = (0.0, -1.0);
    const SOUTH: Point = (0.0, 1.0);
    const WEST: Point = (-1.0, 0.0);
    [
        standing(RailwayStation, (-300.0, 364.5), NORTH),
        // Trucks brought the coffee to this side, and trains took it on the other one.
        standing(GoodsShed, (-271.0, 365.5), NORTH),
        standing(GoodsShed, (-329.0, 365.5), NORTH),
        standing(OldWagon, (-296.0, 395.0), SOUTH),
        standing(OldWagon, (-274.0, 395.0), SOUTH),
        // The gate, and the hall beside it.
        standing(MarketGate, (-91.0, 135.5), SOUTH),
        standing(CoveredMarket, (-67.5, 134.0), SOUTH),
        // On the corner, where every rider sees it.
        standing(LeleMonument, (-13.0, 34.0), NORTH),
        standing(ParadeStand, (62.0, 35.0), NORTH),
        // At the edge of the plateau, over the good road.
        standing(TownHall, (-315.0, -208.0), (0.65, -0.76)),
        // On the top of its hill, so that one sees the bell tower from far.
        standing(Cathedral, (361.7, -298.3), (0.1414, 0.99)),
        // The church of the quarters with numbers, beside their best street.
        standing(RoundChurch, (274.0, 225.0), WEST),
    ]
};

const fn standing(kind: BuildingKind, at: Point, towards: Point) -> Standing {
    Standing { kind, at, towards }
}
/// What people planted in rows.
pub(super) const FIELDS: [Field; 0] = [];

/// Where the national road meets the main street.
const LELE: Point = (0.0, 20.0);
/// The national road, from the coast to the high grassland.
const NATIONAL_ROAD: [Point; 13] = [
    (-640.0, 90.0),
    (-540.0, 90.0),
    (-420.0, 60.0),
    (-300.0, 50.0),
    (-150.0, 20.0),
    LELE,
    (120.0, 20.0),
    (150.0, 20.0),
    (250.0, 0.0),
    (320.0, -20.0),
    (450.0, -50.0),
    (540.0, -50.0),
    (640.0, -50.0),
];

pub(super) fn plan() -> Plan {
    let mut lanes = main_street();
    lanes.push(lane(&NATIONAL_ROAD, 0.85, Life::Avenue));
    lanes.extend(centre());
    lanes.extend(station());
    lanes.extend(poola());
    lanes.extend(mission());
    lanes.extend(numbered());
    lanes.extend(south());
    lanes.extend(BETWEEN.map(|points| lane(points, 0.15, Life::OldHomes)));
    let zones = zones();
    let [first, second, .., before, last] = NATIONAL_ROAD;
    let bump = |x| SpeedBump { kind: BumpKind::Laid, at: (x, LELE.1), is_across: true };
    Plan {
        open: ground_beside(&lanes, 30.0, &zones.map(|zone| zone.area)),
        zones: zones.to_vec(),
        // The central market.
        places: vec![Place { kind: PlaceKind::SmallMarket, at: (-80.0, 150.0) }],
        lit: vec![LELE, (0.0, 150.0), (-300.0, 50.0)],
        // Before the crossroads, on both sides.
        bumps: vec![bump(-40.0), bump(40.0)],
        gates: vec![
            Gate::new(first, second, Region::FirstRoad),
            Gate::new(last, before, Region::SecondRoad),
        ],
        lanes,
        kiosk: Some((16.0, 80.0)),
        workshop: Some((-16.0, -60.0)),
        hills: HILLS.to_vec(),
    }
}

/// The town stands on the black earth of the volcano. Rain washed it off the two hills, and water
/// stands in the south.
fn zones() -> [Zone; 7] {
    let zone = |area, layout, soil| Zone { area, layout, soil };
    [
        zone(CENTRE, Layout::Mixed, Soil::Volcanic),
        zone(STATION, Layout::Mixed, Soil::Volcanic),
        zone(POOLA, Layout::Winding, Soil::RedClay),
        zone(MISSION, Layout::Winding, Soil::RedClay),
        zone(NUMBERED, Layout::Grid, Soil::Volcanic),
        zone(NORTH, Layout::Winding, Soil::Volcanic),
        zone(SOUTH, Layout::Winding, Soil::ValleyClay),
    ]
}

/// Straight towards the mountain.
fn main_street() -> Vec<Vec<Street>> {
    let part = |from, to, quality, life| Street::new((0.0, from), (0.0, to), quality, life).main();
    vec![vec![
        part(440.0, 250.0, 0.4, Life::Homes),
        part(250.0, -130.0, 0.6, Life::Avenue),
        part(-130.0, -440.0, 0.45, Life::Homes),
    ]]
}

/// Between the market, the crossroads and the two hills.
fn centre() -> Vec<Vec<Street>> {
    vec![
        // Traders took this one, from the market to the quarter of the station.
        lane(&[(-300.0, 150.0), (-200.0, 158.0), (-140.0, 150.0), (0.0, 150.0)], 0.2, Life::Trade),
        lane(&[(120.0, 20.0), (130.0, 90.0), (120.0, 150.0)], 0.3, Life::Trade),
        lane(&[(-140.0, 150.0), (-128.0, 200.0), (-150.0, 242.0)], 0.15, Life::OldHomes),
        lane(&[(-150.0, 20.0), (-160.0, -60.0), (-100.0, -120.0)], 0.2, Life::OldHomes),
        lane(&[(120.0, 20.0), (110.0, -60.0), (100.0, -140.0)], 0.3, Life::Homes),
        lane(&[(0.0, -130.0), (100.0, -140.0), (190.0, -150.0)], 0.4, Life::Homes),
        lane(&[(100.0, -140.0), (112.0, -250.0), (100.0, -350.0)], 0.15, Life::OldHomes),
        lane(&[(0.0, -350.0), (100.0, -350.0), (200.0, -380.0)], 0.25, Life::Homes),
        lane(&[(0.0, -440.0), (100.0, -432.0), (200.0, -380.0)], 0.1, Life::OldHomes),
    ]
}

/// Around the station and its warehouses. The rails lay behind these, along `z` = 396.
fn station() -> Vec<Vec<Street>> {
    vec![
        lane(
            &[(-300.0, 50.0), (-300.0, 150.0), (-300.0, 250.0), (-300.0, 350.0)],
            0.5,
            Life::Homes,
        ),
        // Trucks wore it out while they loaded coffee.
        lane(&[(-450.0, 350.0), (-300.0, 350.0)], 0.3, Life::Trade),
        lane(&[(-300.0, 350.0), (-140.0, 350.0), (0.0, 350.0)], 0.3, Life::Homes),
        lane(&[(-420.0, 60.0), (-432.0, 150.0), (-420.0, 240.0)], 0.2, Life::OldHomes),
        lane(
            &[(-300.0, 250.0), (-420.0, 240.0), (-462.0, 290.0), (-450.0, 350.0)],
            0.2,
            Life::OldHomes,
        ),
        lane(&[(-300.0, 250.0), (-150.0, 242.0), (0.0, 250.0)], 0.3, Life::Homes),
        lane(
            &[(-450.0, 350.0), (-440.0, 412.0), (-300.0, 412.0), (-140.0, 412.0), (0.0, 400.0)],
            0.1,
            Life::Homes,
        ),
        lane(&[(-140.0, 350.0), (-140.0, 412.0)], 0.1, Life::OldHomes),
    ]
}

/// The good road climbs over the plateau, past the town hall. The others go down between its gardens.
fn poola() -> Vec<Vec<Street>> {
    vec![
        lane(&[(0.0, -130.0), (-100.0, -120.0), (-190.0, -160.0)], 0.7, Life::Homes),
        lane(
            &[(-190.0, -160.0), (-270.0, -190.0), (-340.0, -250.0), (-400.0, -330.0)],
            0.7,
            Life::Estate,
        ),
        lane(
            &[
                (-400.0, -330.0),
                (-370.0, -420.0),
                (-250.0, -430.0),
                (-120.0, -400.0),
                (0.0, -350.0),
            ],
            0.35,
            Life::Homes,
        ),
        lane(
            &[
                (-300.0, 50.0),
                (-330.0, -40.0),
                (-410.0, -100.0),
                (-450.0, -210.0),
                (-400.0, -330.0),
            ],
            0.3,
            Life::Homes,
        ),
        lane(
            &[(-190.0, -160.0), (-195.0, -225.0), (-200.0, -290.0), (-250.0, -430.0)],
            0.15,
            Life::OldHomes,
        ),
        lane(&[(-195.0, -225.0), (-90.0, -252.0), (0.0, -240.0)], 0.1, Life::OldHomes),
    ]
}

/// Up to the cathedral, and down again on its other side.
fn mission() -> Vec<Vec<Street>> {
    vec![
        lane(&[(150.0, 20.0), (170.0, -60.0), (190.0, -150.0)], 0.6, Life::Homes),
        lane(
            &[(190.0, -150.0), (270.0, -230.0), (330.0, -270.0), (400.0, -280.0)],
            0.6,
            Life::Homes,
        ),
        lane(
            &[(400.0, -280.0), (460.0, -200.0), (440.0, -120.0), (450.0, -50.0)],
            0.5,
            Life::Homes,
        ),
        lane(
            &[(400.0, -280.0), (420.0, -370.0), (320.0, -420.0), (200.0, -380.0)],
            0.2,
            Life::Homes,
        ),
        lane(&[(270.0, -230.0), (330.0, -130.0), (320.0, -20.0)], 0.2, Life::OldHomes),
    ]
}

/// Somebody planned these streets, and nobody ever finished their roads.
fn numbered() -> Vec<Vec<Street>> {
    vec![
        lane(&[(0.0, 150.0), (120.0, 150.0), (250.0, 150.0), (450.0, 150.0)], 0.4, Life::Homes),
        lane(&[(0.0, 250.0), (250.0, 250.0), (450.0, 250.0)], 0.2, Life::OldHomes),
        lane(&[(0.0, 350.0), (250.0, 350.0), (450.0, 350.0)], 0.2, Life::Homes),
        lane(&[(250.0, 430.0), (450.0, 430.0)], 0.1, Life::Homes),
        lane(&[(250.0, 0.0), (250.0, 150.0), (250.0, 430.0)], 0.5, Life::Homes),
        lane(
            &[(320.0, -20.0), (345.0, 60.0), (350.0, 150.0), (350.0, 430.0)],
            0.15,
            Life::OldHomes,
        ),
        lane(&[(450.0, -50.0), (438.0, 50.0), (450.0, 150.0), (450.0, 430.0)], 0.3, Life::Homes),
    ]
}

/// Crooked lanes on the low ground.
fn south() -> Vec<Vec<Street>> {
    vec![
        lane(&[(0.0, 400.0), (60.0, 408.0), (140.0, 440.0), (250.0, 430.0)], 0.1, Life::OldHomes),
        lane(&[(60.0, 408.0), (70.0, 380.0), (60.0, 350.0)], 0.1, Life::OldHomes),
    ]
}

/// The lanes between the large streets. With them, each block has houses on all its ground, and none in
/// the middle of nowhere.
const BETWEEN: [&[Point]; 27] = [
    // The centre. They stay clear of the kiosk and the workshop.
    &[(-300.0, 100.0), (-200.0, 96.0), (-100.0, 90.0), (0.0, 94.0)],
    &[(0.0, 108.0), (62.0, 104.0), (127.7, 104.0)],
    &[(0.0, -35.0), (-80.0, -30.0), (-156.9, -35.0)],
    &[(0.0, -70.0), (55.0, -64.0), (109.5, -64.0)],
    // The quarter of the station.
    &[(-300.0, 200.0), (-210.0, 204.0), (-128.0, 200.0), (0.0, 200.0)],
    &[(-300.0, 300.0), (-150.0, 296.0), (0.0, 300.0)],
    &[(-300.0, 150.0), (-370.0, 158.0), (-432.0, 150.0)],
    &[(-300.0, 300.0), (-380.0, 305.0), (-462.0, 290.0)],
    // The north.
    &[(0.0, -190.0), (55.0, -196.0), (106.0, -195.0)],
    &[(0.0, -300.0), (50.0, -294.0), (106.8, -293.0)],
    &[(0.0, -190.0), (-95.0, -186.0), (-192.0, -186.0)],
    &[(0.0, -300.0), (-100.0, -310.0), (-203.6, -300.0)],
    // Down from the plateau.
    &[(-340.0, -250.0), (-290.0, -320.0), (-225.0, -360.0)],
    &[(-270.0, -190.0), (-300.0, -120.0), (-365.0, -66.25)],
    &[(-160.0, -60.0), (-225.0, -85.0), (-300.0, -120.0)],
    &[(-225.0, -85.0), (-250.0, -20.0), (-240.0, 38.0)],
    // Around the hill of the cathedral.
    &[(270.0, -230.0), (250.0, -310.0), (260.0, -400.0)],
    &[(190.0, -150.0), (175.0, -230.0), (165.0, -300.0), (150.0, -365.0)],
    &[(330.0, -130.0), (390.0, -150.0), (440.0, -120.0)],
    &[(330.0, -270.0), (350.0, -210.0), (390.0, -150.0)],
    &[(170.0, -60.0), (240.0, -90.0), (326.4, -90.0)],
    // The quarters with numbers.
    &[(0.0, 200.0), (120.0, 204.0), (250.0, 200.0), (350.0, 196.0), (450.0, 200.0)],
    &[(0.0, 300.0), (130.0, 296.0), (250.0, 300.0), (450.0, 300.0)],
    &[(250.0, 75.0), (300.0, 70.0), (345.8, 75.0)],
    &[(347.8, 110.0), (395.0, 104.0), (444.5, 104.0)],
    &[(250.0, 390.0), (450.0, 390.0)],
    &[(70.0, 380.0), (160.0, 388.0), (250.0, 390.0)],
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{destination::Destinations, map::Map, relief::Relief};

    #[test]
    fn no_hill_leaves_a_step_at_the_edge_of_the_ground() {
        let map = Map::of(Region::MountainTown, 21);
        let relief = Relief::of(&map);
        for (from, to) in map.outline() {
            for step in 0..=20u8 {
                let share = f32::from(step) / 20.0;
                let at = |one: f32, other: f32| one + (other - one) * share;
                assert_eq!(relief.lifted(at(from.0, to.0), at(from.1, to.1)), 0.0);
            }
        }
    }

    #[test]
    fn a_ride_through_the_town_takes_more_than_a_minute() {
        // A careful driver rides about 10 metres each second.
        let map = Map::of(Region::MountainTown, 21);
        let metres = Destinations::of(&map).metres((-400.0, -330.0), (450.0, 430.0));
        assert!(metres > 900.0, "{metres} m from the plateau to the last quarter");
    }

    #[test]
    fn houses_stand_everywhere_in_the_town() {
        let map = Map::of(Region::MountainTown, 21);
        let buildings = map.buildings();
        // The edge of the map, the last rails and the garden of the mission stay green.
        let places = (-6_i8..=5).flat_map(|x| (-6_i8..=6).map(move |z| (x, z)));
        for (x, z) in places.map(|(x, z)| (f32::from(x) * 50.0, f32::from(z) * 50.0)) {
            let near = |far: f32| buildings.iter().any(|it| it.area.distance(x, z) < far);
            assert!(near(40.0), "nobody lives near {x}, {z}");
        }
    }

    #[test]
    fn two_ways_lead_to_every_quarter() {
        let map = Map::of(Region::MountainTown, 21);
        for zone in zones() {
            let is_inside = |(x, z): Point| zone.area.grown(-1.0).contains(x, z);
            let ways = map.streets.iter().filter(|it| is_inside(it.from) != is_inside(it.to));
            assert!(ways.count() >= 2, "{:?}", zone.area);
        }
    }
}
