use super::*;
use crate::{
    chase::{homes::is_on_a_road, plane::distance, walls},
    map::{BuildingKind, Lot, Map, Street},
    noise::Reaction,
    watering::Passing,
};

const STEP: f32 = 1.0 / 64.0;

fn town() -> (Map, Vec<Home>) {
    let map = Map::first(21);
    let homes = homes(&map, 5, []);
    (map, homes)
}

fn nobody_rides() -> Vec<Passing> {
    Vec::new()
}

#[test]
fn every_kind_lives_in_the_town_and_there_is_one_camel() {
    let (_, homes) = town();
    let count = |kind| homes.iter().filter(|home| home.kind == kind).count();
    let counts = Kind::ALL.map(count);
    assert!(counts.iter().all(|&it| it > 0), "{counts:?}");
    assert_eq!(count(Kind::Camel), 1);
}

#[test]
fn a_rider_never_has_many_animals_around() {
    let (map, homes) = town();
    let along = |street: &Street| {
        let street = *street;
        (0..=(street.length() / 10.0) as u16).map(move |it| street.point(f32::from(it) * 10.0, 0.0))
    };
    let around = |rider| {
        let near = homes.iter().filter(|home| distance(home.places[0], rider) < 50.0);
        near.count()
    };
    let most = map.streets.iter().flat_map(along).map(around).max();
    assert!(most <= Some(12), "{most:?}");
}

#[test]
fn the_same_seed_gives_the_same_homes() {
    assert_eq!(town().1, town().1);
}

#[test]
fn a_cat_lives_where_people_eat() {
    let (map, homes) = town();
    let eat = [BuildingKind::Kitchen, BuildingKind::Stall, BuildingKind::Bar];
    let tables: Vec<_> = map.buildings().into_iter().filter(|it| eat.contains(&it.kind)).collect();
    for home in homes.iter().filter(|home| home.kind == Kind::Cat) {
        let (x, z) = home.places[0];
        assert!(tables.iter().any(|it| it.area.distance(x, z) < 5.0), "{home:?}");
    }
}

#[test]
fn nobody_walks_on_a_road_or_through_a_wall() {
    let (map, homes) = town();
    let walls: Vec<Lot> = walls(&map);
    for (seed, home) in (0..).zip(homes) {
        let mut animal = Animal::new(home, seed);
        for _ in 0..4_000 {
            animal.step(&nobody_rides(), None, STEP * 4.0);
            let at = animal.at();
            assert!(!is_on_a_road(&map, at), "{animal:?}");
            assert!(!walls.iter().any(|wall| wall.contains(at.0, at.1)), "{animal:?}");
        }
    }
}

#[test]
fn an_animal_strolls_between_its_places() {
    let home = Home { kind: Kind::Cat, places: vec![(0.0, 0.0), (2.0, 0.0)] };
    let mut animal = Animal::new(home, 3);
    let mut farthest: f32 = 0.0;
    for _ in 0..64 * 120 {
        animal.step(&nobody_rides(), None, STEP);
        farthest = farthest.max(animal.at().0);
    }
    assert!((farthest - 2.0).abs() < 1e-3, "{farthest}");
}

#[test]
fn an_animal_runs_from_a_bike_that_comes_and_not_from_one_that_stands() {
    let home = Home { kind: Kind::Donkey, places: vec![(0.0, 0.0), (0.0, -5.0)] };
    let bike = |speed: f32| Passing { at: (0.0, 6.0), velocity: (0.0, -speed), ahead: (0.0, -1.0) };
    let after_a_second = |speed| {
        let mut animal = Animal::new(home.clone(), 1);
        (0..64).for_each(|_| animal.step(&[bike(speed)], None, STEP));
        animal.at()
    };
    assert_eq!(after_a_second(0.0), (0.0, 0.0));
    assert!(after_a_second(5.0).1 < -4.0);
}

#[test]
fn a_cat_runs_from_someone_on_foot_and_a_donkey_does_not() {
    for (kind, runs) in [(Kind::Cat, true), (Kind::Donkey, false)] {
        let mut animal = Animal::new(Home { kind, places: vec![(0.0, 0.0), (0.0, -4.0)] }, 1);
        animal.step(&nobody_rides(), Some((0.0, 1.5)), STEP);
        (0..32).for_each(|_| animal.step(&nobody_rides(), Some((0.0, 1.5)), STEP));
        assert_eq!(animal.at().1 < -1.0, runs, "{kind:?}");
    }
}

#[test]
fn nobody_rides_over_an_animal() {
    for kind in Kind::ALL {
        let mut animal = Animal::new(Home { kind, places: vec![(0.0, 0.0), (0.3, -4.0)] }, 2);
        for step in 0..64 * 4 {
            let at = (0.0, 12.0 - 8.0 * STEP * step as f32);
            let bike = Passing { at, velocity: (0.0, -8.0), ahead: (0.0, -1.0) };
            animal.step(&[bike], None, STEP);
            assert!(
                distance(animal.at(), at) > 0.25,
                "{kind:?} at {:?}, bike at {at:?}",
                animal.at()
            );
        }
    }
}

#[test]
fn a_stray_looks_at_a_noise_and_runs_from_a_loud_one() {
    let (_, homes) = town();
    let home = homes.into_iter().find(|home| home.places.len() > 1).unwrap();
    let mut animal = Animal::new(home, 3);
    let from = plus_x(animal.at(), 3.0);
    animal.hears(Reaction::Looks, from, 2.0);
    let before = animal.at();
    animal.step(&nobody_rides(), None, STEP);
    assert!(animal.facing().0 > 0.9 && animal.at() == before);
    animal.hears(Reaction::Flees, from, 5.0);
    (0..64).for_each(|_| animal.step(&nobody_rides(), None, STEP));
    assert_ne!(animal.at(), before);
}

fn plus_x((x, z): (f32, f32), more: f32) -> (f32, f32) {
    (x + more, z)
}
