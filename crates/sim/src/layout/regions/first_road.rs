//! The road between the large town and the mountain town: 4 km of bends between hills, through three
//! villages. People sell to the travellers there, and the road climbs over the hill of each one.
//! Between the villages it goes over two more hills, and past fields of coffee.

use super::{
    super::waters, Area, Field, Life, Plan, Point, Region, Standing, Street, Zone, ground_beside,
    lane,
};
use crate::{
    country::{Laid, Reach, great_river},
    map::{BuildingKind, Crop, Hill, Layout},
    region::{Gate, RoadVillage},
    soil::Soil,
    water::River,
};

/// From the large town, in the south-west, up to the mountain town.
const ROAD: [Point; 24] = [
    (-900.0, 810.0),
    (-740.0, 810.0),
    (-560.0, 750.0),
    (-380.0, 800.0),
    (-200.0, 740.0),
    (0.0, 790.0),
    (200.0, 730.0),
    (400.0, 780.0),
    (580.0, 720.0),
    (700.0, 580.0),
    (660.0, 400.0),
    (500.0, 300.0),
    (300.0, 330.0),
    (100.0, 270.0),
    (-100.0, 320.0),
    (-300.0, 250.0),
    (-440.0, 120.0),
    (-420.0, -60.0),
    (-280.0, -180.0),
    (-80.0, -160.0),
    (100.0, -230.0),
    (260.0, -350.0),
    (440.0, -390.0),
    (600.0, -390.0),
];

/// The way to the slope of the great mountain. It leaves the road above the third village.
const TO_THE_SLOPE: [Point; 3] = [ROAD[18], (-318.0, -208.0), (-360.0, -250.0)];

/// How much is left of the asphalt of the road.
const QUALITY: f32 = 0.8;

/// A village: its ground, which part of the road is its street, and its own lanes.
struct Village {
    area: Area,
    soil: Soil,
    /// The first and the last point of its street in [`ROAD`].
    street: (usize, usize),
    lanes: &'static [&'static [Point]],
}

/// The warm low ground, the place where the road turns back, and the last one before the mountains.
const VILLAGES: [Village; 3] = [
    Village {
        area: Area { low: (-590.0, 640.0), high: (-350.0, 900.0) },
        // As in the town: one map knows four kinds of earth, with those behind its gates.
        soil: Soil::RedClay,
        street: (2, 3),
        lanes: &[
            &[(-500.0, 766.7), (-485.0, 710.0), (-430.0, 675.0)],
            &[(-440.0, 783.3), (-460.0, 830.0), (-440.0, 875.0)],
        ],
    },
    Village {
        area: Area { low: (550.0, 380.0), high: (830.0, 740.0) },
        soil: Soil::RedClay,
        street: (8, 10),
        lanes: &[
            &[(700.0, 580.0), (760.0, 600.0), (790.0, 670.0)],
            &[(680.0, 490.0), (620.0, 510.0), (590.0, 580.0)],
        ],
    },
    Village {
        area: Area { low: (-570.0, -100.0), high: (-290.0, 160.0) },
        soil: Soil::RedClay,
        street: (16, 17),
        lanes: &[
            &[(-430.0, 30.0), (-490.0, 45.0), (-535.0, 100.0)],
            &[(-430.0, 30.0), (-370.0, 20.0), (-325.0, 70.0)],
        ],
    },
];

/// The names of the villages: a short stop near the large town, the place where the road turns back, and
/// the one where it forks.
pub(super) const NAMED: [RoadVillage; 3] = [
    RoadVillage { name: "Small Stop", area: VILLAGES[0].area },
    RoadVillage { name: "Demi-Tour", area: VILLAGES[1].area },
    RoadVillage { name: "Two Road", area: VILLAGES[2].area },
];

/// The hills between the villages. The ground is wider there, so that it is level at its edge.
const PASSES: [Area; 2] = [
    Area { low: (90.0, 620.0), high: (330.0, 860.0) },
    Area { low: (150.0, -460.0), high: (390.0, -220.0) },
];

/// More ground beside the third village, across from the way to the slope: its gate is near, so both maps
/// show all of it.
const FORK: Area = Area { low: (-290.0, -140.0), high: (-170.0, -60.0) };

/// One for each village and each pass.
const HILLS: [Hill; 5] = [
    Hill { middle: (-470.0, 770.0), radius: 118.0, height: 8.0 },
    Hill { middle: (690.0, 560.0), radius: 138.0, height: 10.0 },
    Hill { middle: (-430.0, 30.0), radius: 128.0, height: 9.0 },
    Hill { middle: (210.0, 740.0), radius: 118.0, height: 9.0 },
    Hill { middle: (270.0, -340.0), radius: 118.0, height: 9.0 },
];

/// The path that leaves the road for the village in the forest. It goes around the end of the lake, and
/// then straight to its gate for 200 m, so that the ground is the same on both maps there.
const PATH: [Point; 8] = [
    ROAD[5],
    (0.0, 850.0),
    (60.0, 872.0),
    (150.0, 876.0),
    (235.0, 880.0),
    (275.0, 893.0),
    (288.09, 918.0),
    (288.09, 1_123.15),
];

/// More ground around the lake and the river, so that a rider can go along the water: beside the lake, on
/// its north shore, west of the first village, and around the bridge.
const SHORES: [Area; 4] = [
    Area { low: (-690.0, 900.0), high: (90.0, 1_100.0) },
    Area { low: (-350.0, 820.0), high: (90.0, 900.0) },
    Area { low: (-690.0, 820.0), high: (-590.0, 900.0) },
    Area { low: (-890.0, 840.0), high: (-690.0, 960.0) },
];

/// The paths along the water, in the open: from the way to the forest along the north shore of the lake to the
/// first village, then to the end of the lake and down the river to the road. The forest hides the water from
/// the road.
const ALONG_THE_WATER: [&[Point]; 2] = [
    &[
        PATH[1],
        (-70.0, 893.0),
        (-150.0, 862.0),
        (-240.0, 848.0),
        (-310.0, 862.0),
        (-370.0, 905.0),
        (-440.0, 875.0),
    ],
    &[(-440.0, 875.0), (-510.0, 918.0), (-600.0, 950.0), (-680.0, 900.0), (-760.0, 810.0)],
];

/// The part of the great river that this map knows. It ends a little behind the borders to the large town
/// and to the village in the forest, where the river is theirs.
const WATER: Area = Area { low: (-1_045.0, 400.0), high: (200.0, 1_160.0) };
/// Half its width, its depth and the width of each bank, but for the lake: as in the large town.
const RIVER_IS: (f32, f32, f32) = (5.0, 3.2, 3.2);

/// From this half width on, the river is a lake.
const WIDE: f32 = 12.0;

/// The great river, and the brook of the large town that leaves it. The river fills a lake south of the
/// road, and goes under the road near the large town.
fn rivers() -> Vec<River> {
    let laid = Region::FirstRoad.laid();
    let is_here = |at: Point| {
        let (x, z) = laid.back(at);
        WATER.contains(x, z)
    };
    // The shore of the lake has large bays, so every second point is enough there.
    let is_needed = |(number, it): &(usize, Reach)| number % 2 == 0 || it.half_width < WIDE;
    let river = great_river().into_iter().enumerate().filter(is_needed).map(|(_, it)| it);
    let river = river.filter(|it| is_here(it.at));
    let river = River::along(river.map(|it| (it.at, it.half_width)), RIVER_IS);
    // They are as wide here as on the next map, because both draw them in the metres of the country.
    [river, waters::brook()].map(|it| it.laid(Laid::COUNTRY.seen_from(laid))).to_vec()
}

/// What people built at a spot of its own.
pub(super) const STANDING: [Standing; 1] =
    // It shows from far where the path to the village in the forest leaves the road.
    [Standing { kind: BuildingKind::KapokTree, at: (15.0, 806.0), towards: (-1.0, 0.0) }];

/// Where coffee grows, on both sides of the road: above the first village, on the long way up to the
/// third one, and behind it.
const COFFEE: [Area; 4] = [
    Area { low: (-172.0, 712.0), high: (-76.0, 808.0) },
    Area { low: (112.0, 236.0), high: (208.0, 340.0) },
    Area { low: (-200.0, 250.0), high: (-112.0, 354.0) },
    Area { low: (-256.0, -216.0), high: (-156.0, -130.0) },
];

/// Rows of coffee under banana plants, which give it shade. They come first, and the coffee leaves
/// room for them.
pub(super) const FIELDS: [Field; 2 * COFFEE.len()] = {
    let mut all =
        [const { Field { plant: Crop::Banana, area: COFFEE[0], apart: 17.0 } }; 2 * COFFEE.len()];
    let mut number = 0;
    while number < COFFEE.len() {
        let area = COFFEE[number];
        all[number] = Field { plant: Crop::Banana, area, apart: 17.0 };
        all[COFFEE.len() + number] = Field { plant: Crop::Coffee, area, apart: 3.4 };
        number += 1;
    }
    all
};

pub(super) fn plan() -> Plan {
    let mut road = lane(&ROAD, QUALITY, Life::OpenRoad);
    for Village { street: (first, last), .. } in &VILLAGES {
        // Between two points lies one part of the road.
        for part in &mut road[*first..*last] {
            part.life = Life::Trade;
        }
    }
    let mut lanes = vec![road, lane(&TO_THE_SLOPE, QUALITY, Life::OpenRoad)];
    let own = VILLAGES.iter().flat_map(|village| village.lanes);
    lanes.extend(own.map(|points| lane(points, 0.15, Life::OldHomes)));
    let path = |points: &[Point]| {
        let parts = points.windows(2);
        parts.map(|ends| Street::new(ends[0], ends[1], 0.35, Life::Forest).path()).collect()
    };
    lanes.push(path(&PATH));
    lanes.extend(ALONG_THE_WATER.map(path));

    let wide: Vec<Area> =
        VILLAGES.iter().map(|it| it.area).chain(PASSES).chain([FORK]).chain(SHORES).collect();
    let mut open = ground_beside(&lanes, super::BESIDE_A_ROAD, &wide);
    open.extend(PASSES);
    open.push(FORK);
    open.extend(SHORES);
    let [first, second, .., before, last] = ROAD;
    Plan {
        zones: VILLAGES
            .map(|Village { area, soil, .. }| Zone { area, layout: Layout::Winding, soil })
            .to_vec(),
        open,
        places: Vec::new(),
        lanes,
        lit: Vec::new(),
        bumps: Vec::new(),
        gates: vec![
            Gate::new(first, second, Region::LargeTown),
            Gate::new(last, before, Region::MountainTown),
            Gate::new(PATH[7], PATH[6], Region::ForestVillage),
            Gate::new(TO_THE_SLOPE[2], TO_THE_SLOPE[1], Region::SlopeTown),
        ],
        kiosk: None,
        workshop: None,
        hills: HILLS.to_vec(),
        land: None,
        rivers: rivers(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        map::{Map, Object, ObjectKind},
        relief::Relief,
        townsfolk::{HauntKind, Haunts},
    };

    #[test]
    fn no_hill_leaves_a_step_at_the_edge_of_the_ground() {
        let map = Map::of(Region::FirstRoad, 21);
        let relief = Relief::of(&map);
        for (from, to) in map.outline() {
            for step in 0..=20u8 {
                let share = f32::from(step) / 20.0;
                let at = |one: f32, other: f32| one + (other - one) * share;
                let lifted = relief.lifted(at(from.0, to.0), at(from.1, to.1));
                assert_eq!(lifted, 0.0, "at {}, {}", at(from.0, to.0), at(from.1, to.1));
            }
        }
    }

    #[test]
    fn the_road_climbs_over_every_hill() {
        let map = Map::of(Region::FirstRoad, 21);
        for hill in &map.hills {
            let near = |street: &&crate::map::Street| {
                let place = street.locate(hill.middle.0, hill.middle.1);
                street.lane == 0
                    && place.across.abs() < 25.0
                    && (0.0..street.length()).contains(&place.along)
            };
            assert!(map.streets.iter().any(|street| near(&street)), "{hill:?}");
        }
    }

    #[test]
    fn coffee_grows_on_both_sides_of_the_road_and_people_pick_it() {
        let map = Map::of(Region::FirstRoad, 21);
        let objects = map.objects();
        for area in COFFEE {
            let is_coffee = |it: &&Object| {
                it.kind == ObjectKind::Crop(Crop::Coffee) && area.contains(it.at.0, it.at.1)
            };
            let across = |at: Point| {
                let beside = map.streets.iter().filter_map(|street| {
                    let place = street.locate(at.0, at.1);
                    (0.0..street.length()).contains(&place.along).then_some(place.across)
                });
                beside.min_by(|one, other| one.abs().total_cmp(&other.abs()))
            };
            let sides: Vec<bool> = objects
                .iter()
                .filter(is_coffee)
                .filter_map(|it| across(it.at).map(|across| across > 0.0))
                .collect();
            let right = sides.iter().filter(|it| **it).count();
            assert!(right > 120 && sides.len() - right > 120, "{right} of {}", sides.len());
        }
        let haunts = Haunts::of(&map);
        let pickers = haunts.all().iter().filter(|it| it.kind == HauntKind::Field).count();
        assert!((12..90).contains(&pickers), "{pickers}");
    }

    #[test]
    fn people_live_in_each_village() {
        let map = Map::of(Region::FirstRoad, 21);
        for Village { area, .. } in &VILLAGES {
            let is_inside = |(x, z): Point| area.contains(x, z);
            let houses = map.buildings().iter().filter(|it| is_inside(it.area.middle())).count();
            assert!(houses >= 15, "{houses} houses in {area:?}");
        }
    }
}
