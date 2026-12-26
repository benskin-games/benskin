//! Breaks the bike on the street, rides it broken and repairs it, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel, Motorbike},
    bumps::Bump,
    client::Client,
    ground::Shape,
    hazard::{goat, pothole},
    parts::{Damage, Obstructs},
    play::groves::GrassNearby,
    props::bench,
    purse::Purse,
    runaway::Prices,
    street,
};
use benskin_sim::{
    crash::Obstacle,
    map::Area,
    parts::{Broken, Part},
    relief::Relief,
    riding::Handling,
    tariffs::Tariffs,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
const STAY: Controls = Controls { throttle: 0.0, steer: 0.0 };
const FULL: Controls = Controls { throttle: 1.0, steer: 0.0 };
const GENTLE: Controls = Controls { throttle: 0.3, steer: 0.0 };

/// On flat ground, with this damage.
fn new_app(broken: Broken, tariffs: Tariffs) -> App {
    // These tests count on the quick start and turns of the other riders.
    app_on(Shape(Relief::flat()), Handling::OTHERS, broken, tariffs)
}

fn app_on(shape: Shape, handling: Handling, broken: Broken, tariffs: Tariffs) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(Feel(handling))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(shape)
        .insert_resource(Prices(tariffs));
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    world.query::<&mut Damage>().iter_mut(world).for_each(|mut damage| damage.0 = broken);
    app
}

fn hold(app: &mut App, controls: Controls, frames: u32) {
    app.insert_resource(controls);
    for _ in 0..frames {
        app.update();
    }
}

fn put_the_bike(app: &mut App, x: f32, z: f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        place.translation = Vec3::new(x, 0.55, z);
        velocity.0 = Vec3::ZERO;
    }
}

/// Far away when there is no bike, so that nothing waits for it.
fn place(app: &mut App) -> Vec3 {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
    bikes.iter(world).next().map_or(Vec3::MIN, |place| place.translation)
}

fn damage(app: &mut App) -> Broken {
    let world = app.world_mut();
    world.query::<&Damage>().iter(world).next().map_or(Broken::ALL, |damage| damage.0)
}

/// Where the bike is and how fast it goes after 4 s on a clear street.
fn ride(broken: Broken, tariffs: &Tariffs) -> (Vec3, f32) {
    let mut app = new_app(broken, tariffs.clone());
    hold(&mut app, FULL, 180);
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
    let end = bikes.iter(world).next();
    end.map_or((Vec3::NAN, f32::NAN), |(place, velocity)| (place.translation, velocity.length()))
}

/// The first line beside the main street on which nothing stands, whatever the map puts there.
fn clear_line() -> f32 {
    let map = street::map();
    let trunks = map.objects().into_iter().filter_map(|it| it.solid());
    let vehicles = map.vehicles().into_iter().map(|it| it.area);
    let buildings = map.buildings().into_iter().map(|it| it.area);
    let solid: Vec<_> = buildings.chain(vehicles).chain(trunks).collect();
    let found = (20_u8..60).map(f32::from).find(|x| {
        let line = Area { low: (x - 1.5, -35.0), high: (x + 1.5, 3.0) };
        solid.iter().all(|it| !it.overlaps(line))
    });
    assert!(found.is_some(), "something stands on every line beside the street");
    found.unwrap_or_default()
}

/// Rides over this many potholes with a client who never gets off, and stops gently after each.
fn over_potholes(controls: Controls, count: u16, tariffs: Tariffs) -> Broken {
    let mut app = new_app(Broken::default(), tariffs);
    // High grass beside the street would slow the bike down before the pothole.
    app.world_mut().remove_resource::<GrassNearby>();
    let x = clear_line();
    app.world_mut().spawn(pothole(x, -14.0));
    for _ in 0..count {
        let world = app.world_mut();
        world.query::<&mut Client>().iter_mut(world).for_each(|mut it| *it = Client::default());
        put_the_bike(&mut app, x, 0.0);
        while place(&mut app).z > -20.0 {
            hold(&mut app, controls, 1);
        }
        hold(&mut app, STAY, 230);
    }
    damage(&mut app)
}

#[test]
fn hard_hits_break_parts_and_careful_ones_never_do() {
    let tariffs = Tariffs::shipped().unwrap();
    assert!(over_potholes(GENTLE, 4, tariffs.clone()).is_empty());
    assert!(!over_potholes(FULL, 12, tariffs).is_empty());
}

#[test]
fn a_bent_wheel_pulls_and_a_bent_mudguard_slows_the_bike() {
    let tariffs = &Tariffs::shipped().unwrap();
    let (whole, fast) = ride(Broken::default(), tariffs);
    let (pulled, _) = ride(Broken::default().with(Part::Wheel), tariffs);
    assert!(whole.x.abs() < 0.1 && pulled.x > 1.0, "{whole} and {pulled}");
    let (straight, slow) = ride(Broken::default().with(Part::Mudguard), tariffs);
    assert!(straight.x.abs() < 0.1 && slow < 0.9 * fast, "{slow} m/s, not {fast}");
    let (both, slow) = ride(Broken::default().with(Part::Wheel).with(Part::Mudguard), tariffs);
    assert!(both.x > 1.0 && slow < 0.9 * fast, "{both} at {slow} m/s");
}

/// How far the bike gets in a second of full throttle from a stop, with this damage, in metres.
fn after_a_second(broken: Broken, tariffs: &Tariffs) -> f32 {
    let mut app = new_app(broken, tariffs.clone());
    let start = place(&mut app);
    hold(&mut app, FULL, 60);
    place(&mut app).distance(start)
}

#[test]
fn a_tired_engine_and_a_worn_chain_make_the_start_slower() {
    let tariffs = &Tariffs::shipped().unwrap();
    let whole = after_a_second(Broken::default(), tariffs);
    for part in [Part::Engine, Part::Chain] {
        let slow = after_a_second(Broken::default().with(part), tariffs);
        assert!(slow > 0.2 * whole && slow < 0.9 * whole, "{part:?}: {slow} m, not {whole}");
    }
}

#[test]
fn poor_brakes_need_more_room() {
    let tariffs = &Tariffs::shipped().unwrap();
    let room = |broken| {
        let mut app = new_app(broken, tariffs.clone());
        hold(&mut app, FULL, 120);
        let start = place(&mut app);
        // Not longer, or the bike starts to go back.
        hold(&mut app, Controls { throttle: -1.0, steer: 0.0 }, 60);
        place(&mut app).distance(start)
    };
    let (whole, poor) = (room(Broken::default()), room(Broken::default().with(Part::Brakes)));
    assert!(poor > 1.2 * whole, "{poor} m, not {whole}");
}

#[test]
fn the_night_leaves_the_bike_broken_and_takes_no_money_for_it() {
    let mut tariffs = Tariffs::shipped().unwrap();
    tariffs.time.day = 2;
    let fee = tariffs.costs.owner_fee;
    let mut app = new_app(Broken::default().with(Part::Wheel), tariffs);
    app.world_mut().resource_mut::<Purse>().update(|wallet| wallet.mobile = 5_000);
    hold(&mut app, STAY, 150);
    assert_eq!(damage(&mut app), Broken::default().with(Part::Wheel));
    assert_eq!(app.world().resource::<Purse>().wallet().total(), 5_000 - fee);
}

/// Something solid across the street, 16 m ahead. Without more, it is a wall.
fn block(x: f32) -> impl Bundle {
    let place = Transform::from_xyz(x, 1.0, -16.0);
    (RigidBody::Static, Collider::cuboid(8.0, 4.0, 1.0), place)
}

/// How many parts break at this throttle in a crash into this obstacle, across this line.
fn crash(
    x: f32,
    controls: Controls,
    obstacle: impl Bundle,
    with_a_client: bool,
    tariffs: &Tariffs,
) -> usize {
    let mut app = new_app(Broken::default(), tariffs.clone());
    let world = app.world_mut();
    if !with_a_client {
        let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
        clients.into_iter().for_each(|client| world.entity_mut(client).despawn());
    }
    world.spawn(obstacle);
    put_the_bike(&mut app, x, 0.0);
    for _ in 0..300 {
        // Farther on, a bike that rides through would meet a building.
        if place(&mut app).z > -19.0 {
            hold(&mut app, controls, 1);
        }
    }
    damage(&mut app).parts().count()
}

/// The way the player rides, on the real ground, which has slopes to the side.
#[test]
fn a_bike_with_whole_wheels_goes_straight_and_a_bent_one_pulls_to_the_right() {
    let after_six_seconds = |broken| {
        let tariffs = Tariffs::shipped().unwrap();
        let mut app = app_on(Shape::default(), Handling::PLAYER, broken, tariffs);
        hold(&mut app, FULL, 375);
        place(&mut app).x
    };
    for broken in [Broken::default(), Broken::ALL.without(Part::Wheel)] {
        let x = after_six_seconds(broken);
        assert!(x.abs() < 0.05, "{broken:?} drifts by {x} m");
    }
    let x = after_six_seconds(Broken::default().with(Part::Wheel));
    assert!(x > 1.0, "a bent wheel only moves the bike by {x} m");
}

#[test]
fn speed_people_and_the_obstacle_make_a_crash_worse() {
    let (x, tariffs) = (clear_line(), &Tariffs::shipped().unwrap());
    let wall = crash(x, FULL, block(x), false, tariffs);
    assert!((2..=3).contains(&wall), "{wall} parts at a wall");
    let loaded = crash(x, FULL, block(x), true, tariffs);
    assert!((3..=4).contains(&loaded), "{loaded} parts at a wall with a client");
    let vehicle = crash(x, FULL, (block(x), Obstructs(Obstacle::Vehicle)), true, tariffs);
    assert!((1..=3).contains(&vehicle), "{vehicle} parts at a vehicle with a client");
    let slow = crash(x, GENTLE, block(x), false, tariffs);
    assert!(slow <= 1, "{slow} parts at a wall for a slow driver");
    assert_eq!(crash(x, GENTLE, (block(x), Obstructs(Obstacle::Cart)), true, tariffs), 0);
}

#[test]
fn what_gives_way_is_never_a_wall() {
    let (x, tariffs) = (clear_line(), &Tariffs::shipped().unwrap());
    let broken = [
        crash(x, FULL, goat(x, -16.0), true, tariffs),
        crash(x, FULL, bench(x, -16.0), true, tariffs),
        crash(x, FULL, (block(x), Motorbike), true, tariffs),
    ];
    assert!(broken.iter().all(|&parts| parts <= 1), "{broken:?} parts");
}

/// A bump is solid, but the bike rides over it: only the jolt counts.
#[test]
fn every_speed_bump_is_a_part_of_the_road() {
    let mut app = new_app(Broken::default(), Tariffs::shipped().unwrap());
    let world = app.world_mut();
    let mut bumps = world.query_filtered::<Option<&Obstructs>, With<Bump>>();
    let found: Vec<_> = bumps.iter(world).map(|it| it.map(|obstructs| obstructs.0)).collect();
    assert!(!found.is_empty(), "the map has no bump");
    assert!(found.iter().all(|it| *it == Some(Obstacle::Road)), "{found:?}");
}
