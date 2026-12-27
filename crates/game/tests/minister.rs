//! The former minister of the rivers meets the player, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    client::{Client, Passenger},
    ground::Town,
    minister::{Met, Minister, RiverTalkPlugin, Rivers},
    purse::Purse,
    riders::{RidersPlugin, Traffic, Waving},
    settings::Spoken,
    speech::{Speech, SpeechPlugin},
};
use benskin_sim::{
    riverside::{Bond, End},
    story::Moment,
    tariffs::Tariffs,
    wallet::Wallet,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const MONEY: Wallet = Wallet { cash: 10_000, mobile: 7_000 };

/// How each meeting ended.
#[derive(Resource, Default)]
struct Ends(Vec<Met>);

fn new_app(wallet: Wallet, bond: Bond) -> App {
    new_app_with(wallet, bond, |_| {})
}

fn new_app_with(wallet: Wallet, bond: Bond, adds: impl Fn(&mut App)) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        SimulationPlugin,
        SpeechPlugin,
        RiverTalkPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
    .insert_resource(Controls { throttle: 0.0, steer: 0.0 })
    .insert_resource(Purse::with(wallet))
    .insert_resource(Rivers::with(bond))
    .init_resource::<Spoken>()
    .init_resource::<Ends>()
    .add_systems(Update, |mut met: MessageReader<Met>, mut ends: ResMut<Ends>| {
        ends.0.extend(met.read().copied());
    });
    adds(&mut app);
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn robbed() -> Bond {
    Bond::default().after(End::Stole, 0)
}

/// He is this far from the bike.
fn he_comes(app: &mut App, away: f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
    let Ok(bike) = bikes.single(world) else { unreachable!("no bike") };
    let at = bike.translation.xz();
    Minister::comes(&mut world.commands(), at + Vec2::X * away, 0.0, 0.5);
    world.flush();
}

fn wait(app: &mut App, seconds: f32) -> Vec<Moment> {
    let mut said = Vec::new();
    for _ in 0..(seconds / 0.016) as u32 {
        app.update();
        let now = app.world().resource::<Speech>().now().map(|it| it.moment);
        if let Some(now) = now.filter(|now| said.last() != Some(now)) {
            said.push(now);
        }
    }
    said
}

fn wallet(app: &App) -> Wallet {
    app.world().resource::<Purse>().wallet()
}

fn ends(app: &App) -> Vec<End> {
    app.world().resource::<Ends>().0.iter().map(|met| met.end).collect()
}

fn ministers(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Minister>().iter(world).count()
}

#[test]
fn he_takes_a_share_of_the_cash_and_never_the_money_on_the_phone() {
    let mut app = new_app(MONEY, Bond::default());
    he_comes(&mut app, 6.0);
    let said = wait(&mut app, 12.0);
    let order: Vec<_> = said
        .into_iter()
        .filter(|it| matches!(it, Moment::FishPromises | Moment::FishInsults))
        .collect();
    assert_eq!(order, [Moment::FishPromises, Moment::FishInsults]);
    let fish = Tariffs::shipped().unwrap().fish;
    let taken = (MONEY.cash - wallet(&app).cash) as f32 / MONEY.cash as f32;
    assert!((fish.least..=fish.most).contains(&taken), "{taken}");
    assert_eq!(wallet(&app).mobile, MONEY.mobile);
    assert_eq!((ends(&app), ministers(&mut app)), (vec![End::Stole], 0));
    assert!(app.world().resource::<Rivers>().bond().wants_revenge());
}

#[test]
fn without_cash_he_only_talks() {
    let poor = Wallet { cash: 0, ..MONEY };
    let mut app = new_app(poor, Bond::default());
    he_comes(&mut app, 6.0);
    assert!(wait(&mut app, 8.0).contains(&Moment::FishLies));
    assert_eq!((wallet(&app), ends(&app)), (poor, vec![End::Lied]));
}

#[test]
fn who_rides_past_keeps_everything() {
    let mut app = new_app(MONEY, robbed());
    he_comes(&mut app, 6.0);
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut LinearVelocity, With<Bike>>();
    for _ in 0..500 {
        bikes.single_mut(app.world_mut()).unwrap().0 = Vec3::NEG_Z * 9.0;
        app.update();
    }
    wait(&mut app, 6.0);
    assert_eq!((wallet(&app).cash, ends(&app)), (MONEY.cash, vec![End::Ignored]));
}

/// Nobody gets the money back. The one who fishes gets a soup.
#[test]
fn a_fisherman_on_board_catches_him_and_the_player_gets_nothing() {
    let mut app = new_app(MONEY, robbed());
    let world = app.world_mut();
    let client = world.query_filtered::<Entity, With<Client>>().single(world).unwrap();
    world.entity_mut(client).insert(Passenger::Fisherman);
    he_comes(&mut app, 6.0);
    let said = wait(&mut app, 6.0);
    let plea = said.iter().position(|it| *it == Moment::FishPleads).unwrap();
    assert!(said[plea..].contains(&Moment::CatchesTheFish), "{said:?}");
    assert_eq!((wallet(&app), ends(&app)), (MONEY, vec![End::Caught]));
    assert!(app.world().resource::<Rivers>().bond().is_caught());
    // He hangs at the side of the one who caught him.
    let world = app.world_mut();
    let holder = world.query_filtered::<&ChildOf, With<Minister>>().single(world).unwrap();
    assert_eq!(holder.parent(), client);
}

#[test]
fn he_shows_himself_to_who_follows_the_river() {
    let mut app = new_app(MONEY, robbed());
    let world = app.world_mut();
    let client = world.query_filtered::<Entity, With<Client>>().single(world).unwrap();
    // Who fishes knows where he hides.
    world.entity_mut(client).insert(Passenger::Fisherman);
    let river = {
        let waters = &world.resource::<Town>().0.waters;
        let deep = waters.rivers.iter().filter(|river| !river.is_shallow());
        deep.max_by(|one, other| one.length().total_cmp(&other.length())).unwrap().clone()
    };
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    let mut along = 0.0;
    while ministers(&mut app) == 0 && along < river.length() {
        along += 0.4;
        let Some((x, z)) = river.place(along, 1.6) else { break };
        let (mut place, mut velocity) = bikes.single_mut(app.world_mut()).unwrap();
        place.translation = Vec3::new(x, 1.0, z);
        velocity.0 = Vec3::ZERO;
        app.update();
    }
    assert_eq!(ministers(&mut app), 1, "nobody came on {} m", river.length());
    let world = app.world_mut();
    let there = world.query_filtered::<&Transform, With<Minister>>().single(world).unwrap();
    let (x, z) = (there.translation.x, there.translation.z);
    assert!(world.resource::<Town>().0.waters.depth(x, z) > 0.4);
}

/// Some of those who already waited when he stole fish too, but nobody changes before the player's eyes.
#[test]
fn after_a_theft_some_of_those_who_wait_out_of_sight_are_people_who_fish() {
    let mut app = new_app_with(MONEY, Bond::default(), |app| {
        app.add_plugins(RidersPlugin).insert_resource(Traffic { clients: 60, ..Traffic::EMPTY });
    });
    let fishermen = |app: &mut App| -> Vec<Vec3> {
        let world = app.world_mut();
        let mut waiting = world.query_filtered::<(&Transform, &Passenger), With<Waving>>();
        let all = waiting.iter(world).filter(|(_, who)| **who == Passenger::Fisherman);
        all.map(|(place, _)| place.translation).collect()
    };
    wait(&mut app, 0.5);
    assert!(fishermen(&mut app).is_empty());
    he_comes(&mut app, 6.0);
    while ends(&app).is_empty() {
        app.update();
    }
    assert_eq!(ends(&app), vec![End::Stole]);
    let world = app.world_mut();
    let bike = world.query_filtered::<&Transform, With<Bike>>().single(world).unwrap().translation;
    let there = fishermen(&mut app);
    assert!(!there.is_empty());
    assert!(there.iter().all(|it| it.distance(bike) > 140.0), "{there:?} near {bike}");
}
