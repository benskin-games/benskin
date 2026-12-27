//! Someone and a heavy load in the blue tricycle with a box, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Fitted},
    client::{Client, Passenger},
    ground::Shape,
    moving::{Brings, Event, Everyone, Fallen, Happened, Moves},
    riders::{RidersPlugin, Traffic, Waving},
};
use benskin_sim::{bike_kind::BikeKind, moving::Luggage, relief::Relief, shop::Kit};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
/// A little longer than someone needs to get in, in frames.
const LONG_STOP: u32 = 90;
const MIDDLE: Vec2 = Vec2::new(0.0, -10.0);

/// On flat ground, with an empty bike and several people who wave.
fn new_app(kind: BikeKind, luggage: Option<Luggage>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidersPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(Controls { throttle: 0.0, steer: 0.0 })
        .insert_resource(Everyone(luggage))
        .insert_resource(Traffic { clients: 8, ..Traffic::EMPTY });
    app.finish();
    app.cleanup();
    app.update();
    ride(&mut app, kind);
    let world = app.world_mut();
    let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    clients.into_iter().for_each(|client| _ = world.despawn(client));
    hold(&mut app, 2);
    app
}

fn ride(app: &mut App, kind: BikeKind) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Fitted, With<Bike>>();
    bikes.iter_mut(world).for_each(|mut fitted| fitted.0 = Kit::default().on(kind));
}

fn hold(app: &mut App, frames: u32) {
    (0..frames).for_each(|_| app.update());
}

fn put_the_bike(app: &mut App, at: Vec2, speed: f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        place.translation = Vec3::new(at.x, 0.55, at.y);
        velocity.0 = Vec3::NEG_Z * speed;
    }
}

/// The bike in the middle of the street, with someone and all their things.
fn moving_house(kind: BikeKind, luggage: Luggage) -> App {
    let mut app = new_app(kind, Some(luggage));
    let world = app.world_mut();
    let mut waving = world.query::<(&Waving, &Transform, &mut Passenger)>();
    let mut next = waving
        .iter_mut(world)
        .filter(|(waving, _, who)| waving.waits() && !who.is_stranger() && !who.is_urgent());
    let Some((_, place, _)) = next.next() else { unreachable!("someone waits") };
    let at = place.translation.xz();
    put_the_bike(&mut app, at - Vec2::X * 2.0, 0.0);
    hold(&mut app, LONG_STOP);
    put_the_bike(&mut app, MIDDLE, 0.0);
    hold(&mut app, 3);
    assert_eq!(count::<Moves>(&mut app), 1, "they are on board");
    app
}

fn count<Of: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Of>().iter(world).count()
}

/// How many sudden stops the load bears before something falls.
fn bears(kind: BikeKind, luggage: Luggage) -> usize {
    let mut app = moving_house(kind, luggage);
    let stops = (0..200).position(|_| {
        for speed in [3.0, 0.0] {
            put_the_bike(&mut app, MIDDLE, speed);
            hold(&mut app, 1);
        }
        count::<Fallen>(&mut app) > 0
    });
    stops.unwrap_or(200)
}

#[test]
fn someone_sits_in_the_box_with_six_sacks_and_nobody_else_gets_in() {
    let mut app = moving_house(BikeKind::Cargo, Luggage::Sacks);
    let world = app.world_mut();
    let mut movers = world.query::<(&Moves, &Transform)>();
    let Ok((moves, place)) = movers.single(world) else { unreachable!("there is one client") };
    assert_eq!(moves.on_the_rack(), Luggage::Sacks.pieces());
    assert!((1.1..1.4).contains(&place.translation.z), "in front of the load: {place:?}");
    assert_eq!(count::<Client>(&mut app), 1);
}

#[test]
fn people_bring_heavy_things_only_while_the_driver_has_a_box() {
    let mut app = new_app(BikeKind::Taxi, None);
    let mut heavy = |kind: BikeKind| {
        ride(&mut app, kind);
        hold(&mut app, 2);
        let world = app.world_mut();
        let mut all = world.query::<&Brings>();
        let things = all.iter(world).filter_map(Brings::luggage);
        things.filter(|it| it.pieces().iter().any(|piece| piece.is_heavy())).count()
    };
    assert_eq!(heavy(BikeKind::Taxi), 0);
    assert!(heavy(BikeKind::Cargo) > 0);
    assert_eq!(heavy(BikeKind::Taxi), 0, "they change their mind with the bike");
}

#[test]
fn a_box_holds_a_load_better_than_ropes() {
    let [rack, own] = [BikeKind::Taxi, BikeKind::Cargo].map(|it| bears(it, Luggage::Household));
    assert!(own > 2 * rack && own < 200, "{own} sudden stops in the box, {rack} on the rack");
}

#[test]
fn a_pig_in_the_box_struggles_and_neither_falls_nor_steers() {
    let mut app = moving_house(BikeKind::Cargo, Luggage::Pig);
    let mut struggled = false;
    let mut widest: f32 = 0.0;
    for _ in 0..1_500 {
        put_the_bike(&mut app, MIDDLE, 0.0);
        hold(&mut app, 1);
        let world = app.world_mut();
        let mut told = world.resource_mut::<Messages<Happened>>();
        struggled |= told.drain().any(|it| it.event == Event::Struggles);
        for spin in world.query_filtered::<&AngularVelocity, With<Bike>>().iter(world) {
            widest = widest.max(spin.0.y.abs());
        }
    }
    assert!(struggled && widest < 0.05, "the tricycle turned at {widest} rad/s");
    assert_eq!(count::<Fallen>(&mut app), 0);
}
