//! Six clients on the long bike, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bargain::Agreed,
    bike::{Bike, Controls, Fitted},
    client::{Client, Passenger},
    ground::Shape,
    moving::Brings,
    riders::{RidersPlugin, Traffic, Waving},
};
use benskin_sim::{bike_kind::BikeKind, relief::Relief, shop::Kit};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
/// A little longer than someone needs to get on, in frames.
const LONG_STOP: u32 = 80;

/// On flat ground, with one client on the bike and several people who wave.
fn new_app(kind: BikeKind) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidersPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(Controls { throttle: 0.0, steer: 0.0 })
        .insert_resource(Traffic { clients: 8, ..Traffic::EMPTY });
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Fitted, With<Bike>>();
    for mut fitted in bikes.iter_mut(world) {
        fitted.0 = Kit::default().on(kind);
    }
    hold(&mut app, 2);
    app
}

fn hold(app: &mut App, frames: u32) {
    (0..frames).for_each(|_| app.update());
}

/// Stops beside someone who waves, for as long as a client needs to get on.
fn stop_beside_someone(app: &mut App) {
    let world = app.world_mut();
    // A stranger would ride alone, so only people whom everybody knows wait here.
    // Someone with luggage would not get on beside others.
    let mut waving = world.query::<(&Waving, &Transform, &mut Passenger, Option<&Brings>)>();
    let next = waving
        .iter_mut(world)
        .find(|(waving, .., brings)| waving.waits() && !brings.is_some_and(Brings::something));
    let Some((_, place, mut who, _)) = next else { return };
    *who = Passenger::Grandfather;
    let at = place.translation.xz();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        place.translation = Vec3::new(at.x - 2.0, 0.55, at.y);
        velocity.0 = Vec3::ZERO;
    }
    hold(app, LONG_STOP);
}

/// The clients on the bike, and how far behind its middle each one sits, from the front to the back.
fn on_board(app: &mut App) -> Vec<(Entity, f32)> {
    let world = app.world_mut();
    let mut clients: Vec<_> = world
        .query_filtered::<(Entity, &Transform), With<Client>>()
        .iter(world)
        .map(|(client, place)| (client, place.translation.z))
        .collect();
    clients.sort_by(|one, other| one.1.total_cmp(&other.1));
    clients
}

fn filled(kind: BikeKind) -> App {
    let mut app = new_app(kind);
    for _ in 0..10 {
        stop_beside_someone(&mut app);
    }
    app
}

#[test]
fn six_clients_get_on_one_behind_the_other_and_nobody_else() {
    let mut app = filled(BikeKind::Giant);
    let clients = on_board(&mut app);
    assert_eq!(clients.len(), 6);
    for pair in clients.windows(2) {
        let apart = pair[1].1 - pair[0].1;
        assert!((0.25..0.35).contains(&apart), "{apart} m");
    }
    assert_eq!(on_board(&mut filled(BikeKind::Taxi)).len(), 2);
}

#[test]
fn everyone_agreed_on_a_fare_of_their_own() {
    let mut app = filled(BikeKind::Giant);
    let world = app.world_mut();
    let fares = world.query_filtered::<&Agreed, With<Client>>();
    let fares: Vec<_> = { fares }.iter(world).map(|agreed| agreed.fare().price).collect();
    // The first one was on the bike from the start.
    assert!(fares.len() >= 5 && fares.iter().all(|&price| price > 0), "{fares:?}");
}

#[test]
fn whoever_stays_keeps_their_place_and_the_next_one_takes_the_free_one() {
    let mut app = filled(BikeKind::Giant);
    let before = on_board(&mut app);
    let (gone, free) = before[2];
    app.world_mut().despawn(gone);
    hold(&mut app, 2);
    let stayed = on_board(&mut app);
    assert_eq!(stayed.len(), 5);
    assert!(stayed.iter().all(|it| before.contains(it)), "{stayed:?} after {before:?}");
    for _ in 0..3 {
        stop_beside_someone(&mut app);
    }
    let after = on_board(&mut app);
    assert_eq!((after.len(), after[2].1), (6, free));
}

/// How far the collider of the bike goes to the front and to the back.
fn reaches(app: &mut App) -> [f32; 2] {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Collider, With<Bike>>();
    bikes.single(world).map_or([0.0; 2], |body| {
        let around = body.aabb(Vec3::ZERO, Quat::IDENTITY, 0.0);
        [around.min.z, around.max.z]
    })
}

#[test]
fn only_the_back_of_the_bike_is_further_away() {
    let [usual, long] = [BikeKind::Taxi, BikeKind::Giant].map(|kind| reaches(&mut new_app(kind)));
    assert!((usual[0] - long[0]).abs() < 1e-3, "the front stays where it is");
    assert!((long[1] - usual[1] - BikeKind::Giant.longer()).abs() < 1e-3, "{long:?}");
}

#[test]
fn a_long_bike_has_a_usual_body_again_after_a_swap() {
    let mut app = new_app(BikeKind::Giant);
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Fitted, With<Bike>>();
    bikes.single_mut(world).unwrap().0 = Kit::default();
    hold(&mut app, 2);
    assert_eq!(reaches(&mut app), reaches(&mut new_app(BikeKind::Taxi)));
}
