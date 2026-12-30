//! Clients in the yellow tricycle, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Fitted},
    client::{Client, Passenger},
    ground::Shape,
    moving::Brings,
    riders::{RidersPlugin, Traffic, Waving},
};
use benskin_sim::{bike_kind::BikeKind, relief::Relief, shop::Kit};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
/// A little longer than someone needs to get in, in frames.
const LONG_STOP: u32 = 90;

/// On flat ground, with one client in the vehicle and several people who wave.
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

/// Stops beside someone who waves, for as long as a client needs to get in.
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

/// Where the clients sit, seen from the vehicle, from its left to its right.
fn on_board(app: &mut App) -> Vec<Vec3> {
    let world = app.world_mut();
    let mut clients = world.query_filtered::<&Transform, With<Client>>();
    let mut places: Vec<_> = clients.iter(world).map(|place| place.translation).collect();
    places.sort_by(|one, other| one.x.total_cmp(&other.x));
    places
}

#[test]
fn three_clients_sit_side_by_side_and_nobody_else_gets_in() {
    let mut app = new_app(BikeKind::Keke);
    for _ in 0..6 {
        stop_beside_someone(&mut app);
    }
    let places = on_board(&mut app);
    assert_eq!(places.len(), 3, "{places:?}");
    for pair in places.windows(2) {
        assert!((0.3..0.4).contains(&(pair[1].x - pair[0].x)), "{places:?}");
        assert!((pair[1].z - pair[0].z).abs() < 1e-3, "{places:?}");
    }
}

#[test]
fn its_body_is_as_wide_as_its_cabin() {
    let [bike, tricycle] = [BikeKind::Taxi, BikeKind::Keke].map(|kind| {
        let mut app = new_app(kind);
        let world = app.world_mut();
        let mut bodies = world.query_filtered::<&Collider, With<Bike>>();
        bodies.single(world).unwrap().aabb(Vec3::ZERO, Quat::IDENTITY, 0.0)
    });
    let wide = tricycle.max.x - tricycle.min.x;
    assert!((wide - BikeKind::Keke.width()).abs() < 0.05, "{wide} m");
    assert!(wide > bike.max.x - bike.min.x);
    assert!(tricycle.max.z > bike.max.z, "its bench is behind the seat of a bike");
}
