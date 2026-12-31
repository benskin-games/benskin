//! The player knocks someone over, and people want money for it. Without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::Bike,
    client::Client,
    fallen_poles::RaisePole,
    floored::KnockedOver,
    games::OpenGame,
    onlookers::{MostOnlookers, OnlookersPlugin, Watches},
    police::{Check, Checked, PolicePlugin},
    purse::Purse,
    runaway::Prices,
    witnesses::{PayWitnesses, Witnesses},
};
use benskin_sim::{
    checkpoint::{Officer, Response},
    crash::Obstacle,
    onlookers::Does,
    wallet::Wallet,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEPS_PER_SECOND: u32 = 64;
const CASH: i64 = 10_000;

/// Every check that was answered.
#[derive(Resource, Default)]
struct Answers(Vec<Checked>);

fn remember(mut checked: MessageReader<Checked>, mut answers: ResMut<Answers>) {
    answers.0.extend(checked.read());
}

/// The money is on the phone, so that no kiosk takes a fee for the cash.
fn town(cash: i64) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .add_plugins((OnlookersPlugin, PolicePlugin))
        .insert_resource(MostOnlookers(5))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .init_schedule(OpenGame)
        .init_resource::<Answers>()
        .add_systems(Last, remember);
    app.finish();
    app.cleanup();
    app.insert_resource(Purse::with(Wallet { cash: 0, mobile: cash }));
    run(&mut app, STEPS_PER_SECOND);
    app
}

fn run(app: &mut App, steps: u32) {
    (0..steps).for_each(|_| app.update());
}

fn seen(app: &App) -> benskin_sim::witnesses::Witnesses {
    app.world().resource::<Witnesses>().0
}

fn money(app: &App) -> i64 {
    app.world().resource::<Purse>().wallet().total()
}

/// This bike, or that of another rider, knocks this over beside it.
fn knock_over(app: &mut App, what: Obstacle, is_the_players: bool) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(Entity, &Transform), With<Bike>>();
    let Ok((bike, &place)) = bikes.single(world) else { unreachable!("there is no bike") };
    let who = world.spawn(place).id();
    let bike = if is_the_players { bike } else { who };
    world.write_message(KnockedOver { who, what, bike, speed: 3.0 });
    run(app, STEPS_PER_SECOND);
}

/// Puts the bike at rest, moved by this much.
fn move_the_bike(app: &mut App, by: Vec3) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    let Ok((mut place, mut velocity)) = bikes.single_mut(world) else { return };
    place.translation += by;
    velocity.0 = Vec3::ZERO;
}

fn who_look(app: &mut App) -> usize {
    let world = app.world_mut();
    let mut people = world.query::<&Watches>();
    people.iter(world).filter(|it| matches!(it.does(), Does::Looks(_))).count()
}

#[test]
fn people_stand_around_the_bike_until_the_player_pays_once() {
    let mut app = town(CASH);
    knock_over(&mut app, Obstacle::Person, true);
    assert!(seen(&app).wait_for_money());
    // Longer than anyone looks at a crash.
    run(&mut app, 35 * STEPS_PER_SECOND);
    assert!(who_look(&mut app) >= 4, "{} people stand there", who_look(&mut app));
    let price = app.world().resource::<Prices>().0.hits.crowd;
    for _ in 0..3 {
        app.world_mut().write_message(PayWitnesses);
        run(&mut app, 5);
    }
    assert_eq!(money(&app), CASH - price);
    assert_eq!(seen(&app), default());
    run(&mut app, 5 * STEPS_PER_SECOND);
    assert_eq!(who_look(&mut app), 0, "they stay after they have their money");
}

#[test]
fn who_has_no_money_cannot_pay_and_is_wanted_in_the_end() {
    let mut app = town(400);
    knock_over(&mut app, Obstacle::Person, true);
    app.world_mut().write_message(PayWitnesses);
    app.world_mut().write_message(RaisePole);
    run(&mut app, 5);
    assert!(seen(&app).wait_for_money());
    assert_eq!(money(&app), 400);
    run(&mut app, 61 * STEPS_PER_SECOND);
    assert!(seen(&app).is_wanted() && !seen(&app).wait_for_money());
}

#[test]
fn an_animal_or_another_rider_brings_nobody() {
    let mut app = town(CASH);
    knock_over(&mut app, Obstacle::Animal, true);
    knock_over(&mut app, Obstacle::Person, false);
    assert_eq!(seen(&app), default());
}

/// Stops before an officer who stands where the bike is, and says what it cost.
fn stops_at_a_check(app: &mut App, officer: Officer) -> Checked {
    app.world_mut().resource_mut::<Answers>().0.clear();
    let world = app.world_mut();
    // A client who waits too long gets off, and then the player pays for the fuel.
    let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    clients.into_iter().for_each(|it| _ = world.despawn(it));
    let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
    let Ok(&place) = bikes.single(world) else { unreachable!("there is no bike") };
    let line = Transform::from_translation(place.translation - Vec3::Z * 5.0);
    let check = world.spawn((Check::new(officer, 1.0), line)).id();
    let before = app.world().resource::<Purse>().wallet().total();
    run(app, 3 * STEPS_PER_SECOND);
    let paid = before - app.world().resource::<Purse>().wallet().total();
    app.world_mut().despawn(check);
    let answers = &app.world().resource::<Answers>().0;
    assert_eq!(answers.len(), 1, "{answers:?}");
    assert_eq!(paid, answers[0].outcome.paid);
    answers[0]
}

#[test]
fn the_next_real_check_takes_the_price_of_a_flight_once() {
    let mut app = town(CASH);
    knock_over(&mut app, Obstacle::Person, true);
    move_the_bike(&mut app, Vec3::Z * 40.0);
    run(&mut app, STEPS_PER_SECOND);
    assert!(seen(&app).is_wanted());
    assert_eq!(money(&app), CASH);

    let tariffs = app.world().resource::<Prices>().0.clone();
    let first = stops_at_a_check(&mut app, Officer::Corrupt);
    assert_eq!((first.response, first.fled), (Response::Stop, true));
    assert_eq!(first.outcome.paid, tariffs.checkpoint.gombo + tariffs.hits.fled);
    let second = stops_at_a_check(&mut app, Officer::Corrupt);
    assert_eq!((second.fled, second.outcome.paid), (false, tariffs.checkpoint.gombo));
}

#[test]
fn another_game_has_other_witnesses() {
    let mut app = town(CASH);
    knock_over(&mut app, Obstacle::Person, true);
    app.world_mut().run_schedule(OpenGame);
    assert_eq!(seen(&app), default());
}
