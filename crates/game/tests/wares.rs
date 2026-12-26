//! Rides the bike into the tables and stalls of the traders, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    ground::Shape,
    street,
    town::{Built, Placed},
    wares::Ware,
    weather::DaysBefore,
};
use benskin_sim::{
    map::{BuildingKind, ObjectKind},
    relief::Relief,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
/// How far in front of the stall the bike starts, in metres.
const BEFORE: f32 = 6.0;

fn simulation() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// Puts the bike this far before something, holds it there until the town is around it, and lets it go.
fn start_before(app: &mut App, middle: Vec3, front: Vec3, before: f32, speed: f32) {
    let start = middle + front * before + Vec3::Y * 0.6;
    let mut put = |velocity: Vec3| {
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
        for (mut place, mut old) in bikes.iter_mut(world) {
            *place = Transform::from_translation(start).looking_to(-front, Vec3::Y);
            old.0 = velocity;
        }
        app.update();
    };
    (0..60).for_each(|_| put(Vec3::ZERO));
    put(-front * speed);
    app.insert_resource(Controls { throttle: speed / 14.0, steer: 0.0 });
}

/// The middle of the first building of this kind on the map with no vehicle parked between it and
/// the bike, and where its front looks.
fn first(kind: BuildingKind) -> (Vec3, Vec3) {
    let map = street::map();
    let (buildings, vehicles) = (map.buildings(), map.vehicles());
    let mut found = buildings.iter().filter(|it| it.kind == kind).map(|it| {
        let (x, z) = it.area.middle();
        (Vec3::new(x, 0.0, z), Vec3::new(it.towards.0, 0.0, it.towards.1))
    });
    let is_free = |&(middle, front): &(Vec3, Vec3)| {
        let is_on_the_way = |way: f32| {
            let at = middle + front * way;
            vehicles.iter().any(|it| it.area.grown(1.0).contains(at.x, at.z))
        };
        !(0..=8_u8).any(|step| is_on_the_way(f32::from(step)))
    };
    found.find(is_free).unwrap_or_default()
}

/// Rides at `speed` from the road straight at the front of the first building of this kind.
fn ride_into(app: &mut App, kind: BuildingKind, speed: f32, frames: u32) {
    let (middle, front) = first(kind);
    start_before(app, middle, front, BEFORE, speed);
    (0..frames).for_each(|_| app.update());
}

fn stands(app: &mut App, kind: BuildingKind) -> bool {
    let (at, _) = first(kind);
    let world = app.world_mut();
    let mut buildings = world.query::<(&Built, &Transform)>();
    buildings
        .iter(world)
        .any(|(built, place)| built.0 == kind && place.translation.xz().distance(at.xz()) < 0.1)
}

fn wares(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Ware>().iter(world).count()
}

#[test]
fn a_fast_bike_rides_through_the_tables_of_a_bar() {
    let mut app = simulation();
    ride_into(&mut app, BuildingKind::Terrace, 12.0, 0);
    assert!(stands(&mut app, BuildingKind::Terrace));
    let mut frames = 0;
    while stands(&mut app, BuildingKind::Terrace) {
        app.update();
        frames += 1;
        assert!(frames < 60, "the tables still stand");
    }
    assert_eq!(wares(&mut app), 8, "two tables, four chairs, a parasol, and crates or a grill");
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&LinearVelocity, With<Bike>>();
    let speed = bikes.single(world).unwrap().0.length();
    assert!(speed > 5.0, "the bike still rides at {speed}");
}

#[test]
fn a_stall_stops_a_slower_bike_and_gives_way_to_a_fast_one() {
    for (speed, holds) in [(6.0, true), (13.0, false)] {
        let mut app = simulation();
        ride_into(&mut app, BuildingKind::Stall, speed, 90);
        let found = (stands(&mut app, BuildingKind::Stall), wares(&mut app));
        assert_eq!(found, (holds, usize::from(!holds)), "at {speed} m/s");
    }
}

#[test]
fn what_flies_apart_comes_to_rest_and_stays_on_the_ground() {
    let mut app = simulation();
    ride_into(&mut app, BuildingKind::Goods, 12.0, 330);
    assert!(wares(&mut app) >= 4);
    let world = app.world_mut();
    let mut wares = world.query::<(&Ware, &Transform, Has<RigidBody>)>();
    for (ware, place, moves) in wares.iter(world) {
        assert!(!moves, "{ware:?} still moves");
        assert!((-0.3..2.6).contains(&place.translation.y), "{ware:?} at {}", place.translation);
    }
}

#[test]
fn the_traders_put_everything_back_overnight() {
    let mut app = simulation();
    ride_into(&mut app, BuildingKind::Terrace, 12.0, 90);
    (0..200).for_each(|_| app.update());
    assert!(!stands(&mut app, BuildingKind::Terrace), "it came back on the same day");
    app.world_mut().resource_mut::<DaysBefore>().0 += 1;
    (0..3).for_each(|_| app.update());
    assert!(stands(&mut app, BuildingKind::Terrace));
}

#[test]
fn cones_barriers_and_drums_of_the_road_works_fly_off() {
    for kind in [ObjectKind::TrafficCone, ObjectKind::Barrier, ObjectKind::Drum] {
        let objects = street::map().objects();
        let found = objects.iter().find(|it| it.kind == kind);
        let (at, towards) = found.map(|it| (it.at, it.towards)).unwrap_or_default();
        let middle = Vec3::new(at.0, 0.0, at.1);
        let mut app = simulation();
        // The sign of the road works stands 4.5 metres before the first barrier.
        start_before(&mut app, middle, Vec3::new(towards.0, 0.0, towards.1), 3.5, 9.0);
        (0..60).for_each(|_| app.update());
        let world = app.world_mut();
        let mut placed = world.query::<(&Placed, &Transform)>();
        let stands = placed
            .iter(world)
            .any(|(it, place)| it.0 == kind && place.translation.distance(middle) < 0.5);
        assert!(!stands, "the {kind:?} still stands");
        assert!(wares(&mut app) >= 1);
    }
}
