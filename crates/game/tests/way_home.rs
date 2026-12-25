//! Clients who got off walk to a door, and nobody vanishes in the street.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    client::{Client, Passenger},
    ground::{Shape, Town},
    purse::Purse,
    rides::GoesTo,
    stir::Wades,
    way_home::WalksHome,
};
use benskin_sim::relief::Relief;
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);

/// On flat ground, with the first client on a bike that stands still.
fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(Controls { throttle: 0.0, steer: 0.0 });
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn put_the_bike(app: &mut App, x: f32, z: f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        place.translation = Vec3::new(x, 0.55, z);
        velocity.0 = Vec3::ZERO;
    }
}

/// Who walks home and stirs the water with their feet, and where they are.
fn walker(app: &mut App) -> Option<(Passenger, Vec3)> {
    let world = app.world_mut();
    let mut walkers =
        world.query_filtered::<(&Passenger, &Transform), (With<WalksHome>, With<Wades>)>();
    walkers.iter(world).next().map(|(who, place)| (*who, place.translation))
}

/// Updates until someone walks home, for five seconds at most.
fn wait_for_a_walker(app: &mut App) -> Option<(Passenger, Vec3)> {
    for _ in 0..300 {
        app.update();
        if let Some(walker) = walker(app) {
            return Some(walker);
        }
    }
    None
}

/// The first client pays where they wanted to go. Returns where the bike stands.
fn drop_the_client() -> Option<(App, Vec3)> {
    let mut app = new_app();
    let world = app.world_mut();
    let to = world.query::<&GoesTo>().single(world).ok()?.0;
    put_the_bike(&mut app, to.x, to.y + 8.0);
    Some((app, Vec3::new(to.x, 0.55, to.y + 8.0)))
}

/// Follows the walker step by step until they are gone. Returns where they were last.
fn follow(app: &mut App, from: Vec3) -> Option<Vec3> {
    let mut last = from;
    for _ in 0..20_000 {
        app.update();
        let Some((_, place)) = walker(app) else { return Some(last) };
        assert!(place.distance(last) < 0.1, "a jump from {last} to {place}");
        last = place;
    }
    None
}

fn is_in_a_building(app: &App, place: Vec3) -> bool {
    let buildings = app.world().resource::<Town>().0.buildings();
    buildings.iter().any(|it| it.area.contains(place.x, place.z))
}

#[test]
fn a_client_who_paid_walks_from_the_bike_into_a_building() {
    let (mut app, bike) = drop_the_client().unwrap();
    let (who, start) = wait_for_a_walker(&mut app).unwrap();
    assert!(app.world().resource::<Purse>().wallet().cash > 0);
    assert_eq!(who, Passenger::LateStudent);
    assert!(start.distance(bike) < 2.0, "{start} is far from the bike at {bike}");
    let last = follow(&mut app, start).unwrap();
    assert!(is_in_a_building(&app, last), "they vanished in the street at {last}");
    assert!(last.distance(start) > 5.0);
}

#[test]
fn a_client_who_is_fed_up_walks_away_too() {
    let mut app = new_app();
    // A jolt in every step.
    for number in 0..200 {
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&mut LinearVelocity, With<Bike>>();
        for mut velocity in bikes.iter_mut(world) {
            velocity.y += if number % 2 == 0 { 6.0 } else { -6.0 };
        }
        app.update();
        if walker(&mut app).is_some() {
            break;
        }
    }
    let world = app.world_mut();
    assert_eq!(world.query::<&Client>().iter(world).count(), 0);
    let (_, start) = walker(&mut app).unwrap();
    assert_eq!(app.world().resource::<Purse>().wallet().cash, 0);
    let last = follow(&mut app, start).unwrap();
    assert!(is_in_a_building(&app, last), "they vanished in the street at {last}");
}

/// Whether someone who walks home is still there once the bike is far away.
fn stays(looks_at_them: bool) -> Option<bool> {
    let (mut app, _) = drop_the_client()?;
    wait_for_a_walker(&mut app)?;
    // They need a moment to get off, and nobody rides away meanwhile.
    (0..100).for_each(|_| app.update());
    let (_, there) = walker(&mut app)?;
    let away = there + Vec3::Z * 60.0;
    let to = if looks_at_them { there } else { there + Vec3::Z * 120.0 };
    app.world_mut()
        .spawn((Camera3d::default(), Transform::from_translation(away).looking_at(to, Vec3::Y)));
    put_the_bike(&mut app, away.x, away.z);
    (0..10).for_each(|_| app.update());
    Some(walker(&mut app).is_some())
}

#[test]
fn someone_far_away_is_only_gone_when_nobody_looks() {
    assert_eq!((stays(true), stays(false)), (Some(true), Some(false)));
}
