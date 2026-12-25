//! The town on the slope, Buea: black earth, cool air, and one long street that climbs straight
//! towards the highest mountain of all.
//!
//! It takes the spirit of the real town and is no copy of it. Students and buses fill the low end.
//! The market lies half way up, with the gardens of the old administration on its left. At the top,
//! old houses stand close together under the forest, and the last streets end at the mountain.
//!
//! One hill, far larger than the map, lifts the whole town. Streets either follow the slope and stay
//! level, or climb it. So this file draws them on a level sheet, and [`on_the_slope`] bends it.

use super::{Area, Field, Gate, Plan, Point, Region, Standing, Zone, ground_beside, lane};
use crate::{
    map::{BuildingKind, BumpKind, Crop, Hill, Layout, Life, Place, PlaceKind, SpeedBump, Street},
    soil::Soil,
};

/// The foot of the mountain. The town lies on its lower half, and its top is behind the last house.
const SLOPE: Hill = Hill { middle: (0.0, -1_250.0), radius: 2_000.0, height: 100.0 };

/// Students, bars and buses.
const LOW: Area = Area { low: (-190.0, 160.0), high: (190.0, 580.0) };
const MIDDLE: Area = Area { low: (-190.0, -200.0), high: (190.0, 160.0) };
/// The oldest quarter, right under the forest.
const HIGH: Area = Area { low: (-190.0, -640.0), high: (190.0, -200.0) };
/// Villas and gardens above, the rooms of students below.
const GARDENS: Area = Area { low: (-450.0, -640.0), high: (-190.0, 160.0) };
const STUDENTS: Area = Area { low: (-450.0, 160.0), high: (-190.0, 580.0) };
/// Older lava, which turned brown. People grow food between their houses.
const EAST: Area = Area { low: (190.0, -640.0), high: (450.0, 580.0) };

/// The road down to the other towns.
const GATE: [Point; 2] = [(170.0, 780.0), (60.0, 700.0)];

const WEST: (f32, f32) = (-1.0, 0.0);
const TO_THE_EAST: (f32, f32) = (1.0, 0.0);
/// Where the roofs of the market stand along its lane.
const ROOFS: [f32; 4] = [68.0, 37.0, 6.0, -25.0];
/// The lane of the market, along the slope upwards.
const MARKET: f32 = 62.0;

/// The roofs of the market on both sides of its lane, and the high houses of the students.
pub(super) const STANDING: [Standing; 11] = {
    use BuildingKind::{MarketShed, TallBuilding};
    let mut all = [Standing { kind: TallBuilding, at: (17.0, 352.0), towards: WEST }; 11];
    let mut number = 0;
    while number < 2 * ROOFS.len() {
        let towards = if number % 2 == 0 { TO_THE_EAST } else { WEST };
        let at = (MARKET - 12.2 * towards.0, ROOFS[number / 2]);
        all[number] = Standing { kind: MarketShed, at, towards };
        number += 1;
    }
    all[9] = Standing { kind: TallBuilding, at: (-17.0, 262.0), towards: TO_THE_EAST };
    all[10] = Standing { kind: TallBuilding, at: (-17.0, 452.0), towards: TO_THE_EAST };
    all
};

/// Bananas on both sides of the road into the town.
pub(super) const FIELDS: [Field; 2] = [
    Field {
        plant: Crop::Banana,
        area: Area { low: (-30.0, 640.0), high: (0.0, 700.0) },
        apart: 7.0,
    },
    Field {
        plant: Crop::Banana,
        area: Area { low: (66.0, 624.0), high: (110.0, 680.0) },
        apart: 7.0,
    },
];

/// A place of the level sheet on the slope: whoever goes to the side there neither climbs nor falls.
/// No corner is exactly where a ruler would put it, except on the main street.
fn on_the_slope((x, z): Point) -> Point {
    if x == 0.0 {
        return (x, z);
    }
    // A few metres off, always the same ones for the same place.
    let off = |by: i32, most: i32| {
        ((x as i32 * by + z as i32 * 13).rem_euclid(2 * most + 1) - most) as f32
    };
    let far = z - SLOPE.middle.1;
    let bent = z - far + (far * far - x * x).sqrt();
    if x == MARKET { (x, bent) } else { (x + off(7, 6), bent + off(11, 9)) }
}

fn on_a_sheet(points: &[Point], quality: f32, life: Life) -> Vec<Street> {
    let points: Vec<_> = points.iter().copied().map(on_the_slope).collect();
    lane(&points, quality, life)
}

/// The places along `x` where a level street has a corner, so that those who climb can meet it.
const CORNERS: [f32; 13] =
    [-400.0, -330.0, -260.0, -190.0, -125.0, -62.0, 0.0, 62.0, 125.0, 190.0, 260.0, 330.0, 400.0];

/// The streets that stay level: how far from the mountain, from where to where, how good, and who
/// lives there.
const LEVEL: [(f32, f32, f32, f32, Life); 22] = [
    (500.0, -330.0, 0.0, 0.5, Life::Homes),
    (500.0, 0.0, 330.0, 0.35, Life::Homes),
    (400.0, -400.0, 0.0, 0.3, Life::OldHomes),
    (400.0, 0.0, 400.0, 0.3, Life::Homes),
    (300.0, -400.0, 0.0, 0.6, Life::Avenue),
    (300.0, 0.0, 330.0, 0.25, Life::OldHomes),
    (200.0, -330.0, 0.0, 0.3, Life::Homes),
    (200.0, 0.0, 400.0, 0.4, Life::Homes),
    (90.0, -400.0, 0.0, 0.7, Life::Homes),
    (90.0, 0.0, 400.0, 0.3, Life::Trade),
    (-45.0, -330.0, 0.0, 0.3, Life::OldHomes),
    (-45.0, 0.0, 330.0, 0.2, Life::Trade),
    (-140.0, -400.0, 0.0, 0.75, Life::Estate),
    (-140.0, 0.0, 400.0, 0.3, Life::Homes),
    (-240.0, -400.0, 0.0, 0.3, Life::OldHomes),
    (-240.0, 0.0, 330.0, 0.2, Life::OldHomes),
    (-340.0, -330.0, 0.0, 0.6, Life::Estate),
    (-340.0, 0.0, 400.0, 0.25, Life::OldHomes),
    (-440.0, -400.0, 0.0, 0.2, Life::OldHomes),
    (-440.0, 0.0, 330.0, 0.15, Life::OldHomes),
    (-530.0, -260.0, 0.0, 0.2, Life::OldHomes),
    (-530.0, 0.0, 260.0, 0.1, Life::OldHomes),
];

pub(super) fn plan() -> Plan {
    let mut lanes = main_street();
    lanes.extend(level_streets());
    lanes.extend(climbing_streets());
    // Down to the bend, and out.
    lanes.push(lane(&[(0.0, 580.0), (15.0, 640.0), GATE[1], GATE[0]], 0.85, Life::OpenRoad));
    let zone = |area, layout, soil| Zone { area, layout, soil };
    let zones = vec![
        zone(LOW, Layout::Mixed, Soil::BlackEarth),
        zone(MIDDLE, Layout::Mixed, Soil::BlackEarth),
        zone(HIGH, Layout::Winding, Soil::BlackEarth),
        zone(GARDENS, Layout::Winding, Soil::BlackEarth),
        zone(STUDENTS, Layout::Mixed, Soil::BlackEarth),
        zone(EAST, Layout::Winding, Soil::Volcanic),
    ];
    let areas: Vec<_> = zones.iter().map(|zone| zone.area).collect();
    Plan {
        open: ground_beside(&lanes, 40.0, &areas),
        zones,
        places: vec![
            Place { kind: PlaceKind::Market, at: (MARKET, 20.0) },
            Place { kind: PlaceKind::BusStation, at: (0.0, 500.0) },
        ],
        lit: vec![(0.0, 500.0), (0.0, 300.0), (0.0, 90.0), (0.0, -140.0), (0.0, -340.0)],
        // Whoever comes down has to brake.
        bumps: [330.0, 60.0, -110.0]
            .map(|z| SpeedBump { kind: BumpKind::Laid, at: (0.0, z), is_across: false })
            .to_vec(),
        gates: vec![Gate::new(GATE[0], GATE[1], Region::FirstRoad)],
        lanes,
        kiosk: Some((16.0, 150.0)),
        workshop: Some((-16.0, -80.0)),
        hills: vec![SLOPE],
    }
}

/// Straight up, towards the mountain.
fn main_street() -> Vec<Vec<Street>> {
    let part = |from, to, quality, life| Street::new((0.0, from), (0.0, to), quality, life).main();
    vec![vec![
        part(580.0, 440.0, 0.85, Life::Avenue),
        part(440.0, 200.0, 0.85, Life::Trade),
        part(200.0, -240.0, 0.85, Life::Avenue),
        part(-240.0, -620.0, 0.7, Life::Homes),
    ]]
}

fn level_streets() -> Vec<Vec<Street>> {
    LEVEL
        .iter()
        .map(|&(z, from, to, quality, life)| {
            let corners = CORNERS.into_iter().filter(|x| (from..=to).contains(x));
            let points: Vec<_> = corners.map(|x| (x, z)).collect();
            on_a_sheet(&points, quality, life)
        })
        .collect()
}

/// The streets that climb. None but the good road in the west goes all the way, so a stranger has to
/// look for the next one.
fn climbing_streets() -> Vec<Vec<Street>> {
    let streets: [(&[Point], f32, Life); 23] = [
        // The good road past the gardens, for who does not want the bumps of the main street.
        (
            &[
                (-260.0, 500.0),
                (-260.0, 400.0),
                (-260.0, 300.0),
                (-260.0, 200.0),
                (-260.0, 90.0),
                (-260.0, -45.0),
                (-260.0, -140.0),
                (-260.0, -240.0),
                (-260.0, -340.0),
                (-260.0, -440.0),
                (-260.0, -530.0),
            ],
            0.65,
            Life::Homes,
        ),
        // Students.
        (&[(-125.0, 500.0), (-125.0, 400.0), (-125.0, 300.0)], 0.2, Life::OldHomes),
        (&[(-62.0, 400.0), (-62.0, 300.0), (-62.0, 200.0)], 0.1, Life::Trade),
        (&[(-190.0, 500.0), (-190.0, 400.0), (-190.0, 300.0)], 0.15, Life::NewHomes),
        (&[(-190.0, 300.0), (-190.0, 200.0), (-190.0, 90.0)], 0.2, Life::OldHomes),
        (
            &[(-330.0, 500.0), (-330.0, 400.0), (-330.0, 300.0), (-330.0, 200.0)],
            0.2,
            Life::NewHomes,
        ),
        (&[(-400.0, 400.0), (-400.0, 300.0), (-400.0, 90.0)], 0.2, Life::NewHomes),
        (&[(62.0, 500.0), (62.0, 400.0), (62.0, 300.0)], 0.1, Life::OldHomes),
        (&[(125.0, 500.0), (125.0, 400.0), (125.0, 300.0), (125.0, 200.0)], 0.2, Life::OldHomes),
        // The market, and behind it.
        (&[(MARKET, 200.0), (MARKET, 90.0), (MARKET, -45.0)], 0.1, Life::Trade),
        (&[(125.0, 90.0), (125.0, -45.0), (125.0, -140.0)], 0.15, Life::OldHomes),
        (&[(-125.0, 200.0), (-125.0, 90.0), (-125.0, -45.0)], 0.15, Life::OldHomes),
        (&[(-62.0, 90.0), (-62.0, -45.0), (-62.0, -140.0)], 0.1, Life::OldHomes),
        // The east.
        (
            &[(190.0, 500.0), (190.0, 400.0), (190.0, 300.0), (190.0, 200.0), (190.0, 90.0)],
            0.35,
            Life::Homes,
        ),
        (
            &[
                (260.0, 200.0),
                (260.0, 90.0),
                (260.0, -45.0),
                (260.0, -140.0),
                (260.0, -240.0),
                (260.0, -340.0),
                (260.0, -440.0),
                (260.0, -530.0),
            ],
            0.35,
            Life::Homes,
        ),
        (&[(330.0, 500.0), (330.0, 400.0), (330.0, 300.0), (330.0, 200.0)], 0.1, Life::NewHomes),
        (&[(400.0, 400.0), (400.0, 200.0), (400.0, 90.0), (400.0, -140.0)], 0.1, Life::NewHomes),
        (&[(400.0, -140.0), (330.0, -240.0), (400.0, -340.0)], 0.1, Life::Quiet),
        // The old quarter.
        (&[(62.0, -140.0), (62.0, -240.0), (62.0, -340.0), (62.0, -440.0)], 0.1, Life::OldHomes),
        (
            &[(125.0, -240.0), (125.0, -340.0), (190.0, -440.0), (190.0, -530.0)],
            0.1,
            Life::OldHomes,
        ),
        (
            &[(-125.0, -140.0), (-125.0, -240.0), (-125.0, -340.0), (-125.0, -440.0)],
            0.15,
            Life::OldHomes,
        ),
        (
            &[(-62.0, -240.0), (-62.0, -340.0), (-62.0, -440.0), (-62.0, -530.0)],
            0.1,
            Life::OldHomes,
        ),
        // Between the gardens.
        (
            &[(-400.0, -140.0), (-400.0, -240.0), (-330.0, -340.0), (-400.0, -440.0)],
            0.6,
            Life::Estate,
        ),
    ];
    streets.map(|(points, quality, life)| on_a_sheet(points, quality, life)).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{destination::Destinations, map::Map, relief::Relief};

    fn town() -> (Map, Relief) {
        let map = Map::of(Region::SlopeTown, 21);
        let relief = Relief::of(&map);
        (map, relief)
    }

    #[test]
    fn the_main_street_climbs_all_the_way_to_the_mountain() {
        let (_, relief) = town();
        let up = |z: i16| relief.lifted(0.0, f32::from(z));
        assert!((-61..57).all(|step| up(step * 10) > up(step * 10 + 10)));
        let climb = up(-620) - up(580);
        assert!((60.0..90.0).contains(&climb), "{climb} m");
    }

    #[test]
    fn a_level_street_hardly_climbs() {
        let (_, relief) = town();
        for (from, to) in level_streets().iter().flatten().map(|street| (street.from, street.to)) {
            let climb = relief.lifted(from.0, from.1) - relief.lifted(to.0, to.1);
            let length = (from.0 - to.0).hypot(from.1 - to.1);
            assert!(climb.abs() < 0.03 * length, "{climb} m from {from:?} to {to:?}");
        }
    }

    #[test]
    fn the_earth_of_the_town_is_black() {
        let (map, _) = town();
        let is_black = |(x, z)| {
            let soils = map.soils();
            let at = soils.kinds().iter().position(|it| *it == Soil::BlackEarth).unwrap();
            soils.shares(x, z)[at] > 0.99
        };
        assert!(
            [(0.0, 500.0), (-300.0, -200.0), (0.0, 0.0), (60.0, -400.0)].map(is_black) == [true; 4]
        );
    }

    #[test]
    fn a_ride_from_the_gate_to_the_last_houses_takes_more_than_two_minutes() {
        // A careful driver rides about 10 metres each second.
        let (map, _) = town();
        let metres = Destinations::of(&map).metres(GATE[0], on_the_slope((-260.0, -530.0)));
        assert!(metres > 1_200.0, "{metres} m");
    }
}
