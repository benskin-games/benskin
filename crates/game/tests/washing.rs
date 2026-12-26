//! Pays someone beside the road to wash the bike, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::Bike,
    client::Client,
    ground::Town,
    on_foot::{ChangeSeat, OnFoot},
    parts::Damage,
    purse::Purse,
    runaway::Prices,
    soiled::{DriverShoes, Soiled},
    washing::Wash,
    weather::DaysBefore,
};
use benskin_sim::{
    clutter::{Clutter, clutter},
    dirt::Dirt,
    parts::{Broken, Part},
    soil::Soil,
    wallet::Wallet,
};
use bevy::{mesh::MeshPlugin, prelude::*, time::TimeUpdateStrategy};

/// Fixed steps in a second.
const STEPS: u32 = 64;
/// How high the middle of the bike is above the ground, in metres.
const HEIGHT: f32 = 0.55;

fn simulation() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        AssetPlugin::default(),
        MeshPlugin,
        SimulationPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 64.0)));
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// A muddy bike at rest, this far from the road side of the first washer, and this much cash.
fn beside_a_washer(away: f32, cash: i64) -> App {
    let mut app = simulation();
    let map = &app.world().resource::<Town>().0;
    let wash = clutter(map).into_iter().find(|it| it.kind == Clutter::Wash);
    let place = wash.map(|it| Vec2::from(it.area.middle()) + Vec2::from(it.towards) * away);
    assert!(place.is_some(), "nobody washes bikes");
    put(&mut app, place.unwrap_or_default());
    app.insert_resource(Purse::with(Wallet { cash, mobile: 0 }));
    dirty(&mut app);
    // The town around it comes, and the bike comes to rest.
    wait(&mut app, 1);
    app
}

fn put(app: &mut App, at: Vec2) {
    let world = app.world_mut();
    let height = world.resource::<benskin::ground::Shape>().0.height(at.x, at.y) + HEIGHT;
    let mut bikes =
        world.query_filtered::<(Entity, &mut Transform, &mut LinearVelocity), With<Bike>>();
    let mut moved = Vec::new();
    for (bike, mut place, mut speed) in bikes.iter_mut(world) {
        place.translation = Vec3::new(at.x, height, at.y);
        speed.0 = Vec3::ZERO;
        moved.push(bike);
    }
    assert_eq!(moved.len(), 1, "the player has one bike");
    world.entity_mut(moved[0]).remove::<TransformInterpolation>();
}

fn dirty(app: &mut App) {
    let mud = Dirt::of(Soil::Laterite, 0.8);
    let world = app.world_mut();
    world.query::<&mut Soiled>().iter_mut(world).for_each(|mut it| it.0 = mud);
    world.resource_mut::<DriverShoes>().0 = mud;
}

fn wait(app: &mut App, seconds: u32) {
    (0..seconds * STEPS).for_each(|_| app.update());
}

/// The mud on the bike, then on the shoes of the driver and of the client.
fn mud(app: &mut App) -> [f32; 3] {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Soiled, With<Bike>>();
    let bike = bikes.iter(world).map(|it| it.0.amount()).sum();
    let mut clients = world.query_filtered::<&Soiled, With<Client>>();
    let client = clients.iter(world).next().map_or(0.0, |it| it.0.amount());
    [bike, world.resource::<DriverShoes>().0.amount(), client]
}

fn cash(app: &App) -> i64 {
    app.world().resource::<Purse>().wallet().cash
}

fn price(app: &App) -> i64 {
    app.world().resource::<Prices>().0.wash.bike
}

fn ask(app: &mut App) {
    app.world_mut().write_message(Wash);
    (0..5).for_each(|_| app.update());
}

#[test]
fn who_pays_gets_everything_clean_little_by_little_and_pays_once() {
    let mut app = beside_a_washer(5.0, 1_000);
    ask(&mut app);
    ask(&mut app);
    assert_eq!(cash(&app), 1_000 - price(&app));
    wait(&mut app, 7);
    let half = mud(&mut app);
    assert!(half.iter().all(|it| (0.1..0.7).contains(it)), "{half:?}");
    wait(&mut app, 8);
    assert_eq!(mud(&mut app), [0.0; 3]);
    // Nobody pays for a clean bike.
    ask(&mut app);
    assert_eq!(cash(&app), 1_000 - price(&app));
}

#[test]
fn who_rides_off_keeps_the_rest_of_the_mud() {
    let mut app = beside_a_washer(5.0, 1_000);
    ask(&mut app);
    wait(&mut app, 7);
    let world = app.world_mut();
    let place = world.query_filtered::<&Transform, With<Bike>>().single(world).unwrap().translation;
    put(&mut app, place.xz() + Vec2::splat(1.0));
    wait(&mut app, 10);
    assert!(mud(&mut app)[0] > 0.1);
}

#[test]
fn nobody_washes_without_the_money_or_far_away() {
    for (away, money) in [(5.0, 199), (14.0, 1_000)] {
        let mut app = beside_a_washer(away, money);
        ask(&mut app);
        wait(&mut app, 1);
        assert_eq!(cash(&app), money, "{away} m away");
        assert!(mud(&mut app)[0] > 0.7);
    }
}

#[test]
fn a_driver_on_foot_pays_too_but_first_he_mends_a_small_part() {
    let mut app = beside_a_washer(5.0, 1_000);
    app.world_mut().write_message(ChangeSeat);
    wait(&mut app, 4);
    let world = app.world_mut();
    assert_eq!(world.query_filtered::<(), With<OnFoot>>().iter(world).count(), 1);
    let mut damage = world.query::<&mut Damage>();
    damage.iter_mut(world).for_each(|mut it| it.0 = Broken::default().with(Part::Mirror));
    ask(&mut app);
    assert_eq!(cash(&app), 1_000);
    let world = app.world_mut();
    damage.iter_mut(world).for_each(|mut it| it.0 = Broken::default());
    ask(&mut app);
    assert_eq!(cash(&app), 1_000 - price(&app));
}

#[test]
fn a_new_morning_washes_nothing() {
    let mut app = beside_a_washer(14.0, 1_000);
    app.world_mut().resource_mut::<DaysBefore>().0 += 1;
    wait(&mut app, 1);
    let after = mud(&mut app);
    assert!(after[0] > 0.7 && after[1] > 0.7, "{after:?}");
}
