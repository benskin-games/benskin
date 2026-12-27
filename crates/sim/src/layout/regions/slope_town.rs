//! The town on the slope, Buea: black earth, cool air, and one long street that climbs towards the
//! highest mountain of all.
//!
//! It takes the spirit of the real town and is no copy of it. Buses, students and the stadium fill the
//! low end. The market lies half way up, with the gardens of the old administration above it on the
//! left. At the top, old houses stand close together under the forest.
//!
//! The foot of the mountain lifts the whole town, and three brooks cut ravines into it. Its large roads
//! follow the real ones, turned so that the mountain is in the north. The small ones between them
//! either follow the slope and stay level, or climb it. `docs/how-to/draw-a-town.md` says how such a
//! town is drawn.

use std::sync::LazyLock;

use super::{Area, Field, Gate, Plan, Point, Region, Standing, Zone, ground_beside};
use crate::{
    layout::drawn,
    map::{self, BuildingKind, BumpKind, Crop, Land, Layout, Place, PlaceKind, SpeedBump, Street},
    soil::Soil,
};

/// The foot of the mountain, which lifts the whole town, and the ravines in it.
const LAND: &str = include_str!("../../../../../data/relief/slope-town.toml");
static GROUND: LazyLock<Option<Land>> = LazyLock::new(|| Land::drawn(LAND).ok());

/// What `scripts/town/export.py` wrote for `scripts/town/buea.py`.
const STREETS: &str = include_str!("../../../../../data/towns/slope-town.toml");

/// The road down to the other towns, from outside.
const GATE: [Point; 2] = [(170.0, 780.0), (145.0, 747.5)];

/// The quarters: their ground, and whether somebody planned them.
const ZONES: [(Area, Layout); 11] = {
    const fn area(low: Point, high: Point) -> Area {
        Area { low, high }
    }
    use Layout::{Mixed, Winding};
    [
        // The centre, on both sides of the main street.
        (area((-190.0, -160.0), (230.0, 160.0)), Mixed),
        // Shops and traders below it.
        (area((-190.0, 160.0), (230.0, 400.0)), Mixed),
        // Students, bars and buses.
        (area((-250.0, 400.0), (170.0, 620.0)), Mixed),
        // The stadium, and the rooms around it.
        (area((170.0, 400.0), (410.0, 580.0)), Mixed),
        // The schools.
        (area((-410.0, 160.0), (-190.0, 400.0)), Winding),
        // The university.
        (area((-490.0, -160.0), (-190.0, 160.0)), Mixed),
        // The gardens of the old administration.
        (area((-410.0, -460.0), (-10.0, -160.0)), Winding),
        // Under the forest: the oldest houses, and those that climb after them.
        (area((-490.0, -640.0), (-10.0, -460.0)), Winding),
        (area((-10.0, -520.0), (270.0, -160.0)), Winding),
        // Younger lava, and the last quarter before the tea.
        (area((230.0, -160.0), (510.0, 280.0)), Winding),
        // The fields of tea, below the last road on the mountain.
        (area((510.0, -280.0), (610.0, -140.0)), Winding),
    ]
};

/// The lane of the market: where its straight part begins, and its direction.
const MARKET: Point = (31.7, 85.9);
const ALONG_THE_MARKET: Point = (0.992, -0.127);

/// Beside the lane of the market, this far along it, on this side of it.
const fn at_the_market(along: f32, side: f32) -> Point {
    let (x, z) = ALONG_THE_MARKET;
    (MARKET.0 + along * x - side * z, MARKET.1 + along * z + side * x)
}

/// The roofs of the market on both sides of its lane, the town hall above the gardens, and the runner
/// where the main street ends. He climbs like the road.
pub(super) const STANDING: [Standing; 10] = {
    use BuildingKind::{MarketShed, RunnerStatue, TownHall};
    let mut all = [Standing { kind: TownHall, at: (-255.0, -428.0), towards: (1.0, 0.0) }; 10];
    all[9] = Standing { kind: RunnerStatue, at: (14.0, -212.0), towards: (-1.0, 0.0) };
    let mut number = 0;
    while number < 8 {
        let side = if number % 2 == 0 { 1.0 } else { -1.0 };
        let at = at_the_market(27.0 + 31.0 * (number / 2) as f32, 12.6 * side);
        let towards = (side * ALONG_THE_MARKET.1, -side * ALONG_THE_MARKET.0);
        all[number] = Standing { kind: MarketShed, at, towards };
        number += 1;
    }
    all
};

/// Bananas on both sides of the road into the town, and tea high above it.
pub(super) const FIELDS: [Field; 3] = [
    Field {
        plant: Crop::Tea,
        area: Area { low: (513.0, -262.0), high: (605.0, -145.0) },
        apart: 4.2,
    },
    Field {
        plant: Crop::Banana,
        area: Area { low: (76.0, 672.0), high: (108.0, 728.0) },
        apart: 7.0,
    },
    Field {
        plant: Crop::Banana,
        area: Area { low: (166.0, 668.0), high: (194.0, 716.0) },
        apart: 7.0,
    },
];

/// The streets, lane by lane. A test checks that the file is valid.
fn lanes() -> Vec<Vec<Street>> {
    drawn::town(STREETS).map(|town| town.lanes).unwrap_or_default()
}

pub(super) fn plan() -> Plan {
    let lanes = lanes();
    let areas = ZONES.map(|(area, _)| area);
    let zone = |(area, layout)| Zone { area, layout, soil: Soil::BlackEarth };
    Plan {
        open: ground_beside(&lanes, 40.0, &areas),
        zones: ZONES.map(zone).to_vec(),
        places: vec![
            Place { kind: PlaceKind::Market, at: at_the_market(72.0, 0.0) },
            Place { kind: PlaceKind::BusStation, at: (84.8, 624.7) },
            Place { kind: PlaceKind::Stadium, at: (186.0, 520.0) },
        ],
        lit: vec![(0.0, 90.0), (0.0, -160.0), (0.0, 140.0), (128.0, 350.0), (150.0, 650.0)],
        // Whoever comes down has to brake.
        bumps: [115.0, -60.0, -180.0]
            .map(|z| SpeedBump { kind: BumpKind::Laid, at: (0.0, z), ahead: (0.0, 1.0) })
            .to_vec(),
        gates: vec![Gate::new(GATE[0], GATE[1], Region::FirstRoad)],
        lanes,
        kiosk: Some((16.0, 5.0)),
        workshop: Some((-16.0, -118.0)),
        hills: Vec::new(),
        land: GROUND.clone(),
        rivers: map::brooks(LAND).unwrap_or_default(),
    }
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
    fn the_file_of_the_streets_is_valid() {
        assert!(drawn::town(STREETS).is_ok_and(|town| town.lanes.len() > 200));
    }

    #[test]
    fn the_long_street_climbs_from_the_gate_to_the_old_town() {
        let (map, relief) = town();
        let up = |(x, z): Point| relief.lifted(x, z);
        // Its corners, from the lowest to the highest.
        let corners =
            [GATE[0], (186.0, 520.0), (128.0, 350.0), (0.0, 140.0), (0.0, -220.0), (30.0, -560.0)];
        assert!(corners.iter().all(|&at| map.streets.iter().any(|street| street.passes(at))));
        assert!(corners.windows(2).all(|two| up(two[1]) > up(two[0]) + 2.0));
        let climb = up(corners[5]) - up(corners[0]);
        assert!((60.0..90.0).contains(&climb), "{climb} m");
    }

    #[test]
    fn some_streets_stay_level_and_others_climb() {
        let (map, relief) = town();
        let steep = |street: &&Street| {
            let climb = relief.lifted(street.from.0, street.from.1)
                - relief.lifted(street.to.0, street.to.1);
            climb.abs() / street.length()
        };
        let share = |is: fn(f32) -> bool| {
            let all: f32 = map.streets.iter().map(Street::length).sum();
            let some = map.streets.iter().filter(|street| is(steep(street)));
            some.map(Street::length).sum::<f32>() / all
        };
        assert!(share(|it| it < 0.02) > 0.2 && share(|it| it > 0.04) > 0.2);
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
            [(150.0, 650.0), (-300.0, -200.0), (0.0, 0.0), (440.0, -372.0)].map(is_black)
                == [true; 4]
        );
    }

    #[test]
    fn a_ride_from_the_gate_to_the_last_houses_takes_more_than_two_minutes() {
        // A careful driver rides about 10 metres each second.
        let (map, _) = town();
        let metres = Destinations::of(&map).metres(GATE[0], (-320.0, -626.0));
        assert!(metres > 1_200.0, "{metres} m");
    }
}
