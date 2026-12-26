//! Earns, deposits and pays money on the street, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bargain::Agreed,
    bike::{Bike, Controls},
    client::{Client, RideLost},
    counter::AtTheCounter,
    ground::{Shape, Town},
    on_foot::{ChangeSeat, HEIGHT, OnFoot},
    purse::{KIOSK, Purse},
    riders::{RidersPlugin, Traffic, Waving},
    rides::{GoesTo, Travels},
    runaway::{ChaseOver, Prices},
    weather::Day,
};
use benskin_sim::{
    comfort::Mood, map::BuildingKind, passenger::RunawayOutcome, relief::Relief, runaway::End,
    tariffs::Tariffs, wallet::Wallet,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
const STAY: Controls = Controls { throttle: 0.0, steer: 0.0 };
const GENTLE: Controls = Controls { throttle: 0.4, steer: 0.0 };
const BRAKE: Controls = Controls { throttle: -1.0, steer: 0.0 };

/// On flat ground, with these people beside the road and no other rider.
fn new_app(clients: u8, tariffs: Tariffs) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidersPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(Prices(tariffs))
        .insert_resource(Traffic { clients, ..Traffic::EMPTY });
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

fn wallet(app: &App) -> Wallet {
    app.world().resource::<Purse>().wallet()
}

/// Puts the bike at rest here.
fn put_the_bike(app: &mut App, x: f32, z: f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        place.translation = Vec3::new(x, 0.55, z);
        velocity.0 = Vec3::ZERO;
    }
}

fn moods(app: &mut App) -> Vec<Mood> {
    let world = app.world_mut();
    world.query::<&Client>().iter(world).map(Client::mood).collect()
}

fn nobody_rides(app: &mut App) {
    let world = app.world_mut();
    let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    clients.into_iter().for_each(|client| _ = world.despawn(client));
}

/// What the only client on the bike agreed to pay when calm.
fn agreed(app: &mut App) -> Option<i64> {
    let world = app.world_mut();
    let fare = world.query_filtered::<&Agreed, With<Client>>().single(world).ok()?.fare();
    Some(fare.price + fare.tip)
}

#[test]
fn a_calm_client_pays_in_cash_at_the_first_stop_after_the_ride() {
    let tariffs = Tariffs::shipped().unwrap();
    let mut app = new_app(0, tariffs.clone());
    let agreed = agreed(&mut app).unwrap();
    let mut arrived = false;
    for _ in 0..3_000 {
        hold(&mut app, GENTLE, 1);
        let world = app.world_mut();
        arrived = world.query::<&Travels>().iter(world).any(Travels::has_arrived);
        if arrived {
            break;
        }
    }
    assert!(arrived);
    assert_eq!(moods(&mut app), [Mood::Calm]);
    assert_eq!(wallet(&app), Wallet::default());
    hold(&mut app, BRAKE, 40);
    let earned = agreed - tariffs.costs.fuel_per_ride;
    assert_eq!(wallet(&app), Wallet { cash: earned, mobile: 0 });
    assert!(moods(&mut app).is_empty());
}

#[test]
fn someone_who_waves_gets_on_at_once_when_nobody_else_is_on_the_bike() {
    let mut app = new_app(1, Tariffs::shipped().unwrap());
    let world = app.world_mut();
    let there = world.query_filtered::<&Transform, With<Waving>>().single(world).unwrap();
    let Vec3 { x, z, .. } = there.translation;
    put_the_bike(&mut app, x - 2.0, z);
    hold(&mut app, STAY, 20);
    let waits = |app: &mut App| {
        let world = app.world_mut();
        world.query::<&Waving>().iter(world).filter(|waving| waving.waits()).count()
    };
    assert_eq!(
        (moods(&mut app).len(), waits(&mut app)),
        (1, 1),
        "a short stop takes no second client"
    );

    nobody_rides(&mut app);
    hold(&mut app, STAY, 5);
    assert_eq!((moods(&mut app).len(), waits(&mut app)), (1, 0));
    let away = goes_to(&mut app).unwrap().distance(Vec2::new(x, z));
    assert!((45.0..=1_400.0).contains(&away), "the client goes {away} m away");
}

/// Where the client on the bike goes.
fn goes_to(app: &mut App) -> Option<Vec2> {
    let world = app.world_mut();
    world.query::<&GoesTo>().single(world).ok().map(|to| to.0)
}

/// How the client on the bike feels after each second of a break far from their place, until they
/// leave.
fn moods_on_a_break(app: &mut App) -> Vec<Mood> {
    let each_second = std::iter::from_fn(|| {
        hold(app, STAY, 62);
        moods(app).first().copied()
    });
    each_second.take(300).collect()
}

#[test]
fn a_client_gets_angry_when_the_driver_takes_a_long_break() {
    let mut app = new_app(0, Tariffs::shipped().unwrap());
    hold(&mut app, GENTLE, 62);
    hold(&mut app, BRAKE, 20);
    let felt = moods_on_a_break(&mut app);
    let calm = felt.iter().filter(|mood| **mood == Mood::Calm).count();
    assert!((30..60).contains(&calm), "calm for {calm} s");
    assert!(felt.last() == Some(&Mood::Worried) && felt.len() < 90, "{} s", felt.len());
    assert_eq!(wallet(&app).cash, 0);
}

#[test]
fn nobody_pays_far_from_where_they_go() {
    let mut app = new_app(0, Tariffs::shipped().unwrap());
    let to = goes_to(&mut app).unwrap();
    put_the_bike(&mut app, to.x, to.y + 60.0);
    hold(&mut app, STAY, 60);
    assert_eq!((moods(&mut app).len(), wallet(&app)), (1, Wallet::default()));
    put_the_bike(&mut app, to.x, to.y + 10.0);
    hold(&mut app, STAY, 60);
    assert!(moods(&mut app).is_empty() && wallet(&app).cash > 0);
}

#[test]
fn a_stop_at_the_kiosk_makes_one_deposit_and_keeps_the_client() {
    let tariffs = Tariffs::shipped().unwrap();
    let mut app = new_app(0, tariffs.clone());
    app.world_mut().resource_mut::<Purse>().update(|wallet| wallet.cash = 1_000);
    stand_at(&mut app, KIOSK.x, KIOSK.y + 2.0);
    hold(&mut app, STAY, 20);
    assert_eq!(wallet(&app).cash, 1_000, "the deposit takes a moment");
    hold(&mut app, STAY, 120);
    let safe = Wallet { cash: 0, mobile: 1_000 - tariffs.costs.deposit_fee };
    assert_eq!(wallet(&app), safe);

    app.world_mut().resource_mut::<Purse>().update(|wallet| wallet.cash = 1_000);
    hold(&mut app, STAY, 300);
    assert_eq!(wallet(&app).cash, 1_000, "one stop made two deposits");
    assert_eq!(moods(&mut app).len(), 1);
}

#[test]
fn nobody_deposits_from_the_road() {
    let mut app = new_app(0, Tariffs::shipped().unwrap());
    app.world_mut().resource_mut::<Purse>().update(|wallet| wallet.cash = 1_000);
    // The edge of the road, as near to the kiosk as it goes.
    stand_at(&mut app, 6.0, KIOSK.y);
    hold(&mut app, STAY, 200);
    assert_eq!(wallet(&app), Wallet { cash: 1_000, mobile: 0 });
}

/// The driver gets off, and stands here.
fn stand_at(app: &mut App, x: f32, z: f32) {
    app.world_mut().write_message(ChangeSeat);
    hold(app, STAY, 90);
    put_the_driver(app, x, z);
}

fn put_the_driver(app: &mut App, x: f32, z: f32) {
    let world = app.world_mut();
    let mut drivers = world.query_filtered::<&mut Position, With<OnFoot>>();
    let there = Vec3::new(x, HEIGHT / 2.0, z);
    drivers.iter_mut(world).for_each(|mut place| place.0 = there);
}

#[test]
fn every_repair_shop_of_the_town_serves_the_driver_once_at_its_counter() {
    let mut app = new_app(0, Tariffs::shipped().unwrap());
    let mut buildings = app.world().resource::<Town>().0.buildings();
    buildings.retain(|it| it.kind == BuildingKind::RepairShop);
    assert!(buildings.len() >= 10, "{}", buildings.len());
    stand_at(&mut app, 0.0, 0.0);
    for shop in buildings {
        // Under the edge of its roof.
        let at = Vec2::from(shop.area.middle()) + Vec2::from(shop.towards) * 2.4;
        app.world_mut().resource_mut::<Messages<AtTheCounter>>().clear();
        put_the_driver(&mut app, at.x, at.y);
        let mut served = 0;
        for _ in 0..150 {
            app.update();
            served += app.world_mut().resource_mut::<Messages<AtTheCounter>>().drain().count();
        }
        assert_eq!(served, 1, "at the counter near {at}");
        // The next shop only serves who left this one.
        put_the_driver(&mut app, 0.0, 0.0);
        hold(&mut app, STAY, 5);
    }
}

#[test]
fn the_day_ends_with_the_fee_of_the_owner_and_a_new_day_starts() {
    let mut tariffs = Tariffs::shipped().unwrap();
    tariffs.time.day = 3;
    let fee = tariffs.costs.owner_fee;
    let mut app = new_app(0, tariffs);
    app.world_mut().resource_mut::<Purse>().update(|wallet| wallet.mobile = 5_000);
    hold(&mut app, STAY, 150);
    assert_eq!(wallet(&app).total(), 5_000);
    hold(&mut app, STAY, 60);
    let purse = app.world().resource::<Purse>();
    assert_eq!((purse.wallet().total(), purse.last_change()), (5_000 - fee, -fee));
    assert!(app.world().resource::<Day>().second() < 3);
}

#[test]
fn a_chase_and_a_lost_ride_change_the_purse() {
    let tariffs = Tariffs::shipped().unwrap();
    let (fare, fuel) = (300, tariffs.costs.fuel_per_ride);
    let mut app = new_app(0, tariffs);
    let outcome = RunawayOutcome { recovered: fare, tip_lost: 0, delay: 5 };
    app.world_mut().write_message(ChaseOver { end: End::Caught, outcome });
    hold(&mut app, STAY, 2);
    assert_eq!(wallet(&app).total(), fare - fuel);
    app.world_mut().write_message(RideLost);
    hold(&mut app, STAY, 2);
    assert_eq!(wallet(&app).total(), fare - 2 * fuel);
}
