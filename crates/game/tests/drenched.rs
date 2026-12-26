//! People who mind the rain, and who gets wet in it, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Fitted},
    client::Client,
    deep_water::Sinks,
    drenched::{Drenched, MindsAsMuch, MindsTheRain},
    ground::Shape,
    riders::{RidersPlugin, Traffic, Waving},
    way_home::{GotOff, WalksHome},
    weather::Day,
};
use benskin_sim::{
    drench::Drench,
    relief::Relief,
    shop::{Item, Kit},
    weather::{Sky, Weather},
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
/// A little longer than someone needs to get on in dry weather, in frames.
const LONG_STOP: u32 = 80;
/// Someone who minds the rain as much as this refuses to ride in it.
const REFUSES: f32 = 0.1;
/// Someone who minds it as much as this thinks for one second and a half.
const HESITATES: f32 = 0.5;

fn beside_someone(weather: Weather, minds: Option<f32>, has_umbrella: bool) -> Option<App> {
    under(Sky::always(weather), minds, has_umbrella)
}

/// The bike has an empty seat and stands beside the only person who waits.
fn under(sky: Sky, minds: Option<f32>, has_umbrella: bool) -> Option<App> {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidersPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(Day::under(sky))
        .insert_resource(MindsAsMuch(minds))
        .insert_resource(Traffic { clients: 1, ..Traffic::EMPTY });
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    clients.into_iter().for_each(|client| _ = world.despawn(client));
    let there = world.query_filtered::<&Transform, With<Waving>>().single(world).ok()?;
    let there = there.translation;
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    let (mut place, mut velocity) = bikes.single_mut(world).ok()?;
    place.translation = Vec3::new(there.x - 2.0, 0.55, there.z);
    velocity.0 = Vec3::ZERO;
    if has_umbrella {
        fit_the_umbrella(&mut app);
    }
    Some(app)
}

fn fit_the_umbrella(app: &mut App) {
    let world = app.world_mut();
    let mut fitted = world.query_filtered::<&mut Fitted, With<Bike>>();
    for mut kit in fitted.iter_mut(world) {
        kit.0 = Kit::default().with(Item::Umbrella);
    }
}

fn stay(app: &mut App, frames: u32) {
    app.insert_resource(Controls { throttle: 0.0, steer: 0.0 });
    (0..frames).for_each(|_| app.update());
}

fn on_board(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Client>().iter(world).count()
}

fn wet(app: &mut App) -> Option<f32> {
    let world = app.world_mut();
    world.query_filtered::<&Drenched, With<Bike>>().single(world).ok().map(|it| it.wet())
}

#[test]
fn in_dry_weather_nobody_minds() {
    let mut app = beside_someone(Weather::Dry, Some(REFUSES), false).unwrap();
    stay(&mut app, LONG_STOP);
    assert_eq!(on_board(&mut app), 1);
}

#[test]
fn whoever_refuses_stays_until_the_rain_is_over() {
    let mut app = beside_someone(Weather::Rain, Some(REFUSES), false).unwrap();
    stay(&mut app, 8 * LONG_STOP);
    assert_eq!(on_board(&mut app), 0);
    let world = app.world_mut();
    assert!(world.query::<&MindsTheRain>().single(world).is_ok_and(MindsTheRain::refuses));
    app.insert_resource(Day::under(Sky::always(Weather::Dry)));
    stay(&mut app, LONG_STOP);
    assert_eq!(on_board(&mut app), 1);
}

#[test]
fn an_umbrella_brings_them_on_at_once() {
    let mut app = beside_someone(Weather::Rain, Some(REFUSES), true).unwrap();
    stay(&mut app, LONG_STOP);
    assert_eq!(on_board(&mut app), 1);
}

#[test]
fn whoever_hesitates_gets_on_after_a_while() {
    let mut app = beside_someone(Weather::Rain, Some(HESITATES), false).unwrap();
    stay(&mut app, 50);
    assert_eq!(on_board(&mut app), 0);
    stay(&mut app, 2 * LONG_STOP);
    assert_eq!(on_board(&mut app), 1);
}

#[test]
fn the_same_game_has_the_same_answer_again() {
    let answer = || {
        let mut app = beside_someone(Weather::Rain, None, false).unwrap();
        stay(&mut app, 3);
        let world = app.world_mut();
        world.query::<&MindsTheRain>().single(world).unwrap().refuses()
    };
    assert_eq!(answer(), answer());
}

#[test]
fn the_umbrella_keeps_the_driver_dry() {
    for (has_umbrella, soaks) in [(false, true), (true, false)] {
        let mut app = beside_someone(Weather::Rain, Some(REFUSES), has_umbrella).unwrap();
        stay(&mut app, 5 * LONG_STOP);
        assert_eq!(wet(&mut app).unwrap() > 0.2, soaks, "umbrella: {has_umbrella}");
    }
}

#[test]
fn a_fall_into_deep_water_soaks_the_driver_at_once() {
    let mut app = beside_someone(Weather::Dry, None, true).unwrap();
    let world = app.world_mut();
    let bike = world.query_filtered::<Entity, With<Bike>>().single(world).unwrap();
    app.world_mut().entity_mut(bike).insert(Sinks(0.0));
    // The bike is on dry land, so the water lets it go again in the same step.
    app.add_systems(FixedPostUpdate, move |mut commands: Commands| {
        commands.entity(bike).insert(Sinks(0.0));
    });
    stay(&mut app, 3);
    assert!(wet(&mut app).unwrap() > 0.99);
}

#[test]
fn a_light_rain_wets_the_driver_less_and_keeps_fewer_people_away() {
    // Someone who refuses a torrential rain, but not by much.
    let minds = Some(0.3);
    let mut heavy = beside_someone(Weather::Rain, minds, false).unwrap();
    let mut light = under(Sky::always_raining(0.35), minds, false).unwrap();
    let [heavy, light] = [&mut heavy, &mut light].map(|app| {
        stay(app, 3 * LONG_STOP);
        (wet(app).unwrap(), on_board(app))
    });
    assert!(0.0 < light.0 && light.0 < heavy.0, "{light:?} and {heavy:?}");
    assert_eq!((light.1, heavy.1), (1, 0));
}

/// Nobody takes their time on a bike that rolls: the client is gone in the same step. The sudden speed
/// shakes them off too, so two of them can walk here.
#[test]
fn who_gets_off_a_bike_that_rolls_walks_home_in_wet_clothes() {
    let mut app = beside_someone(Weather::Dry, None, false).unwrap();
    stay(&mut app, LONG_STOP);
    let world = app.world_mut();
    let client = world.query_filtered::<Entity, With<Client>>().single(world).unwrap();
    let soaked = Drenched(Drench::default().plunged());
    world.entity_mut(client).insert(soaked);
    let mut speeds = world.query_filtered::<&mut LinearVelocity, With<Bike>>();
    speeds.single_mut(world).unwrap().0 = Vec3::NEG_Z * 5.0;
    world.write_message(GotOff { client, who: None, to: None });
    stay(&mut app, 2);
    let world = app.world_mut();
    assert!(world.get_entity(client).is_err(), "the client takes their time");
    let mut walkers = world.query::<(&WalksHome, &Drenched)>();
    let walks: Vec<_> = walkers.iter(world).map(|(home, wet)| (home.client(), wet.wet())).collect();
    assert!(walks.iter().any(|(who, wet)| *who == client && *wet > 0.9), "{walks:?}");
}
