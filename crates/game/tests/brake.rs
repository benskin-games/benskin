//! Brakes the bike without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel},
    client::Client,
    ground::Shape,
};
use benskin_sim::{comfort::Mood, relief::Relief, riding::Handling};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
const RIDE: Controls = Controls { throttle: 1.0, steer: 0.0 };
const BRAKE: Controls = Controls { throttle: -1.0, steer: 0.0 };

/// On flat ground, so each test judges the brake alone.
fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()));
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

/// Speed along the street: forward is positive.
fn speed(app: &mut App) -> f32 {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&LinearVelocity, With<Bike>>();
    bikes.single(world).map_or(f32::NAN, |velocity| -velocity.z)
}

/// Rides at full speed, then holds the brake until the bike no longer goes forward.
fn braked_to_a_stop() -> (App, u32) {
    stopped_by(BRAKE)
}

fn stopped_by(controls: Controls) -> (App, u32) {
    let mut app = new_app();
    hold(&mut app, RIDE, 180);
    assert!(speed(&mut app) > 13.0, "the bike only reached {} m/s", speed(&mut app));
    let mut frames = 0;
    while speed(&mut app) >= 0.05 {
        hold(&mut app, controls, 1);
        frames += 1;
        assert!(frames < 400, "the bike never stopped");
    }
    (app, frames)
}

#[test]
fn the_brake_stops_a_bike_at_full_speed_in_two_seconds() {
    let (_, frames) = braked_to_a_stop();
    assert!(FRAME * frames < Duration::from_secs(2), "{frames} frames");
}

/// The ground alone slows the bike, so a brake that does nothing would also stop it in the end.
#[test]
fn the_brake_stops_the_bike_much_sooner_than_letting_go() {
    let (_, braked) = braked_to_a_stop();
    let (_, let_go) = stopped_by(Controls::default());
    assert!(braked * 4 < let_go * 3, "{braked} frames with the brake, {let_go} without");
}

/// Or a player who only wants to stop would roll backwards before lifting the thumb.
#[test]
fn a_held_brake_keeps_the_bike_still_before_it_reverses() {
    let (mut app, _) = braked_to_a_stop();
    for _ in 0..20 {
        hold(&mut app, BRAKE, 1);
        let speed = speed(&mut app);
        assert!(speed.abs() < 0.05, "the bike rolls at {speed} m/s");
    }
}

#[test]
fn a_brake_held_after_the_stop_reverses_slowly() {
    let (mut app, _) = braked_to_a_stop();
    hold(&mut app, BRAKE, 120);
    let speed = speed(&mut app);
    assert!((-5.0..-1.0).contains(&speed), "the bike rolls at {speed} m/s");
}

#[test]
fn a_released_brake_leaves_the_bike_stopped() {
    let (mut app, _) = braked_to_a_stop();
    hold(&mut app, Controls::default(), 120);
    let speed = speed(&mut app);
    assert!(speed.abs() < 0.05, "the bike rolls at {speed} m/s");
}

/// The wait before reversing starts again at each stop.
#[test]
fn a_second_stop_holds_the_bike_still_too() {
    let (mut app, _) = braked_to_a_stop();
    hold(&mut app, BRAKE, 120);
    hold(&mut app, Controls::default(), 120);
    hold(&mut app, BRAKE, 20);
    let speed = speed(&mut app);
    assert!(speed.abs() < 0.05, "the bike rolls at {speed} m/s");
}

#[test]
fn braking_on_a_smooth_road_does_not_upset_the_client() {
    let (mut app, _) = braked_to_a_stop();
    let world = app.world_mut();
    let mood = world.query::<&Client>().single(world).ok().map(Client::mood);
    assert_eq!(mood, Some(Mood::Calm));
}
