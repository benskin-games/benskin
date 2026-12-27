use std::time::Duration;

use benskin_sim::{
    map::Map,
    parts::{Broken, Part},
    passenger::RIDE_LENGTH,
    region::Region,
    relief::Relief,
    weather::{Sky, Weather},
};
use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::street;

const RIDES: usize = 400;

/// Where checks appear on many rides, seen from a bike at `at` that looks this way and never
/// gets any further.
fn checks_met(at: Vec2, way: Vec3, broken: Broken) -> Vec<Transform> {
    all_met(at, way, broken).into_iter().filter(|it| !it.1).map(|it| it.0).collect()
}

/// The same, and whether each one waits on the way around another.
fn all_met(at: Vec2, way: Vec3, broken: Broken) -> Vec<(Transform, bool)> {
    met_in(Town::default(), at, way, broken).into_iter().map(|it| (it.0, it.1)).collect()
}

/// The same in this town, and whether each one is on a boardwalk.
fn met_in(town: Town, at: Vec2, way: Vec3, broken: Broken) -> Vec<(Transform, bool, bool)> {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(200)))
        .insert_resource(Shape(Relief::flat()))
        .init_resource::<Luck>()
        .init_resource::<Seeds>()
        .insert_resource(Day::under(Sky::always(Weather::Dry)))
        .insert_resource(town)
        .init_resource::<Spots>()
        .init_resource::<Respected>()
        .add_systems(Startup, find_the_spots)
        .add_systems(Update, set_up);
    // One ride in each step.
    let velocity = LinearVelocity(way * RIDE_LENGTH * 5.1);
    let place = Transform::from_xyz(at.x, 0.0, at.y).looking_to(way, Vec3::Y);
    app.world_mut().spawn((Bike, place, velocity, Damage(broken)));
    app.update();
    let mut met = Vec::new();
    for _ in 0..RIDES {
        app.update();
        let world = app.world_mut();
        let mut checks = world.query::<(Entity, &Transform, &Check)>();
        let found: Vec<_> = checks
            .iter(world)
            .map(|(e, line, check)| (e, (*line, check.is_second, check.on_planks)))
            .collect();
        for (check, seen) in found {
            met.push(seen);
            world.despawn(check);
        }
    }
    met
}

/// A driver on the good road to the other towns.
const GOOD_ROAD: (Vec2, Vec3) = (Vec2::new(1162.5, -1009.0), Vec3::new(-0.999_014, 0.0, 0.044_401));
/// The worn main street.
const WORN_ROAD: (Vec2, Vec3) = (Vec2::new(0.0, -68.8), Vec3::NEG_Z);

#[test]
fn a_check_stands_out_of_sight_and_looks_at_the_player() {
    for (at, way) in [GOOD_ROAD, WORN_ROAD] {
        let met = checks_met(at, way, Broken::default());
        assert!(met.len() > RIDES / 16, "{} checks from {at}", met.len());
        for line in met {
            let ahead = line.translation - Vec3::new(at.x, 0.0, at.y);
            assert!((129.0..=191.0).contains(&ahead.dot(way)), "{ahead}");
            assert!((line.rotation * Vec3::Z).distance(-way) < 1e-3, "{line:?}");
        }
    }
}

#[test]
fn a_second_officer_often_waits_out_of_sight_on_the_way_around() {
    let (at, way) = WORN_ROAD;
    let all = all_met(at, way, Broken::default());
    let seconds: Vec<_> = all.iter().filter(|it| it.1).map(|it| it.0).collect();
    let firsts = all.len() - seconds.len();
    println!("{} seconds for {firsts} checks", seconds.len());
    assert!(seconds.len() * 2 > firsts && seconds.len() * 10 < firsts * 8);
    for line in seconds {
        assert!(line.translation.xz().distance(at) >= AROUND_THE_CORNER, "{line:?}");
    }
}

#[test]
fn the_place_of_a_check_changes() {
    let met = checks_met(GOOD_ROAD.0, GOOD_ROAD.1, Broken::default());
    let same = met.windows(2).filter(|two| two[0].translation == two[1].translation).count();
    assert!(same * 5 < met.len(), "{same} of {} checks where the last one was", met.len());
}

#[test]
fn a_good_road_has_more_checks_than_a_worn_one() {
    let good = checks_met(GOOD_ROAD.0, GOOD_ROAD.1, Broken::default()).len();
    let worn = checks_met(WORN_ROAD.0, WORN_ROAD.1, Broken::default()).len();
    assert!(worn > 0 && good * 5 > worn * 6, "{good} on the good road, {worn} on the worn one");
}

#[test]
fn without_a_mirror_the_player_meets_more_checks() {
    let [whole, broken] = [Broken::default(), Broken::default().with(Part::Mirror)]
        .map(|bike| checks_met(GOOD_ROAD.0, GOOD_ROAD.1, bike).len());
    assert!(broken * 5 > whole * 6, "{broken} without a mirror, {whole} with it");
}

#[test]
fn only_thieves_without_a_second_stand_on_the_boardwalks() {
    let map = Map::of(Region::LakeTown, street::SEED);
    let places = Places::of(&map);
    let spot = places.spots.iter().find(|it| it.on_planks).unwrap();
    let from = Vec2::from(spot.from);
    let way = Vec3::new(-from.x, 0.0, -from.y);
    // Somewhere before them on the same lane, a driver meets them.
    let lane = map.streets.iter().find(|it| it.passes(spot.at)).unwrap().lane;
    let met: Vec<_> = map
        .streets
        .iter()
        .filter(|it| it.lane == lane)
        .flat_map(|it| {
            let ahead = Vec3::new(it.ahead().0, 0.0, it.ahead().1);
            let ahead = if ahead.dot(way) < 0.0 { -ahead } else { ahead };
            met_in(Town(map.clone()), Vec2::from(it.point(1.0, 0.0)), ahead, Broken::default())
        })
        .collect();
    assert!(met.iter().any(|it| it.2), "{} checks", met.len());
    assert!(met.iter().all(|it| !it.2 || !it.1));
}
