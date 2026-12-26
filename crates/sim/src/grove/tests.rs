use super::*;
use crate::{
    destination::Destinations, map::Object, region::Region, spots::Places, waiting::WaitingPlaces,
    water::LEVEL,
};

/// The part of the map around a street.
fn around(street: &Street) -> Area {
    let (from, to) = (street.point(0.0, 0.0), street.point(street.length(), 0.0));
    line(from, to).grown(20.0)
}

/// Every tree and every low plant of a map, asked for part by part as the game does.
fn all(map: &Map) -> (Vec<Plant>, Vec<Plant>) {
    let groves = Groves::of(map);
    let (mut trees, mut low) = (Vec::new(), Vec::new());
    for row in -25..25i16 {
        for column in -25..25i16 {
            let middle = (f32::from(column) * 100.0, f32::from(row) * 100.0);
            let area = Area::around(middle, (50.0, 50.0));
            trees.extend(groves.trees(&area));
            low.extend(groves.low_plants(&area));
        }
    }
    (trees, low)
}

#[test]
fn a_town_and_a_road_have_thousands_of_trees() {
    for (region, least) in
        [(Region::LargeTown, 30_000), (Region::FirstRoad, 5_000), (Region::SecondRoad, 5_000)]
    {
        let (trees, low) = all(&Map::of(region, 21));
        println!("{region:?}: {} trees and {} low plants", trees.len(), low.len());
        assert!(trees.len() > least, "{region:?}: {}", trees.len());
    }
}

#[test]
fn a_shopping_street_has_fewer_trees_than_an_open_road() {
    let map = Map::first(21);
    let (trees, _) = all(&map);
    let beside = |life: Life| {
        let streets = map.streets.iter().filter(|it| it.life == life);
        let (mut count, mut length) = (0, 0.0);
        for street in streets {
            let near = street.area(30.0);
            count += trees.iter().filter(|it| near.contains(it.at.0, it.at.1)).count();
            length += street.length();
        }
        count as f32 / length
    };
    let [trade, open] = [Life::Trade, Life::OpenRoad].map(beside);
    println!("{trade} and {open} trees for each metre");
    assert!(trade * 1.5 < open, "{trade} and {open}");
}

#[test]
fn a_plant_leaves_streets_walls_cables_and_other_trunks_free() {
    let map = Map::first(21);
    let (trees, low) = all(&map);
    let network = Network::of(&map);
    let buildings = map.buildings();
    let things = map.objects();
    let things: Vec<_> = things.iter().filter_map(Object::solid).collect();
    let near = |at: (f32, f32), plants: &[Plant], reach: f32| -> Vec<Plant> {
        let is_near = |it: &&Plant| (it.at.0 - at.0).hypot(it.at.1 - at.1) < reach;
        plants.iter().filter(is_near).copied().collect()
    };
    for plant in trees.iter().chain(&low) {
        let (x, z) = plant.at;
        assert!(map.has_ground(x, z), "{plant:?} hangs over the edge");
        for street in &map.streets {
            let place = street.locate(x, z);
            let away = place.across.abs().max(place.beyond) - plant.spread();
            assert!(away > HALF_WIDTH + 1.0, "{plant:?} reaches over a road");
        }
    }
    for building in buildings.iter().step_by(3) {
        for plant in near(building.area.middle(), &trees, 30.0) {
            let away = building.area.distance(plant.at.0, plant.at.1);
            assert!(away >= plant.spread(), "{plant:?} in {building:?}");
        }
    }
    for thing in things.iter().step_by(3) {
        for plant in near(thing.middle(), &trees, 10.0) {
            assert!(thing.distance(plant.at.0, plant.at.1) > 0.8, "{plant:?} in {thing:?}");
        }
    }
    for cable in network.cables.iter().step_by(3) {
        let [from, to] = network.ends(cable);
        for step in 0..=10u8 {
            let share = f32::from(step) / 10.0;
            let at = (from[0] + (to[0] - from[0]) * share, from[2] + (to[2] - from[2]) * share);
            assert_eq!(near(at, &trees, 0.8), [], "under {cable:?}");
        }
    }
}

#[test]
fn nobody_waits_hides_or_goes_through_a_trunk() {
    let map = Map::first(21);
    let (trees, _) = all(&map);
    let is_free = |(x, z): (f32, f32)| {
        trees.iter().all(|it| (it.at.0 - x).hypot(it.at.1 - z) > it.trunk().unwrap_or(0.0) + 0.6)
    };
    for spot in Places::of(&map).spots.iter().step_by(9) {
        assert!(is_free(spot.at), "{spot:?}");
    }
    let (waiting, destinations) = (WaitingPlaces::of(&map), Destinations::of(&map));
    for (turn, street) in (0..).zip(map.streets.iter().step_by(4)) {
        let from = street.point(street.length() / 2.0, 0.0);
        let places =
            waiting.near(from, 5, turn).into_iter().chain(destinations.choose(from, [0.4, 0.4]));
        for place in places {
            assert!(is_free(place), "{place:?}");
        }
    }
    let stadium = Arena::of(&map.places).expect("a stadium").ground();
    assert!(trees.iter().all(|it| !stadium.contains(it.at.0, it.at.1)));
    for shortcut in &map.shortcuts {
        let way = shortcut.free();
        for tree in &trees {
            assert!(way.distance(tree.at.0, tree.at.1) > 0.8, "{tree:?} in {shortcut:?}");
        }
    }
}

#[test]
fn a_part_of_the_groves_is_like_the_whole() {
    let groves = Groves::of(&Map::first(21));
    for (x, z) in [(-600.0, -300.0), (0.0, -400.0), (300.0, 0.0), (-600.0, 500.0)] {
        let part = |x: f32, z: f32, half: f32| {
            let area = Area::around((x, z), (half, half));
            let mut plants = groves.trees(&area);
            plants.extend(groves.low_plants(&area));
            plants
        };
        let whole = part(x, z, 60.0);
        let parts = [(-30.0, -30.0), (30.0, -30.0), (-30.0, 30.0), (30.0, 30.0)]
            .map(|(dx, dz)| part(x + dx, z + dz, 30.0))
            .concat();
        assert!(!whole.is_empty());
        assert_eq!(parts.len(), whole.len());
        assert!(parts.iter().all(|plant| whole.contains(plant)));
    }
}

#[test]
fn high_grass_fills_the_gaps_between_the_houses_and_leaves_the_rest() {
    let map = Map::first(21);
    let groves = Groves::of(&map);
    let (mut gaps, mut high) = (0, 0);
    for street in map.streets.iter().step_by(3) {
        let part = groves.within(&around(street));
        for step in 0..(street.length() / 2.0) as u16 {
            let along = f32::from(step) * 2.0;
            for side in [-1.0, 1.0] {
                let (x, z) = street.point(along, side * 3.0);
                assert_eq!(part.high_grass(x, z), 0.0, "on the road at {x}, {z}");
                // Behind the fronts, where nothing stands.
                let (x, z) = street.point(along, side * 14.0);
                let is_free = map.has_ground(x, z)
                    && part.solid.iter().all(|it| it.distance(x, z) > 1.0)
                    && part.free.iter().all(|it| it.distance(x, z) > 1.2)
                    && map.streets.iter().all(|it| !it.area(11.0).contains(x, z));
                let away = |it: &Street| {
                    let place = it.locate(x, z);
                    place.across.abs().max(place.beyond)
                };
                let is_near_a_lawn = map
                    .streets
                    .iter()
                    .any(|it| it.life.is_tended() && away(it) < crate::verge::LAWN.1);
                if street.life.is_tended() {
                    assert_eq!(part.high_grass(x, z), 0.0, "on a lawn at {x}, {z}");
                } else if is_free && !is_near_a_lawn {
                    gaps += 1;
                    high += i32::from(part.high_grass(x, z) > 0.3);
                }
            }
        }
    }
    println!("{high} of {gaps} free places have high grass");
    assert!(gaps > 1_000 && high * 10 > gaps * 9, "{high} of {gaps}");
    for building in map.buildings().iter().step_by(5) {
        let (x, z) = building.area.middle();
        assert_eq!(groves.high_grass(x, z), 0.0, "{building:?}");
    }
}

#[test]
fn no_plant_stands_in_the_water_or_on_a_beach() {
    let map = Map::first(21);
    let (trees, low) = all(&map);
    let beside = |it: &&Plant| map.waters.is_near(it.at.0, it.at.1, 8.0);
    assert!(trees.iter().filter(beside).count() > 100, "the rivers lost their trees");
    for plant in trees.iter().chain(&low).filter(beside) {
        let (x, z) = plant.at;
        assert!(map.waters.bed(x, z) > LEVEL + 0.3, "{plant:?}");
        assert!(map.waters.out_at_sea(x, z) < -9.0, "{plant:?}");
        assert!(map.waters.bridge_at(x, z).is_none(), "{plant:?} on a bridge");
    }
    let groves = Groves::of(&map);
    for river in &map.waters.rivers {
        for (x, z) in river.points().iter().step_by(9) {
            assert!(groves.within(&Area::around((*x, *z), (1.0, 1.0))).high_grass(*x, *z) == 0.0);
        }
    }
}

#[test]
fn the_fast_answer_about_the_high_grass_is_the_same() {
    let map = Map::first(21);
    let groves = Groves::of(&map);
    let mut high = 0;
    for square in 0..120u16 {
        let at = (f32::from(square % 12) * 97.0 - 520.0, f32::from(square / 12) * 101.0 - 610.0);
        let area = Area::around(at, (12.0, 12.0));
        let (part, fast) = (groves.within(&area), groves.grass_within(&area));
        for place in 0..64u16 {
            let (x, z) = (f32::from(place % 8), f32::from(place / 8));
            let (x, z) = (area.low.0 + x * 3.4, area.low.1 + z * 3.4);
            assert_eq!(fast.high_grass(x, z), part.high_grass(x, z), "at {x}, {z}");
            high += u16::from(fast.high_grass(x, z) > 0.3);
        }
    }
    assert!(high > 1_000, "{high} places with high grass");
}

#[test]
fn the_shore_of_a_lake_is_open_so_that_a_rider_sees_the_water() {
    let map = Map::of(Region::FirstRoad, 21);
    let groves = Groves::of(&map);
    // The path along the north shore, and the ground between it and the water.
    let shore = Area { low: (-330.0, 866.0), high: (-160.0, 900.0) };
    let plants = groves.trees(&shore).len() + groves.low_plants(&shore).len();
    let (width, depth) = shore.size();
    assert!(plants as f32 / (width * depth) < 0.008, "{plants} plants");
}
