//! Takes a second client along, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bargain::Agreed,
    bike::{Bike, Controls},
    client::{Client, Passenger},
    ground::Shape,
    purse::Purse,
    riders::{RidersPlugin, Traffic, Waving},
    rides::{GoesTo, Patience, Travels},
    second_client::{Asks, Seat},
    weather::Day,
};
use benskin_sim::{
    comfort::Mood,
    relief::Relief,
    tariffs::Tariffs,
    wallet::Wallet,
    weather::{Sky, Weather},
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
const STAY: Controls = Controls { throttle: 0.0, steer: 0.0 };
/// A little longer than someone needs to get on, in frames.
const LONG_STOP: u32 = 80;

/// On flat ground, with one client on the bike and one person who waves.
fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidersPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(Traffic { clients: 1, ..Traffic::EMPTY });
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn hold(app: &mut App, controls: Controls, frames: u32) {
    app.insert_resource(controls);
    for _ in 0..frames {
        app.update();
    }
}

/// Puts the bike at rest here.
fn put_the_bike(app: &mut App, at: Vec2) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        place.translation = Vec3::new(at.x, 0.55, at.y);
        velocity.0 = Vec3::ZERO;
    }
}

fn next_to_the_one_who_waves(app: &mut App) -> Option<Vec2> {
    let world = app.world_mut();
    let there = world.query_filtered::<&Transform, With<Waving>>().single(world).ok()?;
    Some(there.translation.xz() - Vec2::X * 2.0)
}

/// The clients on the bike, from the first to the last who got on.
fn on_board(app: &mut App) -> Vec<(Entity, Mood, Vec3)> {
    let world = app.world_mut();
    let mut clients: Vec<_> = world
        .query::<(Entity, &Client, &Transform)>()
        .iter(world)
        .map(|(entity, client, place)| (entity, client.mood(), place.translation))
        .collect();
    clients.sort_by(|one, other| one.2.z.total_cmp(&other.2.z));
    clients
}

fn asked(app: &mut App) -> Option<Vec2> {
    let world = app.world_mut();
    world.query::<&Asks>().iter(world).next().map(|asks| asks.0)
}

fn wallet(app: &App) -> Wallet {
    app.world().resource::<Purse>().wallet()
}

/// The bike with two honest clients, far from both places.
fn with_two() -> Option<(App, [Entity; 2])> {
    let mut app = new_app();
    let there = next_to_the_one_who_waves(&mut app)?;
    put_the_bike(&mut app, there);
    hold(&mut app, STAY, LONG_STOP);
    // The second one needs a moment to sit, and the bike waits.
    hold(&mut app, STAY, 400);
    let [first, second] = on_board(&mut app)[..] else { return None };
    for (client, to) in [(first.0, Vec2::new(0.0, 60.0)), (second.0, Vec2::new(0.0, -200.0))] {
        app.world_mut().entity_mut(client).insert((GoesTo(to), Travels::default()));
    }
    Some((app, [first.0, second.0]))
}

#[test]
fn a_second_client_gets_on_after_a_stop_and_not_during_a_short_one() {
    let mut app = new_app();
    let there = next_to_the_one_who_waves(&mut app).unwrap();
    put_the_bike(&mut app, there);
    hold(&mut app, STAY, 30);
    assert_eq!(on_board(&mut app).len(), 1, "half a second is only a stop");
    hold(&mut app, STAY, LONG_STOP);
    let clients = on_board(&mut app);
    assert_eq!(clients.len(), 2);
    assert!(clients[1].2.z - clients[0].2.z > 0.2, "they sit in each other: {clients:?}");
    let world = app.world_mut();
    assert_eq!(world.query::<(&GoesTo, &Patience)>().iter(world).count(), 2);
}

fn price(app: &mut App) -> Option<i64> {
    let world = app.world_mut();
    let mut waiting = world.query_filtered::<&Agreed, With<Asks>>();
    waiting.iter(world).next().map(|agreed| agreed.fare().price)
}

#[test]
fn whoever_waves_shows_their_place_first_and_then_goes_there() {
    let mut app = new_app();
    let first = on_board(&mut app)[0].0;
    let there = next_to_the_one_who_waves(&mut app).unwrap();
    put_the_bike(&mut app, there + Vec2::Y * 100.0);
    hold(&mut app, STAY, 2);
    assert_eq!(asked(&mut app), None, "too far to ask");
    put_the_bike(&mut app, there + Vec2::Y * 30.0);
    hold(&mut app, STAY, 2);
    let wanted = asked(&mut app).unwrap();
    put_the_bike(&mut app, there);
    hold(&mut app, STAY, LONG_STOP);
    // Who has a full bag sits at the back, so the place on the seat does not tell who came last.
    let clients = on_board(&mut app);
    let second = clients.iter().map(|client| client.0).find(|client| *client != first).unwrap();
    assert_eq!(app.world().get::<GoesTo>(second), Some(&GoesTo(wanted)));
    assert_eq!(asked(&mut app), None);
}

#[test]
fn an_empty_bike_hears_the_price_which_follows_the_weather_until_they_sit() {
    let mut app = new_app();
    let there = next_to_the_one_who_waves(&mut app).unwrap();
    for (client, ..) in on_board(&mut app) {
        app.world_mut().entity_mut(client).despawn();
    }
    // Someone who has time, so that the price has room to rise.
    let world = app.world_mut();
    let mut waving = world.query_filtered::<&mut Passenger, With<Waving>>();
    waving.iter_mut(world).for_each(|mut who| *who = Passenger::Grandfather);
    app.insert_resource(Day::under(Sky::always(Weather::Dry)));
    put_the_bike(&mut app, there + Vec2::Y * 30.0);
    hold(&mut app, STAY, 2);
    let dry = price(&mut app).unwrap();
    app.insert_resource(Day::under(Sky::always(Weather::Rain)));
    hold(&mut app, STAY, 2);
    let wet = price(&mut app).unwrap();
    assert!(wet > dry, "{dry} FCFA dry, {wet} FCFA in the rain");
    put_the_bike(&mut app, there);
    hold(&mut app, STAY, LONG_STOP);
    let client = on_board(&mut app)[0].0;
    let price = |app: &App| app.world().get::<Agreed>(client).unwrap().fare().price;
    assert_eq!(price(&app), wet);
    app.insert_resource(Day::under(Sky::always(Weather::Dry)));
    hold(&mut app, STAY, 2);
    assert_eq!(price(&app), wet, "nobody bargains again on the way");
}

/// Stops at the place of one client and then of the other, and returns the money after each stop.
fn stops_at(places: [f32; 2]) -> Option<[(i64, usize); 2]> {
    let (mut app, _) = with_two()?;
    Some(places.map(|z| {
        put_the_bike(&mut app, Vec2::new(0.0, z));
        hold(&mut app, STAY, 3);
        (wallet(&app).total(), on_board(&mut app).len())
    }))
}

#[test]
fn both_clients_pay_whoever_gets_off_first() {
    let fuel = Tariffs::shipped().unwrap().costs.fuel_per_ride;
    let (app, clients) = with_two().unwrap();
    let [first, second] = clients.map(|client| {
        let fare = app.world().get::<Agreed>(client).unwrap().fare();
        fare.price + fare.tip - fuel
    });
    assert_ne!(first, second, "the test cannot tell them apart");
    for (places, ride) in [([60.0, -200.0], first), ([-200.0, 60.0], second)] {
        assert_eq!(stops_at(places), Some([(ride, 1), (first + second, 0)]), "{places:?}");
    }
}

#[test]
fn the_client_who_stays_has_the_seat_alone_again() {
    let alone = on_board(&mut new_app())[0].2;
    let (mut app, [_, second]) = with_two().unwrap();
    assert_ne!(on_board(&mut app)[1].2, alone);
    put_the_bike(&mut app, Vec2::new(0.0, 60.0));
    hold(&mut app, STAY, 4);
    let clients = on_board(&mut app);
    assert_eq!(clients.len(), 1);
    assert_eq!((clients[0].0, clients[0].2), (second, alone));
    assert_eq!(app.world().get::<Seat>(second), Some(&Seat::default()));
}

#[test]
fn a_full_bag_goes_behind_the_other_client() {
    let (mut app, [first, second]) = with_two().unwrap();
    for (client, who) in [(first, Passenger::LateStudent), (second, Passenger::Grandfather)] {
        app.world_mut().entity_mut(client).insert(who);
    }
    hold(&mut app, STAY, 3);
    let clients = on_board(&mut app);
    assert_eq!([clients[0].0, clients[1].0], [second, first]);
}

#[test]
fn the_bike_waits_until_the_second_client_sits() {
    let mut app = new_app();
    let there = next_to_the_one_who_waves(&mut app).unwrap();
    put_the_bike(&mut app, there);
    hold(&mut app, STAY, LONG_STOP);
    assert_eq!(on_board(&mut app).len(), 2);
    let place = |app: &mut App| {
        let world = app.world_mut();
        world.query_filtered::<&Transform, With<Bike>>().single(world).unwrap().translation
    };
    let before = place(&mut app);
    let full = Controls { throttle: 1.0, steer: 0.0 };
    hold(&mut app, full, 30);
    assert!(place(&mut app).distance(before) < 0.1, "it rides while someone gets on");
    hold(&mut app, full, 500);
    assert!(place(&mut app).distance(before) > 5.0, "it waits for ever");
}

#[test]
fn two_clients_brake_later_than_one() {
    let speed = |app: &mut App| {
        let world = app.world_mut();
        world.query_filtered::<&LinearVelocity, With<Bike>>().single(world).unwrap().length()
    };
    // A sudden start would shake the clients off.
    let speed_lost = |app: &mut App, clients: usize| {
        put_the_bike(app, Vec2::new(0.0, -10.0));
        hold(app, Controls { throttle: 1.0, steer: 0.0 }, 130);
        let before = speed(app);
        hold(app, Controls { throttle: -1.0, steer: 0.0 }, 15);
        assert_eq!(on_board(app).len(), clients);
        before - speed(app)
    };
    let (mut two, _) = with_two().unwrap();
    let (one, two) = (speed_lost(&mut new_app(), 1), speed_lost(&mut two, 2));
    assert!(0.6 * one < two && two < 0.95 * one, "one client: {one} m/s, two: {two} m/s");
}
