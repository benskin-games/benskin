//! A client flees with the fare, and the player chases or rides on, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bargain::Agreed,
    bike::{Bike, Controls},
    bike_motion::BikeMotionPlugin,
    client::Client,
    ground::Shape,
    rides::Travels,
    runaway::{ChaseOver, Flees, Runner},
    runaway_view::RunawayViewPlugin,
    way_home::WalksHome,
};
use benskin_sim::{comfort::Mood, relief::Relief, riding::TOP_SPEED, runaway::End};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
const GENTLE: Controls = Controls { throttle: 0.4, steer: 0.0 };
const BRAKE: Controls = Controls { throttle: -1.0, steer: 0.0 };
const STAY: Controls = Controls { throttle: 0.0, steer: 0.0 };

/// Every end of a chase that the game announced.
#[derive(Resource, Default)]
struct Heard(Vec<ChaseOver>);

fn hear(mut over: MessageReader<ChaseOver>, mut heard: ResMut<Heard>) {
    heard.0.extend(over.read().copied());
}

/// On flat ground, so the road never loses the client. The first client plans to flee.
fn new_app() -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .add_plugins((BikeMotionPlugin, RunawayViewPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()))
        .init_resource::<Heard>()
        .add_systems(Last, hear);
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let client = world.query_filtered::<Entity, With<Client>>().iter(world).next();
    if let Some(client) = client {
        world.entity_mut(client).remove::<Travels>().insert(Flees::default());
    }
    app
}

fn hold(app: &mut App, controls: Controls, frames: u32) {
    app.insert_resource(controls);
    for _ in 0..frames {
        app.update();
    }
}

fn count<Kind: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Kind>().iter(world).count()
}

fn bike(app: &mut App) -> Option<(Transform, f32)> {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
    let (place, velocity) = bikes.single(world).ok()?;
    Some((*place, velocity.length()))
}

fn shows_the_clue(app: &mut App) -> bool {
    let world = app.world_mut();
    world.query::<&Flees>().iter(world).any(|flees| flees.clue().is_some())
}

/// Rides until the first client shows the clue.
fn warned() -> Option<App> {
    let mut app = new_app();
    for _ in 0..3_000 {
        hold(&mut app, GENTLE, 1);
        if shows_the_clue(&mut app) {
            return Some(app);
        }
    }
    None
}

/// Stops until the client who showed the clue has jumped off.
fn fled() -> Option<App> {
    fled_with_the_price().map(|(app, _)| app)
}

/// The same, with what the client agreed to pay.
fn fled_with_the_price() -> Option<(App, i64)> {
    let mut app = warned()?;
    let world = app.world_mut();
    let price = world.query::<&Agreed>().single(world).ok()?.fare().price;
    hold(&mut app, GENTLE, 180);
    for _ in 0..300 {
        let stopped = bike(&mut app)?.1 < 0.1;
        hold(&mut app, if stopped { STAY } else { BRAKE }, 1);
        if count::<Runner>(&mut app) == 1 {
            return Some((app, price));
        }
    }
    None
}

fn sit_another_client(app: &mut App) {
    let world = app.world_mut();
    let bike = world.query_filtered::<Entity, With<Bike>>().iter(world).next();
    if let Some(bike) = bike {
        world.entity_mut(bike).with_child((Client::default(), Transform::default()));
    }
}

/// `None` once the other client got off.
fn other_client(app: &mut App) -> Option<Mood> {
    let world = app.world_mut();
    world.query::<&Client>().single(world).ok().map(Client::mood)
}

/// Steers at the runner, no faster than `close_speed` once near them, until the chase is over.
fn chase(app: &mut App, close_speed: f32) -> Option<ChaseOver> {
    for _ in 0..1_500 {
        let (bike, _) = bike(app)?;
        let world = app.world_mut();
        let mut runners = world.query_filtered::<&Transform, With<Runner>>();
        let to = runners.single(world).ok()?.translation - bike.translation;
        let steer = (-bike.right().dot(to)).atan2(bike.forward().dot(to)).clamp(-1.0, 1.0);
        let throttle = if to.length() < 12.0 { close_speed / TOP_SPEED } else { 1.0 };
        hold(app, Controls { throttle, steer }, 1);
        if let [over] = app.world().resource::<Heard>().0[..] {
            return Some(over);
        }
    }
    None
}

#[test]
fn the_client_stays_until_the_bike_stops_and_shows_a_clue_first() {
    let mut app = warned().unwrap();
    hold(&mut app, GENTLE, 400);
    assert_eq!((count::<Client>(&mut app), count::<Runner>(&mut app)), (1, 0));
    let mut app = fled().unwrap();
    assert_eq!((count::<Client>(&mut app), count::<Runner>(&mut app)), (0, 1));
}

/// How far the client leans out, in radians.
fn lean(app: &mut App) -> f32 {
    let world = app.world_mut();
    let mut clients = world.query_filtered::<&Transform, With<Client>>();
    clients.single(world).map_or(f32::NAN, |client| client.up().angle_between(Vec3::Y))
}

/// The motion of the bike also places the client, and must not hide the clue.
#[test]
fn the_player_sees_the_client_lean_out_as_long_as_the_clue_lasts() {
    let mut app = new_app();
    hold(&mut app, GENTLE, 60);
    assert!(lean(&mut app) < 0.2, "{}", lean(&mut app));
    let mut app = warned().unwrap();
    for _ in 0..120 {
        hold(&mut app, GENTLE, 1);
        assert!((0.25..0.8).contains(&lean(&mut app)), "{}", lean(&mut app));
    }
}

#[test]
fn a_player_who_slows_down_near_the_runner_gets_the_fare_back() {
    let (mut app, price) = fled_with_the_price().unwrap();
    let over = chase(&mut app, 7.0).unwrap();
    assert!(price > 0);
    assert_eq!((over.end, over.outcome.recovered), (End::Caught, price));
}

#[test]
fn a_player_who_charges_loses_the_runner_within_twenty_seconds() {
    let mut app = fled().unwrap();
    let over = chase(&mut app, TOP_SPEED).unwrap();
    assert_eq!((over.end, over.outcome.recovered), (End::Gone, 0));
    assert!(over.outcome.delay <= 20, "the chase took {} s", over.outcome.delay);
}

#[test]
fn a_player_who_rides_on_lets_the_client_go_and_nobody_stays_behind() {
    let mut app = fled().unwrap();
    hold(&mut app, Controls { throttle: 1.0, steer: 0.0 }, 600);
    let heard = &app.world().resource::<Heard>().0;
    assert!(matches!(heard[..], [ChaseOver { end: End::Gone, .. }]), "{heard:?}");
    assert_eq!((count::<Runner>(&mut app), count::<WalksHome>(&mut app)), (0, 0));
}

/// Whether the runner walks home within this many frames, in place of running.
fn walks_home(app: &mut App, frames: u32) -> bool {
    (0..frames).any(|_| {
        hold(app, STAY, 1);
        (count::<Runner>(app), count::<WalksHome>(app)) == (0, 1)
    })
}

#[test]
fn a_runner_who_got_away_walks_home_in_the_end() {
    let mut app = fled().unwrap();
    // It sees the whole street, so nobody is gone from it.
    app.world_mut().spawn((Camera3d::default(), Transform::from_xyz(0.0, 2.0, 1_000.0)));
    assert!(walks_home(&mut app, 3_000));
}

#[test]
fn a_runner_who_was_caught_catches_their_breath_and_walks_home() {
    let mut app = fled().unwrap();
    assert_eq!(chase(&mut app, 7.0).unwrap().end, End::Caught);
    hold(&mut app, BRAKE, 60);
    assert_eq!((count::<Runner>(&mut app), count::<WalksHome>(&mut app)), (1, 0));
    assert!(walks_home(&mut app, 600));
}

#[test]
fn letting_go_costs_the_other_client_nothing() {
    let mut app = fled().unwrap();
    sit_another_client(&mut app);
    hold(&mut app, STAY, 600);
    assert_eq!(other_client(&mut app), Some(Mood::Calm));
}
