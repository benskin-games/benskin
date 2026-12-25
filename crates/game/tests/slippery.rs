//! Rides, drives and walks on dry and on soaked ground without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Asked, Bike, Controls, Motorbike},
    ground::Shape,
    hazard::goat,
    on_foot::{ChangeSeat, OnFoot, Steps},
    weather::{Day, Wetness},
};
use benskin_sim::{
    on_foot::Push,
    relief::Relief,
    riding::TOP_SPEED,
    weather::{Sky, Weather},
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

/// A flat street of earth, without asphalt. The rain falls on, so a soaked street stays soaked.
fn street(is_wet: bool) -> App {
    let weather = if is_wet { Weather::Rain } else { Weather::Dry };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Wetness(if is_wet { 1.0 } else { 0.0 }))
        .insert_resource(Day::under(Sky::always(weather)))
        .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    app.update();
    app
}

fn moving<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> (Transform, Vec3) {
    let world = app.world_mut();
    let mut query = world.query_filtered::<(&Transform, &LinearVelocity), F>();
    let Ok((place, velocity)) = query.single(world) else { unreachable!("not just one") };
    (*place, velocity.0)
}

/// Rides at top speed, then holds these controls. Returns how far the bike went before it stopped
/// or this many seconds passed, and how fast it slid sideways at most.
fn rides(is_wet: bool, controls: Controls, seconds: u32) -> (f32, f32) {
    let mut app = street(is_wet);
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut LinearVelocity, With<Bike>>();
    bikes.iter_mut(world).for_each(|mut velocity| velocity.z = -TOP_SPEED);
    app.insert_resource(controls);
    let (from, _) = moving::<With<Bike>>(&mut app);
    let (mut metres, mut fastest) = (0.0, 0.0f32);
    for _ in 0..64 * seconds {
        app.update();
        let (place, velocity) = moving::<With<Bike>>(&mut app);
        let ahead = Vec3::Y.cross(*place.right());
        if velocity.dot(ahead) < 0.1 {
            break;
        }
        metres = place.translation.distance(from.translation);
        fastest = fastest.max(velocity.dot(*place.right()).abs());
    }
    (metres, fastest)
}

#[test]
fn the_brakes_need_much_more_room_on_wet_earth() {
    let brakes = Controls { throttle: -1.0, steer: 0.0 };
    let ((dry, _), (wet, _)) = (rides(false, brakes, 3), rides(true, brakes, 3));
    assert!((5.0..8.0).contains(&dry), "{dry} m on dry earth");
    assert!(wet > 1.6 * dry, "{wet} m on wet earth, {dry} m on dry earth");
}

#[test]
fn a_bike_starts_more_slowly_on_wet_earth() {
    let speed_after_a_second = |is_wet: bool| {
        let mut app = street(is_wet);
        app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
        (0..64).for_each(|_| app.update());
        moving::<With<Bike>>(&mut app).1.length()
    };
    let (dry, wet) = (speed_after_a_second(false), speed_after_a_second(true));
    assert!(wet > 0.6 * dry && wet < 0.95 * dry, "{wet} m/s, {dry} m/s when dry");
}

#[test]
fn a_fast_turn_slides_on_wet_earth_only() {
    let turns = Controls { throttle: 1.0, steer: 1.0 };
    // A bar stands further on, and what it does to a bike is not a slide.
    let ((_, dry), (_, wet)) = (rides(false, turns, 1), rides(true, turns, 1));
    assert!(dry < 0.3, "slid {dry} m/s on dry earth");
    assert!((0.8..3.0).contains(&wet), "slid {wet} m/s on wet earth");
}

#[test]
fn another_bike_needs_more_room_to_stop_too() {
    let stops_in = |is_wet: bool| {
        let mut app = street(is_wet);
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<(Entity, &mut LinearVelocity), With<Motorbike>>();
        let Ok((bike, mut velocity)) = bikes.single_mut(world) else { unreachable!("no bike") };
        velocity.z = -10.0;
        // Any bike that is asked for a speed rides like the others.
        world.entity_mut(bike).insert(Asked { speed: 0.0, brakes: true, steer: 0.0 });
        let (from, _) = moving::<With<Bike>>(&mut app);
        (0..192).for_each(|_| app.update());
        let (place, velocity) = moving::<With<Bike>>(&mut app);
        assert!(velocity.length() < 0.1, "{velocity}");
        place.translation.distance(from.translation)
    };
    let (dry, wet) = (stops_in(false), stops_in(true));
    assert!(wet > 1.6 * dry, "{wet} m on wet earth, {dry} m on dry earth");
}

#[test]
fn the_driver_on_foot_is_slower_on_wet_earth_and_slides_before_he_stops() {
    let runs = |is_wet: bool| {
        let mut app = street(is_wet);
        (0..32).for_each(|_| app.update());
        app.world_mut().write_message(ChangeSeat);
        (0..90).for_each(|_| app.update());
        app.insert_resource(Steps(Push { right: 0.0, ahead: 1.0 }));
        (0..96).for_each(|_| app.update());
        let (from, velocity) = moving::<With<OnFoot>>(&mut app);
        app.insert_resource(Steps::default());
        (0..96).for_each(|_| app.update());
        let (to, _) = moving::<With<OnFoot>>(&mut app);
        (velocity.length(), to.translation.distance(from.translation))
    };
    let ((dry, stops), (wet, slides)) = (runs(false), runs(true));
    assert!((4.9..5.1).contains(&dry) && wet < 0.9 * dry, "{wet} m/s, {dry} m/s when dry");
    assert!(slides > 1.5 * stops, "{slides} m, {stops} m when dry");
}

#[test]
fn a_goat_is_slower_on_wet_earth() {
    let walks = |is_wet: bool| {
        let mut app = street(is_wet);
        let goat = app.world_mut().spawn(goat(0.0, -30.0)).id();
        (0..64).for_each(|_| app.update());
        app.world().get::<Transform>(goat).map_or(0.0, |place| place.translation.x)
    };
    let (dry, wet) = (walks(false), walks(true));
    assert!(wet > 0.5 && wet < 0.9 * dry, "{wet} m, {dry} m when dry");
}
