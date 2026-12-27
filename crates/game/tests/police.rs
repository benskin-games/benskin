//! Meets police checks on the street, without a window.

use std::{f32::consts::FRAC_PI_2, time::Duration};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    client::Client,
    ground::Shape,
    headlamp::HeadlampSwitch,
    parts::Damage,
    play::groves::Trunks,
    police::{BESIDE, Check, Checked, PolicePlugin},
    purse::Purse,
    runaway::Prices,
    street,
    weather::Day,
};
use benskin_sim::{
    checkpoint::{Officer, Response},
    map::{Area, Object},
    parts::{Broken, Part},
    relief::Relief,
    tariffs::Tariffs,
    weather::{Sky, Weather},
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
const RIDE: Controls = Controls { throttle: 0.7, steer: 0.0 };
const BRAKE: Controls = Controls { throttle: -1.0, steer: 0.0 };
const STAY: Controls = Controls { throttle: 0.0, steer: 0.0 };
/// The line of the check, on a clear part of the ground.
const LINE: f32 = -60.0;
const CASH: i64 = 1_000;

/// Every check that was answered.
#[derive(Resource, Default)]
struct Answers(Vec<Checked>);

fn remember(mut checked: MessageReader<Checked>, mut answers: ResMut<Answers>) {
    answers.0.extend(checked.read());
}

/// On flat ground, with money in cash and this officer beside the line, or nobody yet.
fn new_app(officer: Option<Officer>, tariffs: Tariffs) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, PolicePlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(Prices(tariffs))
        .init_resource::<Answers>()
        .add_systems(Last, remember);
    app.finish();
    app.cleanup();
    app.update();
    if let Some(officer) = officer {
        let check = Check::new(officer, 1.0);
        app.world_mut().spawn((check, Transform::from_xyz(0.0, 0.0, LINE)));
    }
    app.world_mut().resource_mut::<Purse>().update(|wallet| wallet.cash = CASH);
    app
}

fn hold(app: &mut App, controls: Controls, frames: u32) {
    app.insert_resource(controls);
    for _ in 0..frames {
        app.update();
    }
}

fn bike(app: &mut App) -> (Vec3, f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
    let bike = bikes.iter(world).next();
    // Far away when there is no bike, so that nothing waits for it.
    bike.map_or((Vec3::MIN, 0.0), |(place, velocity)| (place.translation, velocity.length()))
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

/// Rides from the start of the street at this `x`, and stops just before the line or rides on.
fn meet(app: &mut App, x: f32, stops: bool) -> Option<Checked> {
    put_the_bike(app, x, 0.0);
    let end = if stops { LINE + 13.0 } else { LINE - 15.0 };
    // 80 seconds are far more than it needs.
    for _ in 0..5_000 {
        if bike(app).0.z <= end {
            break;
        }
        hold(app, RIDE, 1);
    }
    assert!(bike(app).0.z <= end, "something stops the bike at {}", bike(app).0);
    if stops {
        while bike(app).1 > 0.4 {
            hold(app, BRAKE, 1);
        }
        hold(app, STAY, 100);
    }
    let answers = &app.world().resource::<Answers>().0;
    assert!(answers.len() <= 1, "one check asked {} times", answers.len());
    answers.first().copied()
}

fn cash(app: &App) -> i64 {
    app.world().resource::<Purse>().wallet().cash
}

#[test]
fn a_driver_who_stops_on_the_road_shows_the_papers_and_loses_little_time() {
    let mut app = new_app(Some(Officer::Honest), Tariffs::shipped().unwrap());
    let before = app.world().resource::<Day>().second();
    let checked = meet(&mut app, 0.0, true).unwrap();
    assert_eq!((checked.officer, checked.response), (Officer::Honest, Response::Stop));
    assert_eq!(app.world().resource::<Purse>().wallet().total(), CASH - checked.outcome.paid);
    let passed = app.world().resource::<Day>().second() - before;
    assert!(passed >= checked.outcome.delay, "{passed} s of the day");
}

#[test]
fn a_driver_who_stops_beside_a_corrupt_officer_bargains() {
    let tariffs = Tariffs::shipped().unwrap();
    let mut app = new_app(Some(Officer::Corrupt), tariffs.clone());
    let checked = meet(&mut app, BESIDE - 1.5, true).unwrap();
    assert_eq!(checked.response, Response::Negotiate);
    assert_eq!(cash(&app), CASH - tariffs.checkpoint.gombo);
}

/// The state of the headlamp: whether it is switched on, and whether it is broken.
type Lamp = (bool, bool);

const SHINES: Lamp = (true, false);
const SWITCHED_OFF: Lamp = (false, false);
const BROKEN: Lamp = (true, true);

/// What an honest officer finds when the lamp is `first` as they first see the bike, and `then` at
/// the line.
fn stopped_in(weather: Weather, first: Lamp, then: Lamp, tariffs: &Tariffs) -> Checked {
    let mut app = new_app(Some(Officer::Honest), tariffs.clone());
    app.insert_resource(Day::under(Sky::always(weather)));
    let set = |app: &mut App, (is_on, is_broken): Lamp| {
        let world = app.world_mut();
        for (mut switch, mut damage) in
            world.query::<(&mut HeadlampSwitch, &mut Damage)>().iter_mut(world)
        {
            let whole = Broken::default();
            switch.0 = is_on;
            damage.0 = if is_broken { whole.with(Part::Headlamp) } else { whole };
        }
    };
    set(&mut app, first);
    put_the_bike(&mut app, 0.0, LINE + 30.0);
    hold(&mut app, STAY, 5);
    set(&mut app, then);
    put_the_bike(&mut app, 0.0, LINE + 5.0);
    hold(&mut app, STAY, 100);
    app.world().resource::<Answers>().0[0]
}

#[test]
fn an_honest_officer_fines_a_lamp_that_is_off_or_broken_only_in_the_rain() {
    let tariffs = &Tariffs::shipped().unwrap();
    for lamp in [SWITCHED_OFF, BROKEN] {
        let caught = stopped_in(Weather::Rain, lamp, lamp, tariffs);
        assert!(caught.lacks_light, "{lamp:?}");
        assert!(caught.outcome.paid >= tariffs.checkpoint.light_fine, "{caught:?}");
        assert!(!stopped_in(Weather::Dry, lamp, lamp, tariffs).lacks_light, "{lamp:?}");
    }
    assert!(!stopped_in(Weather::Rain, SHINES, SHINES, tariffs).lacks_light);
}

#[test]
fn the_officers_judge_the_light_when_they_first_see_the_bike() {
    let tariffs = &Tariffs::shipped().unwrap();
    assert!(!stopped_in(Weather::Rain, SHINES, BROKEN, tariffs).lacks_light);
    assert!(stopped_in(Weather::Rain, SWITCHED_OFF, SHINES, tariffs).lacks_light);
}

/// On the heavy axis, for a player who comes from the left: the officer is on their right.
#[test]
fn a_check_works_the_same_in_a_street_that_goes_the_other_way() {
    let (line, side) = (Vec2::new(60.0, -150.0), 1.0);
    let answer = |aside: f32| {
        let mut app = new_app(None, Tariffs::shipped().unwrap());
        let turned = Transform::from_xyz(line.x, 0.0, line.y)
            .with_rotation(Quat::from_rotation_y(-FRAC_PI_2));
        app.world_mut().spawn((Check::new(Officer::Honest, side), turned));
        put_the_bike(&mut app, line.x - 30.0, line.y + aside);
        hold(&mut app, STAY, 5);
        put_the_bike(&mut app, line.x - 5.0, line.y + aside);
        hold(&mut app, STAY, 100);
        app.world().resource::<Answers>().0.first().map(|it| it.response)
    };
    assert_eq!(answer(0.0), Some(Response::Stop));
    assert_eq!(answer(BESIDE - 1.5), Some(Response::Negotiate));
    assert_eq!(answer(1.5 - BESIDE), Some(Response::Stop));
}

#[test]
fn a_thief_in_uniform_takes_the_cash_of_whoever_stops_and_nothing_from_whoever_flees() {
    let tariffs = Tariffs::shipped().unwrap();
    let mut app = new_app(Some(Officer::Impostor), tariffs.clone());
    assert!(meet(&mut app, 0.0, true).unwrap().outcome.robbed);
    assert_eq!(cash(&app), 0);

    let mut app = new_app(Some(Officer::Impostor), tariffs);
    assert_eq!(meet(&mut app, 0.0, false).unwrap().response, Response::Flee);
    assert_eq!(cash(&app), CASH);
}

/// The checks that are still there.
fn checks(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Check>().iter(world).count()
}

#[test]
fn a_second_officer_leaves_once_the_player_has_answered_the_first() {
    let mut app = new_app(Some(Officer::Honest), Tariffs::shipped().unwrap());
    let second = Check::new(Officer::Corrupt, 1.0).on_the_way_around();
    app.world_mut().spawn((second, Transform::from_xyz(120.0, 0.0, LINE)));
    hold(&mut app, STAY, 5);
    assert_eq!(checks(&mut app), 2);
    assert_eq!(meet(&mut app, 0.0, true).unwrap().officer, Officer::Honest);
    assert_eq!(checks(&mut app), 1);
}

/// The nearest way behind the houses or along the next lane, on either side, that is free up to the
/// line and past it.
fn way_beside_the_street() -> Option<f32> {
    let map = street::map();
    let mut solid: Vec<_> = map.buildings().into_iter().map(|it| it.area).collect();
    solid.extend(map.vehicles().into_iter().map(|it| it.area));
    solid.extend(map.objects().iter().filter_map(Object::solid));
    let ways = (40..400u16).map(|step| f32::from(step) / 2.0).flat_map(|x| [x, -x]);
    let is_free = |x: &f32| {
        let way = Area { low: (x - 1.0, LINE - 20.0), high: (x + 1.0, 5.0) };
        let is_dry = (LINE as i16 - 20..=5).all(|z| !map.waters.is_near(*x, f32::from(z), 3.0));
        is_dry && solid.iter().all(|it| !it.overlaps(way))
    };
    ways.into_iter().find(is_free)
}

#[test]
fn a_driver_who_turned_off_early_meets_nobody() {
    let mut app = new_app(Some(Officer::Honest), Tariffs::shipped().unwrap());
    // Trees stand behind the houses, and this driver does not steer around them.
    app.add_systems(FixedUpdate, |mut commands: Commands, trunks: Query<Entity, With<Trunks>>| {
        trunks.iter().for_each(|it| {
            commands.entity(it).insert(ColliderDisabled);
        });
    });
    assert_eq!(meet(&mut app, way_beside_the_street().unwrap(), false), None);
    assert_eq!(cash(&app), CASH);
}

#[test]
fn a_long_wait_costs_the_patience_of_the_client() {
    let mut app = new_app(Some(Officer::Corrupt), Tariffs::shipped().unwrap());
    assert_eq!(meet(&mut app, 0.0, true).unwrap().response, Response::Stop);
    let world = app.world_mut();
    let happy = world
        .query::<&Client>()
        .iter(world)
        .any(|client| client.mood() == benskin_sim::comfort::Mood::Calm);
    assert!(!happy);
}

#[test]
fn thieves_on_a_boardwalk_rob_who_stops_and_let_go_who_rides_on() {
    for (stops, response) in [(true, Response::Stop), (false, Response::Flee)] {
        let mut app = new_app(None, Tariffs::shipped().unwrap());
        let check = Check::on_planks(1.0);
        assert!(!check.is_warned() && check.beside() < 1.9);
        app.world_mut().spawn((check, Transform::from_xyz(0.0, 0.0, LINE)));
        let checked = meet(&mut app, -0.6, stops).unwrap();
        assert_eq!((checked.officer, checked.response), (Officer::Impostor, response));
        assert_eq!(cash(&app), if stops { 0 } else { CASH });
    }
}
