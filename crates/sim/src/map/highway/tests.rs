use crate::{
    map::{Map, Street, street::apart},
    region::Region,
    relief::Relief,
};

const SEED: u32 = 21;
/// A little more than the fastest bike without its turbo, in metres per second.
const FAST: f32 = 37.0;
/// Half the distance between the two wheels, about, in metres.
const HALF_A_BIKE: f32 = 0.7;
/// Around a bridge, the road goes down to the bank and up again onto the deck, in metres.
const AROUND_A_BRIDGE: f32 = 35.0;
/// Where riders ride, from the middle of the road to its edge, in metres.
const LINES: [f32; 5] = [-3.0, -1.6, 0.0, 1.6, 3.0];

fn highways(map: &Map) -> impl Iterator<Item = &Street> {
    map.streets.iter().filter(|street| street.highway)
}

/// Places every half metre along this street, on this line.
fn along(street: &Street, line: f32) -> impl Iterator<Item = (f32, f32)> {
    let steps = (2.0 * street.length()) as u16;
    (0..=steps).map(move |step| street.point(f32::from(step) / 2.0, line))
}

#[test]
fn a_highway_joins_all_towns_and_the_way_into_the_forest_stays_a_path() {
    let long = |region| {
        let map = Map::of(region, SEED);
        highways(&map).map(Street::length).sum::<f32>()
    };
    assert!(long(Region::FirstRoad) > 4_400.0 && long(Region::SecondRoad) > 4_000.0);
    for region in Region::ALL {
        let map = Map::of(region, SEED);
        for gate in &map.gates {
            let is_joined = highways(&map).any(|it| it.from == gate.at || it.to == gate.at);
            let is_a_path = region == Region::ForestVillage || gate.to == Region::ForestVillage;
            assert_eq!(is_joined, !is_a_path, "{region:?} to {:?}", gate.to);
        }
    }
}

#[test]
fn no_hole_is_in_a_highway() {
    for region in Region::ALL {
        let mut map = Map::of(region, SEED);
        for seed in SEED..SEED + 4 {
            map.seed = seed;
            for pit in map.pits(&[]) {
                let is_on = |street: &Street| {
                    let place = street.locate(pit.at.0, pit.at.1);
                    place.across.abs().max(place.beyond) < street.half_width
                };
                assert!(!highways(&map).any(is_on), "{region:?}, seed {seed}: {pit:?}");
            }
        }
    }
}

#[test]
fn asphalt_covers_a_highway_from_side_to_side() {
    for region in Region::ALL {
        let map = Map::of(region, SEED);
        let relief = Relief::of(&map);
        for (x, z) in highways(&map).flat_map(|it| LINES.map(|line| along(it, line))).flatten() {
            assert!(relief.cover(x, z).asphalt > 0.0, "{region:?} at {x}, {z}");
        }
    }
}

#[test]
fn a_bike_at_top_speed_keeps_its_wheels_on_a_highway() {
    for region in Region::ALL {
        let map = Map::of(region, SEED);
        let relief = Relief::of(&map);
        for street in highways(&map) {
            for line in LINES {
                for step in 4..(2.0 * street.length()) as u16 - 4 {
                    let at = f32::from(step) / 2.0;
                    let height = |ahead: f32| {
                        let (x, z) = street.point(at + ahead, line);
                        relief.height(x, z)
                    };
                    let bend = height(HALF_A_BIKE) + height(-HALF_A_BIKE) - 2.0 * height(0.0);
                    let falls = -bend / HALF_A_BIKE.powi(2) * FAST.powi(2);
                    let place = street.point(at, line);
                    if map.waters.bridges.iter().any(|it| apart(it.at, place) < AROUND_A_BRIDGE) {
                        continue;
                    }
                    assert!(falls < 9.81, "{region:?}: the ground falls {falls} m/s² at {place:?}");
                }
            }
        }
    }
}
