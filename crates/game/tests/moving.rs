//! Takes people along who move house, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    client::{Client, Passenger},
    ground::Shape,
    moving::{Beyond, Event, Everyone, Fallen, Happened, Moves, Pile},
    purse::Purse,
    riders::{RidersPlugin, Traffic, Waving},
    rides::GoesTo,
    second_client::Asks,
};
use benskin_sim::{
    moving::{Luggage, Piece},
    relief::Relief,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
const STAY: Controls = Controls { throttle: 0.0, steer: 0.0 };
/// Longer than anything that the driver does while he stands, in frames.
const LONG_STOP: u32 = 80;

/// On flat ground, with one client on the bike, and one person who waves with this luggage.
fn new_app(luggage: Luggage) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidersPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(Everyone(Some(luggage)))
        .insert_resource(Traffic { clients: 1, ..Traffic::EMPTY });
    app.finish();
    app.cleanup();
    hold(&mut app, STAY, 3);
    let world = app.world_mut();
    // Strangers bring nothing.
    let who = only(world.query_filtered::<&Passenger, With<Waving>>().single(world));
    assert!(!who.is_stranger());
    app
}

fn hold(app: &mut App, controls: Controls, frames: u32) {
    app.insert_resource(controls);
    for _ in 0..frames {
        app.update();
    }
}

/// Puts the bike here, with this speed straight ahead.
fn put_the_bike(app: &mut App, at: Vec2, speed: f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        place.translation = Vec3::new(at.x, 0.55, at.y);
        velocity.0 = Vec3::NEG_Z * speed;
    }
}

fn next_to_the_one_who_waves(app: &mut App) -> Vec2 {
    let world = app.world_mut();
    let there = only(world.query_filtered::<&Transform, With<Waving>>().single(world));
    there.translation.xz() - Vec2::X * 2.0
}

fn count<Of: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Of>().iter(world).count()
}

fn leave_the_first_client(app: &mut App) {
    let world = app.world_mut();
    let client = only(world.query_filtered::<Entity, With<Client>>().single(world));
    world.despawn(client);
}

#[test]
fn the_things_stay_on_the_ground_until_the_client_sits() {
    let mut app = new_app(Luggage::Household);
    leave_the_first_client(&mut app);
    let there = next_to_the_one_who_waves(&mut app);
    put_the_bike(&mut app, there, 0.0);
    let pile = place_of_the_pile(&mut app);
    hold(&mut app, STAY, 20);
    assert_eq!(count::<Moves>(&mut app), 1);
    assert!(place_of_the_pile(&mut app).distance(pile) < 0.01, "nobody carries them along");
    hold(&mut app, STAY, 600);
    assert_eq!(count::<Pile>(&mut app), 0, "they are on the rack");
}

fn place_of_the_pile(app: &mut App) -> Vec3 {
    let world = app.world_mut();
    only(world.query_filtered::<&GlobalTransform, With<Pile>>().single(world)).translation()
}

/// The bike in the middle of the street, with someone and all their things.
fn moving_house(luggage: Luggage) -> App {
    let mut app = new_app(luggage);
    leave_the_first_client(&mut app);
    let there = next_to_the_one_who_waves(&mut app);
    put_the_bike(&mut app, there, 0.0);
    hold(&mut app, STAY, 3);
    assert_eq!(count::<Moves>(&mut app), 1);
    put_the_bike(&mut app, Vec2::new(0.0, -10.0), 0.0);
    hold(&mut app, STAY, 3);
    app
}

fn moves(app: &mut App) -> &Moves {
    let world = app.world_mut();
    only(world.query::<&Moves>().single(world))
}

/// What the query found, when there is exactly one.
fn only<T, E>(found: Result<T, E>) -> T {
    let Ok(found) = found else { unreachable!("there is exactly one") };
    found
}

/// Shakes the load until something falls.
fn shake_one_off(app: &mut App) {
    for _ in 0..20 {
        put_the_bike(app, Vec2::new(0.0, -10.0), 2.0);
        hold(app, Controls { throttle: 0.3, steer: 0.0 }, 1);
        put_the_bike(app, Vec2::new(0.0, -10.0), 0.0);
        hold(app, Controls { throttle: 0.3, steer: 0.0 }, 1);
        if count::<Fallen>(app) > 0 {
            return;
        }
    }
    unreachable!("nothing fell");
}

#[test]
fn someone_with_a_whole_room_never_shares_the_bike() {
    let mut app = new_app(Luggage::Household);
    let there = next_to_the_one_who_waves(&mut app);
    assert_eq!(count::<Pile>(&mut app), 1, "their things stand beside them");
    put_the_bike(&mut app, there, 0.0);
    hold(&mut app, STAY, LONG_STOP);
    assert_eq!((count::<Client>(&mut app), count::<Asks>(&mut app)), (1, 0));
    leave_the_first_client(&mut app);
    hold(&mut app, STAY, 3);
    assert_eq!(moves(&mut app).on_the_rack(), Luggage::Household.pieces());
}

#[test]
fn the_new_home_is_far_away() {
    let mut app = moving_house(Luggage::Suitcases);
    let world = app.world_mut();
    let to = only(world.query_filtered::<&GoesTo, With<Moves>>().single(world)).0;
    assert!(to.length() > 150.0, "{to}");
}

#[test]
fn a_thing_that_fell_is_picked_up_at_a_stop_beside_it() {
    let mut app = moving_house(Luggage::Suitcases);
    shake_one_off(&mut app);
    assert_eq!(moves(&mut app).missing(), [Piece::Suitcase]);
    put_the_bike(&mut app, Vec2::new(0.0, -60.0), 0.0);
    hold(&mut app, STAY, LONG_STOP);
    assert_eq!(count::<Fallen>(&mut app), 1, "too far to reach");
    let world = app.world_mut();
    let lies = only(world.query_filtered::<&Transform, With<Fallen>>().single(world));
    let lies = lies.translation;
    assert!(lies.y.abs() < 0.05, "it lies on the road: {lies}");
    put_the_bike(&mut app, lies.xz() + Vec2::X * 1.5, 0.0);
    hold(&mut app, STAY, LONG_STOP);
    assert_eq!(count::<Fallen>(&mut app), 0);
    assert_eq!(moves(&mut app).on_the_rack(), Luggage::Suitcases.pieces());
}

#[test]
fn the_load_leans_before_anything_falls_and_a_stop_ties_the_ropes() {
    let mut app = moving_house(Luggage::Household);
    let told = |app: &mut App| -> Vec<Event> {
        let mut messages = app.world_mut().resource_mut::<Messages<Happened>>();
        messages.drain().map(|it| it.event).collect()
    };
    for speed in [2.0, 0.0].into_iter().cycle().take(40) {
        put_the_bike(&mut app, Vec2::new(0.0, -10.0), speed);
        hold(&mut app, Controls { throttle: 0.3, steer: 0.0 }, 1);
        if told(&mut app).contains(&Event::Leans) {
            break;
        }
    }
    assert!(moves(&mut app).loose() >= 0.5, "{}", moves(&mut app).loose());
    assert_eq!(count::<Fallen>(&mut app), 0, "it only leans");
    let mut tied = false;
    for _ in 0..3 * LONG_STOP {
        hold(&mut app, STAY, 1);
        tied |= told(&mut app).contains(&Event::Tied);
    }
    assert!(tied);
    assert_eq!(moves(&mut app).loose(), 0.0);
}

/// The money for a move that ends at once, after this many things fell.
fn earned(luggage: Luggage, falls: usize) -> i64 {
    let mut app = moving_house(luggage);
    for _ in 0..falls {
        shake_one_off(&mut app);
    }
    let before = app.world().resource::<Purse>().wallet().total();
    let world = app.world_mut();
    let (client, to) = only(world.query_filtered::<(Entity, &GoesTo), With<Moves>>().single(world));
    let to = to.0;
    // Someone who goes to another town gets off at the gate here.
    world.entity_mut(client).remove::<Beyond>();
    put_the_bike(&mut app, to, 0.0);
    hold(&mut app, STAY, 5);
    assert_eq!(count::<Moves>(&mut app), 0, "they are home");
    app.world().resource::<Purse>().wallet().total() - before
}

#[test]
fn everyone_pays_at_home_and_less_for_a_lost_thing() {
    assert!(earned(Luggage::Pig, 0) > 0);
    let suitcases = earned(Luggage::Suitcases, 0);
    let lost = earned(Luggage::Suitcases, 1);
    assert!(lost < suitcases, "{lost} with one left, {suitcases} with both");
}

#[test]
fn a_pig_struggles_and_pulls_the_bike_aside() {
    let mut app = moving_house(Luggage::Pig);
    let mut widest: f32 = 0.0;
    for _ in 0..1_000 {
        hold(&mut app, Controls { throttle: 0.4, steer: 0.0 }, 1);
        let world = app.world_mut();
        for spin in world.query_filtered::<&AngularVelocity, With<Bike>>().iter(world) {
            widest = widest.max(spin.0.y.abs());
        }
    }
    assert!(widest > 0.05, "the bike turned at most {widest} rad/s");
}
