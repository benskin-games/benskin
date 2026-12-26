//! Strangers and bandits on the street, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bargain::Agreed,
    bike::{Bike, Controls},
    client::{Client, Passenger, RideLost},
    ground::Shape,
    purse::Purse,
    riders::{RidersPlugin, Traffic, Waving},
    rides::{GoesTo, Travels},
    seeds::Seeds,
    strangers::{Cast, OnBoard, Robbed, Says, SecondBike},
    way_home::WalksHome,
};
use benskin_sim::{
    bandit::{Clues, Stranger},
    relief::Relief,
    seeds::Seeds as Rule,
    story::Moment,
    tariffs::Tariffs,
    wallet::Wallet,
};
use bevy::{ecs::query::QuerySingleError, prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
const SECOND: u32 = 63;
const NO_CLUE: Clues = Clues { vague: false, never_bargains: false, followed: false };
const EVERY_CLUE: Clues = Clues { vague: true, never_bargains: true, followed: true };
const CASH: i64 = 2_000;

/// What the strangers said, and how often a bandit robbed the driver or a client was lost.
#[derive(Resource, Default)]
struct Heard {
    said: Vec<Moment>,
    robbed: usize,
    lost: usize,
}

/// On flat ground, with an empty seat, some cash, and one person beside the road: this stranger.
fn new_app(is_bandit: bool, clues: Clues) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidersPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(Traffic { clients: 1, ..Traffic::EMPTY })
        .insert_resource(Cast(Some(Stranger { is_bandit, clues })))
        .init_resource::<Heard>()
        .add_systems(Last, listen);
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    clients.into_iter().for_each(|client| _ = world.despawn(client));
    let waits = &mut world.query_filtered::<&mut Passenger, With<Waving>>();
    *the_only(waits.single_mut(world)) = Passenger::ManInCap;
    world.resource_mut::<Purse>().update(|wallet| *wallet = Wallet { cash: CASH, mobile: 0 });
    app
}

fn listen(
    mut heard: ResMut<Heard>,
    mut says: MessageReader<Says>,
    mut robbed: MessageReader<Robbed>,
    mut lost: MessageReader<RideLost>,
) {
    heard.said.extend(says.read().map(|said| said.moment));
    heard.robbed += robbed.read().count();
    heard.lost += lost.read().count();
}

fn heard(app: &App) -> &Heard {
    app.world().resource::<Heard>()
}

fn cash(app: &App) -> i64 {
    app.world().resource::<Purse>().wallet().total()
}

fn stay(app: &mut App, frames: u32) {
    app.insert_resource(Controls { throttle: 0.0, steer: 0.0 });
    for _ in 0..frames {
        app.update();
    }
}

/// There is always one of them.
fn the_only<T>(found: Result<T, QuerySingleError>) -> T {
    found.unwrap_or_else(|error| unreachable!("{error}"))
}

/// Puts the bike at rest here.
fn put_the_bike(app: &mut App, at: Vec2) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        *place = Transform::from_xyz(at.x, 0.55, at.y);
        velocity.0 = Vec3::ZERO;
    }
}

/// Moves the bike along a straight line, up to 8 m/s, whatever is in the way, then lets it rest.
fn ride_to(app: &mut App, to: Vec2) {
    const STEP: f32 = FRAME.as_secs_f32();
    let world = app.world_mut();
    let bikes = &mut world.query_filtered::<(Entity, &Transform), With<Bike>>();
    let (bike, from) = the_only(bikes.single(world).map(|(bike, from)| (bike, *from)));
    world.entity_mut(bike).insert(ColliderDisabled);
    let way = to - from.translation.xz();
    let ahead = Vec3::new(way.x, 0.0, way.y).normalize_or(Vec3::NEG_Z);
    let (length, mut ridden, mut speed) = (way.length(), 0.0_f32, 0.0_f32);
    while ridden < length {
        // A soft start and a soft stop: a client minds the hard ones.
        speed = (speed + 0.1).min(8.0).min((8.0 * (length - ridden)).sqrt().max(0.3));
        ridden = (ridden + speed * STEP).min(length);
        let at = from.translation.xz() + way * (ridden / length);
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
        let (mut place, mut velocity) = the_only(bikes.single_mut(world));
        *place = Transform::from_xyz(at.x, 0.55, at.y).looking_to(ahead, Vec3::Y);
        velocity.0 = ahead * speed;
        app.update();
        calm(app);
    }
    app.world_mut().entity_mut(bike).remove::<ColliderDisabled>();
}

/// These clients do not mind the corners.
fn calm(app: &mut App) {
    let world = app.world_mut();
    world.query::<&mut Client>().iter_mut(world).for_each(|mut client| *client = Client::default());
}

fn waits_at(app: &mut App) -> Vec2 {
    let world = app.world_mut();
    the_only(world.query_filtered::<&Transform, With<Waving>>().single(world)).translation.xz()
}

fn count<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<T>>().iter(world).count()
}

fn goes_to(app: &mut App) -> Vec2 {
    let world = app.world_mut();
    the_only(world.query::<&GoesTo>().single(world)).0
}

/// Both ends of the normal way on the map.
fn line(app: &mut App) -> (Vec2, Vec2) {
    let world = app.world_mut();
    let line = the_only(world.query::<&Agreed>().single(world)).line();
    (line[0], line[line.len() - 1])
}

/// The stranger gets on, and the bike is on the road.
fn pick_up(app: &mut App) {
    let there = waits_at(app);
    put_the_bike(app, there - Vec2::X * 2.0 * there.x.signum());
    stay(app, 3 * SECOND);
    assert_eq!(count::<OnBoard>(app), 1);
}

#[test]
fn a_stranger_talks_before_they_get_on_so_the_driver_can_ride_on() {
    let mut app = new_app(true, EVERY_CLUE);
    let there = waits_at(&mut app);
    put_the_bike(&mut app, there - Vec2::X * 2.0 * there.x.signum());
    stay(&mut app, SECOND);
    assert_eq!(count::<Client>(&mut app), 0);
    assert_eq!(heard(&app).said, [Moment::Destination]);
    put_the_bike(&mut app, there + Vec2::Y * 40.0);
    stay(&mut app, 4 * SECOND);
    assert_eq!((count::<Client>(&mut app), cash(&app)), (0, CASH));
}

#[test]
fn a_stranger_without_a_clue_says_nothing_and_pays() {
    let mut app = new_app(false, NO_CLUE);
    pick_up(&mut app);
    assert_eq!(heard(&app).said, []);
    let to = goes_to(&mut app);
    // Someone who plans to flee is not the point here.
    let world = app.world_mut();
    if world.query::<&Travels>().iter(world).next().is_none() {
        return;
    }
    let fare = world.query::<&Agreed>().single(world).unwrap().fare();
    ride_to(&mut app, to);
    stay(&mut app, 10);
    let tariffs = Tariffs::shipped().unwrap();
    let earned = fare.price + fare.tip - tariffs.costs.fuel_per_ride;
    assert_eq!((count::<Client>(&mut app), cash(&app)), (0, CASH + earned));
}

#[test]
fn a_bandit_shows_each_clue_then_robs_without_a_fight() {
    let mut app = new_app(true, EVERY_CLUE);
    // From about one place in fifteen, no other dark place lies further on. In this game one does.
    app.insert_resource(Seeds(Rule::of_game(1)));
    pick_up(&mut app);
    let first = goes_to(&mut app);
    assert_eq!(line(&mut app).1, first, "the map keeps the second place a secret");
    ride_to(&mut app, first);
    let then = goes_to(&mut app);
    assert_ne!(first, then, "someone vague names another place");
    assert_eq!(line(&mut app), (first, then));
    assert_eq!(count::<Travels>(&mut app), 0, "a bandit holds no fare up");
    ride_to(&mut app, then);
    stay(&mut app, 10);
    let said = [Moment::Destination, Moment::Fare, Moment::SecondBike, Moment::Destination];
    let heard = heard(&app);
    assert_eq!((heard.said.as_slice(), heard.robbed, heard.lost), (&said[..], 1, 0));
    let costs = Tariffs::shipped().unwrap().costs;
    assert_eq!(cash(&app), -costs.repair - costs.fuel_per_ride);
    assert_eq!((count::<Client>(&mut app), count::<SecondBike>(&mut app)), (0, 0));
}

#[test]
fn a_bandit_gets_off_at_a_lit_crossroads_and_takes_nothing() {
    let mut app = new_app(true, NO_CLUE);
    pick_up(&mut app);
    ride_to(&mut app, Vec2::new(0.0, 60.0));
    ride_to(&mut app, Vec2::new(0.0, 85.0));
    stay(&mut app, 10);
    let fuel = Tariffs::shipped().unwrap().costs.fuel_per_ride;
    assert_eq!((heard(&app).said.as_slice(), heard(&app).lost), (&[Moment::Rerouted][..], 0));
    assert_eq!((count::<Client>(&mut app), cash(&app)), (0, CASH - fuel));
    assert_eq!(count::<WalksHome>(&mut app), 1);
}

#[test]
fn a_stop_at_the_side_of_the_road_lets_a_stranger_off() {
    for is_bandit in [true, false] {
        let mut app = new_app(is_bandit, NO_CLUE);
        pick_up(&mut app);
        let there = waits_at(&mut app);
        let away = if there.y > -30.0 { -30.0 } else { 30.0 };
        let side = Vec2::new(3.6, there.y + away);
        // Not the place where they go, and not a lit crossroads.
        ride_to(&mut app, side);
        stay(&mut app, 3 * SECOND);
        let fuel = Tariffs::shipped().unwrap().costs.fuel_per_ride;
        assert_eq!((count::<Client>(&mut app), cash(&app)), (0, CASH - fuel), "{is_bandit}");
        // Only an honest client is angry.
        assert_eq!(heard(&app).lost, usize::from(!is_bandit));
    }
}

#[test]
fn the_second_bike_comes_close_and_leaves_once_the_bandit_is_gone() {
    let mut app = new_app(true, Clues { followed: true, ..NO_CLUE });
    pick_up(&mut app);
    ride_to(&mut app, Vec2::new(0.0, -260.0));
    ride_to(&mut app, Vec2::new(0.0, -380.0));
    let world = app.world_mut();
    let bike = *world.query_filtered::<&Transform, With<Bike>>().single(world).unwrap();
    let second = *world.query_filtered::<&Transform, With<SecondBike>>().single(world).unwrap();
    let away = second.translation.distance(bike.translation);
    assert!((3.0..5.0).contains(&away), "{away} m away");
    // The side of the road, which bends to the right up there.
    ride_to(&mut app, Vec2::new(7.8, -400.0));
    stay(&mut app, 14 * SECOND);
    assert_eq!((count::<Client>(&mut app), count::<SecondBike>(&mut app)), (0, 0));
}

#[test]
fn a_stranger_rides_alone() {
    let mut app = new_app(false, NO_CLUE);
    let bike = the_only(app.world_mut().query_filtered::<Entity, With<Bike>>().single(app.world()));
    app.world_mut().spawn((Client::default(), Passenger::Grandfather, ChildOf(bike)));
    let there = waits_at(&mut app);
    let beside = there - Vec2::X * 2.0 * there.x.signum();
    put_the_bike(&mut app, beside);
    stay(&mut app, 4 * SECOND);
    assert_eq!(count::<OnBoard>(&mut app), 0, "someone else sits there");
}
