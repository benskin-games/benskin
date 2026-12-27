//! Rides the bike in each kind of weather without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel, Fitted},
    bumps::Bump,
    client::{Client, Passenger},
    ground::Shape,
    hazard::{Puddle, pothole},
    rides::{GoesTo, Patience},
    street,
    weather::{Day, SEED, Wetness},
};
use benskin_sim::{
    comfort::Mood,
    relief::Relief,
    riding::Handling,
    shop::{Item, Kit},
    weather::{Sky, Weather},
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const EVERY_WEATHER: [Weather; 3] = [Weather::Dry, Weather::StrongSun, Weather::Rain];

fn new_app(day: Option<Day>, shape: Shape, wetness: f32) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Wetness(wetness))
        .insert_resource(shape);
    if let Some(day) = day {
        app.insert_resource(day);
    }
    app.finish();
    app.cleanup();
    app.update();
    app.update();
    app
}

fn flat(weather: Weather, wetness: f32) -> App {
    let day = Day::under(Sky::always(weather));
    new_app(Some(day), Shape(Relief::flat()), wetness)
}

fn bike(app: &mut App) -> (Transform, Vec3) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
    let Ok((place, velocity)) = bikes.single(world) else { unreachable!("no bike") };
    (*place, velocity.0)
}

fn put_bike_at(app: &mut App, x: f32, z: f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut Position), With<Bike>>();
    let Ok((mut place, mut position)) = bikes.single_mut(world) else { unreachable!("no bike") };
    place.translation = Vec3::new(x, place.translation.y, z);
    position.0 = place.translation;
}

fn mood(app: &mut App) -> Option<Mood> {
    let world = app.world_mut();
    world.query::<&Client>().single(world).ok().map(Client::mood)
}

/// Size of each puddle that has water, across the street and as a share of the usual size.
fn puddles(app: &mut App) -> Vec<f32> {
    let world = app.world_mut();
    let mut puddles =
        world.query_filtered::<(&Transform, &Visibility, Has<ColliderDisabled>), With<Puddle>>();
    let mut sizes = Vec::new();
    for (place, visibility, disabled) in puddles.iter(world) {
        assert_eq!(
            *visibility == Visibility::Hidden,
            disabled,
            "seen but not felt, or the reverse"
        );
        if !disabled {
            sizes.push(place.scale.x);
        }
    }
    sizes
}

#[test]
fn rain_makes_more_and_larger_puddles() {
    let dry = puddles(&mut flat(Weather::Dry, 0.0));
    let soaked = puddles(&mut flat(Weather::Rain, 1.0));
    assert!(dry.iter().all(|size| (size - 1.0).abs() < 1e-6), "{dry:?}");
    assert!(soaked.len() >= 2 * dry.len(), "{} dry, {} soaked", dry.len(), soaked.len());
    assert!(soaked.iter().all(|size| (1.2..1.5).contains(size)), "{soaked:?}");
}

#[test]
fn the_street_soaks_in_the_rain_and_dries_after_it() {
    let mut app = flat(Weather::Rain, 0.0);
    let dry = puddles(&mut app).len();
    for _ in 0..10 * 64 {
        app.update();
    }
    let wetness = app.world().resource::<Wetness>().0;
    assert!((0.2..0.3).contains(&wetness), "after 10 seconds of rain: {wetness}");
    assert!(puddles(&mut app).len() > dry);

    app.insert_resource(Day::under(Sky::always(Weather::StrongSun)));
    for _ in 0..16 * 64 {
        app.update();
    }
    assert_eq!(app.world().resource::<Wetness>().0, 0.0);
    assert_eq!(puddles(&mut app).len(), dry);
}

/// A bump that a client only forgives under an umbrella, in metres per second.
const JOLT: f32 = 3.25;

/// The mood of a client whom one bump shakes in this weather.
fn shaken(weather: Weather, kit: Kit) -> Option<Mood> {
    let mut app = flat(weather, 0.0);
    let world = app.world_mut();
    world.query::<&mut Fitted>().iter_mut(world).for_each(|mut fitted| fitted.0 = kit);
    app.update();
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut LinearVelocity, With<Bike>>();
    bikes.iter_mut(world).for_each(|mut velocity| velocity.y = JOLT);
    app.update();
    mood(&mut app)
}

#[test]
fn an_umbrella_keeps_a_client_calm_in_the_rain_only() {
    let umbrella = Kit::default().with(Item::Umbrella);
    for (weather, calms) in [(Weather::Rain, true), (Weather::StrongSun, false)] {
        assert_eq!(shaken(weather, Kit::default()), Some(Mood::Worried), "{weather:?}");
        let mood = if calms { Mood::Calm } else { Mood::Worried };
        assert_eq!(shaken(weather, umbrella), Some(mood), "{weather:?}");
    }
}

/// Steers at full throttle through a place that only rain fills.
fn fastest_slide(weather: Weather, wetness: f32) -> f32 {
    let mut app = flat(weather, wetness);
    put_bike_at(&mut app, 0.0, -155.0);
    let mut fastest = 0.0f32;
    // It speeds up more slowly on wet ground.
    for _ in 0..if wetness > 0.0 { 330 } else { 200 } {
        let (place, velocity) = bike(&mut app);
        let steer = if place.translation.z < -173.0 { 1.0 } else { 0.0 };
        fastest = fastest.max(velocity.dot(*place.right()).abs() * steer);
        app.insert_resource(Controls { throttle: 1.0, steer });
        app.update();
    }
    let reached = bike(&mut app).0.translation.z;
    assert!(reached < -178.0, "the bike only reached {reached}");
    fastest
}

#[test]
fn the_bike_slides_where_rain_left_a_puddle_and_holds_there_on_a_dry_day() {
    let (dry, wet) = (fastest_slide(Weather::Dry, 0.0), fastest_slide(Weather::Rain, 1.0));
    assert!(dry < 0.5, "slid {dry} m/s on dry ground");
    assert!(wet > 1.0, "slid only {wet} m/s in the rain");
}

fn mood_after_a_pothole(weather: Weather, throttle: f32) -> Option<Mood> {
    let mut app = flat(weather, 0.0);
    // Only the pothole shakes this client, and no speed bump.
    let world = app.world_mut();
    let bumps: Vec<_> = world.query_filtered::<Entity, With<Bump>>().iter(world).collect();
    bumps.into_iter().for_each(|bump| assert!(world.despawn(bump)));
    world.spawn(pothole(0.0, -30.0));
    app.insert_resource(Controls { throttle, steer: 0.0 });
    for _ in 0..340 {
        app.update();
    }
    let reached = bike(&mut app).0.translation.z;
    assert!((-55.0..-35.0).contains(&reached), "the bike is at {reached}");
    mood(&mut app)
}

#[test]
fn a_client_minds_a_pothole_more_in_the_sun_and_in_the_rain() {
    let moods = EVERY_WEATHER.map(|weather| mood_after_a_pothole(weather, 0.9));
    assert_eq!(moods, [Some(Mood::Calm), Some(Mood::Worried), Some(Mood::Worried)]);
}

/// Takes a client to the end of the whole uneven street slowly, swaying from side to side of the road, on soaked ground.
fn careful_ride_in(weather: Weather) -> (Vec3, Option<Mood>) {
    let day = Day::under(Sky::always(weather));
    let mut app = new_app(Some(day), Shape(street::relief()), 1.0);
    let world = app.world_mut();
    let mut clients = world.query_filtered::<(Entity, &Passenger), With<Client>>();
    let Ok((client, &who)) = clients.single(world) else { unreachable!("no client") };
    let to = GoesTo(Vec2::new(0.0, -290.0));
    world.entity_mut(client).insert((to, Patience::new(who, 290.0)));
    for step in 0..5_000u16 {
        let (place, _) = bike(&mut app);
        if place.translation.z < -290.0 {
            break;
        }
        // Without a look at the road, the sway would take the bike off the street.
        let wanted = 0.2 * (f32::from(step) / 60.0).cos() - 0.1 * place.translation.x;
        let steer = (2.0 * (place.forward().x - wanted)).clamp(-0.3, 0.3);
        app.insert_resource(Controls { throttle: 0.3, steer });
        app.update();
    }
    (bike(&mut app).0.translation, mood(&mut app))
}

/// A bike that falls into the void also goes far along the street.
fn assert_at_the_end_of_the_road(end: Vec3) {
    assert!(end.z < -290.0, "the bike only reached {end}");
    assert!(end.x.abs() < 6.0 && end.y > 0.0, "the bike left the road: {end}");
}

#[test]
fn a_careful_driver_never_loses_a_client_because_of_the_rain() {
    let (end, mood) = careful_ride_in(Weather::Rain);
    assert_at_the_end_of_the_road(end);
    assert_eq!(mood, Some(Mood::Calm));
}

#[test]
fn a_careful_driver_never_loses_a_client_because_of_the_sun() {
    let (end, mood) = careful_ride_in(Weather::StrongSun);
    assert_at_the_end_of_the_road(end);
    assert_eq!(mood, Some(Mood::Calm));
}

#[test]
fn the_day_starts_dry_and_brings_every_weather() {
    let mut app = new_app(None, Shape(Relief::flat()), 0.0);
    let day = app.world().resource::<Day>().clone();
    assert_eq!((day.weather(), day.coming()), (Weather::Dry, None));

    let sky = Sky::of_day(SEED, 1_800);
    let seen: Vec<_> = (0..1_800).map(|second| sky.at(second)).collect();
    for weather in EVERY_WEATHER {
        assert!(seen.contains(&weather), "{weather:?} never comes");
    }

    app.world_mut().resource_mut::<Day>().skip_to_the_next_warning();
    let day = app.world().resource::<Day>();
    assert_eq!((day.weather(), day.coming()), (Weather::Dry, Some(Weather::Rain)));
}

#[test]
fn rain_starts_only_after_its_whole_warning() {
    let mut app = new_app(None, Shape(Relief::flat()), 0.0);
    app.world_mut().resource_mut::<Day>().skip_to_the_next_warning();
    let warned = (0..50 * 64).find(|_| {
        let day = app.world().resource::<Day>();
        let raining = day.weather() == Weather::Rain;
        assert!(raining || day.coming() == Some(Weather::Rain));
        app.update();
        raining
    });
    let warned = warned.map(|steps| steps / 64);
    assert!(warned.is_some_and(|seconds| seconds >= 44), "warned for {warned:?} seconds");
}
