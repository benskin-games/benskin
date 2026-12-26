//! Rides the bike into the poles of the power lines, without a window.

mod paying;

use std::{collections::HashMap, time::Duration};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bike::{Bike, Controls},
    client::Client,
    fallen_poles::{Fallen, FallenPoles, FallenPolesMemoryPlugin, Stump, TornCable},
    games::OpenGame,
    ground::{Shape, Town},
    knock::Knocked,
    ports::TextStore,
    power::{LowWire, Power},
    riders::{OtherRider, RidersPlugin, Traffic},
    street,
    town::Placed,
    travel::Journey,
    weather::DaysBefore,
};
use benskin_sim::{
    fallen_pole::{Down, Fall, NIGHTS},
    map::{HALF_WIDTH, Lot, Object, ObjectKind, Street},
    region::Region,
    relief::Relief,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

/// How far before the pole the bike starts, in metres.
const BEFORE: f32 = 5.0;
const FAST: f32 = 14.0;
const SLOW: f32 = 7.0;

fn simulation() -> App {
    simulation_with(|_| {})
}

fn simulation_with(more: impl FnOnce(&mut App)) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
        .insert_resource(Shape(Relief::flat()));
    more(&mut app);
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    clients.into_iter().for_each(|client| world.entity_mut(client).despawn());
    app
}

/// A pole beside the main street, where nothing else stands in the way, with its street.
fn a_pole() -> (Vec3, Street) {
    let map = street::map();
    let objects = map.objects();
    let poles: Vec<_> = objects.iter().filter(|it| it.kind == ObjectKind::PowerPole).collect();
    let mut taken: Vec<Lot> = map.buildings().iter().map(|it| it.area).collect();
    taken.extend(map.vehicles().iter().map(|it| it.area));
    taken.extend(objects.iter().filter_map(Object::solid));
    taken.extend(map.bumps.iter().map(|it| it.area(0.0)));
    for street in map.streets.iter().filter(|it| it.main) {
        for pole in &poles {
            let place = street.locate(pole.at.0, pole.at.1);
            if place.across.abs() > 8.0 || !(15.0..street.length() - 15.0).contains(&place.along) {
                continue;
            }
            // From the middle of the road to the pole and a little further.
            let across = place.across * 0.5;
            let middle = street.point(place.along - 2.0, across);
            let way = Lot::around(middle, (14.0, across.abs() + 1.0), street.ahead());
            let others = taken.iter().filter(|it| !it.contains(pole.at.0, pole.at.1));
            if others.into_iter().all(|it| !it.overlaps(way)) {
                return (Vec3::new(pole.at.0, 0.0, pole.at.1), *street);
            }
        }
    }
    unreachable!("no pole of the main street stands free")
}

fn put(app: &mut App, at: Vec3, ahead: Vec3, speed: f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        *place = Transform::from_translation(at + Vec3::Y * 0.6).looking_to(ahead, Vec3::Y);
        velocity.0 = ahead * speed;
    }
    app.insert_resource(Controls { throttle: speed / 14.0, steer: 0.0 });
    app.update();
}

fn along(street: &Street) -> Vec3 {
    Vec3::new(street.ahead().0, 0.0, street.ahead().1)
}

/// Rides along the street straight into the pole, then waits this many steps.
fn ride_into(app: &mut App, speed: f32, steps: u32) {
    let (pole, street) = a_pole();
    let ahead = along(&street);
    let start = pole - ahead * BEFORE;
    (0..60).for_each(|_| put(app, start, ahead, 0.0));
    put(app, start, ahead, speed);
    (0..30).for_each(|_| app.update());
    app.insert_resource(Controls::default());
    (0..steps).for_each(|_| app.update());
}

fn count<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&T>().iter(world).count()
}

/// How far the pole leans, in degrees. A pole that is not there leans `NAN`, which fails every check.
fn leans(app: &mut App) -> f32 {
    let (at, _) = a_pole();
    let world = app.world_mut();
    let mut poles = world.query::<(&Placed, &Transform)>();
    let is_it = |place: &Transform| place.translation.xz().distance(at.xz()) < 0.5;
    let found = poles.iter(world).find(|(it, place)| it.0 == ObjectKind::PowerPole && is_it(place));
    found.map(|(_, place)| place.up().angle_between(Vec3::Y).to_degrees()).unwrap_or(f32::NAN)
}

#[test]
fn a_pole_holds_a_slow_bike() {
    let mut app = simulation();
    ride_into(&mut app, SLOW, 150);
    assert!(leans(&mut app) < 0.1);
    assert!(app.world().resource::<FallenPoles>().0.is_empty());
}

#[test]
fn a_fast_bike_brings_it_down_and_the_cables_close_the_street() {
    let mut app = simulation();
    ride_into(&mut app, FAST, 0);
    assert!((1.0..89.0).contains(&leans(&mut app)), "it is on its way down");
    assert_eq!(count::<TornCable>(&mut app), 0);
    (0..150).for_each(|_| app.update());
    assert!((leans(&mut app) - 90.0).abs() < 1.0);
    assert_eq!((count::<TornCable>(&mut app), count::<Stump>(&mut app)), (2, 1));

    // Nobody rides past on the road or beside it, whatever line they take.
    let (pole, street) = a_pole();
    let ahead = along(&street);
    let place = street.locate(pole.x, pole.z);
    let start = place.along - 12.0;
    for across in [-HALF_WIDTH - 1.5, -HALF_WIDTH + 1.0, 0.0, HALF_WIDTH - 1.0] {
        let world = app.world_mut();
        let bike = world.query_filtered::<Entity, With<Bike>>().single(world).unwrap();
        world.entity_mut(bike).remove::<Knocked>();
        let (x, z) = street.point(start, across);
        put(&mut app, Vec3::new(x, 0.0, z), ahead, 8.0);
        (0..200).for_each(|_| app.update());
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
        let at = bikes.single(world).unwrap().translation;
        let came = street.locate(at.x, at.z).along;
        assert!(came > start + 3.0, "the bike did not ride");
        assert!(came < place.along + 9.0, "a bike rides past at {across}: {came}");
    }
}

#[test]
fn it_turns_solid_only_when_nobody_is_under_it() {
    let mut app = simulation();
    ride_into(&mut app, FAST, 0);
    let (top, ahead) = {
        let fall = app.world().resource::<FallenPoles>().0[0].fall;
        (Vec3::new(fall.top().0, 0.0, fall.top().1), along(&a_pole().1))
    };
    (0..150).for_each(|_| put(&mut app, top, ahead, 0.0));
    let solid = |app: &mut App| {
        let world = app.world_mut();
        let mut things = world.query::<(&Placed, &Transform, Has<ColliderDisabled>)>();
        let pole =
            things.iter(world).find(|it| it.0.0 == ObjectKind::PowerPole && it.1.up().y < 0.1);
        !pole.unwrap().2
    };
    assert!(!solid(&mut app), "it throws the bike off");
    (0..5).for_each(|_| put(&mut app, top + ahead * 20.0, ahead, 0.0));
    assert!(solid(&mut app));
}

#[test]
fn other_riders_stop_before_it() {
    let mut app = simulation_with(|app| {
        app.insert_resource(Traffic { same_way: 4, ..Traffic::EMPTY });
        app.add_plugins(RidersPlugin);
    });
    ride_into(&mut app, FAST, 150);
    let (pole, street) = a_pole();
    let ahead = along(&street);
    let (mut before, mut nearest) = (HashMap::new(), f32::MAX);
    for _ in 0..2_400 {
        app.update();
        let world = app.world_mut();
        let mut riders = world.query_filtered::<(Entity, &Transform), With<OtherRider>>();
        for (rider, place) in riders.iter(world) {
            let now = (place.translation - pole).dot(ahead);
            let last = before.insert(rider, now).unwrap_or(now);
            // Who starts again jumps to the other end of the road.
            let rides = (now - last).abs() < 1.0;
            assert!(!rides || (now > 0.0) == (last > 0.0), "a rider goes through it");
            nearest = nearest.min(now.abs());
        }
    }
    assert!(nearest < 25.0, "nobody came nearer than {nearest} m");
}

#[test]
fn it_still_lies_when_the_player_comes_back() {
    let mut app = simulation();
    ride_into(&mut app, FAST, 150);
    let (pole, street) = a_pole();
    let ahead = along(&street);
    (0..30).for_each(|_| put(&mut app, pole + ahead * 400.0, ahead, 0.0));
    assert_eq!(count::<TornCable>(&mut app), 0, "nothing is left behind");
    (0..60).for_each(|_| put(&mut app, pole - ahead * 30.0, ahead, 0.0));
    assert!((leans(&mut app) - 90.0).abs() < 1.0);
    assert_eq!(count::<TornCable>(&mut app), 2);
}

#[test]
fn a_low_wire_lets_go_with_its_pole_and_comes_back() {
    let mut app = simulation();
    let world = app.world_mut();
    let mut wires = world.query::<(&LowWire, Has<ColliderDisabled>)>();
    let number = wires.iter(world).next().map(|it| it.0.0).unwrap();
    let network = &world.resource::<Power>().network;
    let foot = network.poles[network.cables[number].from].at;
    let map = street::map();
    let fall = Fall::after(&map, foot, 7.6, (0.0, 1.0), &[]).unwrap();
    let is_loose = |app: &mut App| {
        (0..3).for_each(|_| app.update());
        let world = app.world_mut();
        let mut wires = world.query::<(&LowWire, Has<ColliderDisabled>)>();
        wires.iter(world).find(|it| it.0.0 == number).unwrap().1
    };
    assert!(!is_loose(&mut app));
    app.world_mut().resource_mut::<FallenPoles>().0.push(Fallen::lying(fall, Down::default()));
    assert!(is_loose(&mut app));
    app.world_mut().run_schedule(OpenGame);
    assert!(!is_loose(&mut app));
}

#[test]
fn another_game_has_its_own_poles() {
    let mut app = simulation();
    ride_into(&mut app, FAST, 150);
    // Its days are its own, and are no nights of this one.
    app.world_mut().resource_mut::<DaysBefore>().0 += 9;
    app.world_mut().run_schedule(OpenGame);
    (0..3).for_each(|_| app.update());
    assert!(leans(&mut app) < 0.1);
    assert_eq!((count::<TornCable>(&mut app), count::<Stump>(&mut app)), (0, 0));
}

#[test]
fn the_company_puts_it_up_after_some_nights() {
    let mut app = simulation();
    ride_into(&mut app, FAST, 150);
    for night in 1..=NIGHTS {
        assert!(leans(&mut app) > 80.0, "it stands before night {night}");
        app.world_mut().resource_mut::<DaysBefore>().0 += 1;
        (0..3).for_each(|_| app.update());
    }
    assert!(leans(&mut app) < 0.1);
    assert_eq!((count::<TornCable>(&mut app), count::<Stump>(&mut app)), (0, 0));
    // It is as solid as before.
    ride_into(&mut app, SLOW, 60);
    let (at, street) = a_pole();
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
    let bike = bikes.single(world).unwrap().translation;
    assert!((bike - at).dot(along(&street)) < 0.0, "the bike rides through it");
}

#[test]
fn it_still_lies_after_a_new_start() {
    let store = MemoryStore::default();
    let keeps = |app: &mut App| _ = app.add_plugins(FallenPolesMemoryPlugin::new(store.clone()));
    let mut before = simulation_with(keeps);
    ride_into(&mut before, FAST, 150);
    drop(before);

    let mut app = simulation_with(keeps);
    let (pole, street) = a_pole();
    (0..60).for_each(|_| put(&mut app, pole - along(&street) * 30.0, along(&street), 0.0));
    assert!((leans(&mut app) - 90.0).abs() < 1.0);
    assert_eq!(count::<TornCable>(&mut app), 2);

    // The player opens this game again while the pole is in sight.
    app.world_mut().run_schedule(OpenGame);
    (0..5).for_each(|_| app.update());
    assert!((leans(&mut app) - 90.0).abs() < 1.0);
    assert_eq!(count::<TornCable>(&mut app), 2);
}

/// Takes the player through the gate to this map, at once.
fn go_to(app: &mut App, region: Region) {
    let gate = app.world().resource::<Town>().0.gates.iter().find(|gate| gate.to == region);
    let Some(&gate) = gate else { unreachable!("a gate leads to {region:?}") };
    app.insert_resource(Journey::Leaves(gate, 60.0));
    (0..3).for_each(|_| app.update());
    assert_eq!(app.world().resource::<Town>().0.region, region);
}

#[test]
fn it_waits_on_its_own_map_and_the_nights_pass_there() {
    let store = MemoryStore::default();
    let mut app = simulation_with(|app| {
        app.add_plugins(FallenPolesMemoryPlugin::new(store.clone()));
    });
    ride_into(&mut app, FAST, 150);
    let there = app.world().resource::<Town>().0.gates[0].to;
    go_to(&mut app, there);
    assert!(app.world().resource::<FallenPoles>().0.is_empty(), "no pole lies on {there:?}");
    assert_eq!(count::<TornCable>(&mut app), 0);

    app.world_mut().resource_mut::<DaysBefore>().0 += 1;
    (0..3).for_each(|_| app.update());
    let text = store.load().unwrap_or_default();
    assert!(text.trim_end().ends_with(&format!(" {}", NIGHTS - 1)), "{text}");

    go_to(&mut app, Region::LargeTown);
    let (pole, street) = a_pole();
    // The street comes back a few things at a time.
    (0..300).for_each(|_| put(&mut app, pole - along(&street) * 30.0, along(&street), 0.0));
    let angle = leans(&mut app);
    // The road is not flat here, as it is at the start of the test.
    assert!((angle - 90.0).abs() < 4.0, "it leans by {angle}");
    assert_eq!(count::<TornCable>(&mut app), 2);
}
