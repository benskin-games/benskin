//! Rides the bike without a window.

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel},
    client::Client,
    ground::Shape,
};
use benskin_sim::{relief::Relief, riding::Handling};
use bevy::{ecs::query::QuerySingleError, prelude::*, time::TimeUpdateStrategy};

/// On flat ground, so each test judges the bike and the speed bumps alone.
fn app_after(controls: Controls, frames: u32) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
        .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    app.insert_resource(controls);
    for _ in 0..frames {
        app.update();
    }
    app
}

fn ride(controls: Controls, frames: u32) -> Result<Transform, QuerySingleError> {
    let mut app = app_after(controls, frames);
    let world = app.world_mut();
    world.query_filtered::<&Transform, With<Bike>>().single(world).copied()
}

fn clients_after(controls: Controls, frames: u32) -> usize {
    let mut app = app_after(controls, frames);
    let world = app.world_mut();
    world.query::<&Client>().iter(world).count()
}

#[test]
fn bike_rests_on_the_ground_without_input() {
    let bike = ride(Controls::default(), 200).unwrap();
    assert!(bike.translation.distance(Vec3::Y * 0.5) < 0.1, "bike is at {}", bike.translation);
}

#[test]
fn throttle_moves_the_bike_forward() {
    let bike = ride(Controls { throttle: 1.0, steer: 0.0 }, 200).unwrap();
    assert!(bike.translation.z < -10.0, "bike is at {}", bike.translation);
}

#[test]
fn steering_left_turns_the_bike_left() {
    let bike = ride(Controls { throttle: 1.0, steer: 1.0 }, 60).unwrap();
    assert!(bike.translation.x < -0.5, "bike is at {}", bike.translation);
}

#[test]
fn bike_stays_upright_over_the_first_bump() {
    let bike = ride(Controls { throttle: 1.0, steer: 0.0 }, 400).unwrap();
    assert!(bike.translation.z < -65.0, "bike is at {}", bike.translation);
    assert!(bike.up().y > 0.99, "bike leans: {}", bike.up().y);
}

// Past the two bumps and the first bad piece of road after them. The bumps alone take 97 % of the
// patience of a client or all of it, by the order in which the physics solves the contacts.
const PAST_THE_BUMPS_AT_FULL_SPEED: u32 = 1_000;
const PAST_THE_BUMPS_SLOWLY: u32 = 3_400;

#[test]
fn careless_riding_over_the_bumps_loses_the_client() {
    let controls = Controls { throttle: 1.0, steer: 0.0 };
    assert_eq!(clients_after(controls, PAST_THE_BUMPS_AT_FULL_SPEED), 0);
}

#[test]
fn careful_riding_over_the_same_bumps_keeps_the_client() {
    let controls = Controls { throttle: 0.3, steer: 0.0 };
    let bike = ride(controls, PAST_THE_BUMPS_SLOWLY).unwrap();
    assert!(bike.translation.z < -190.0, "the bike only reached {}", bike.translation);
    assert_eq!(clients_after(controls, PAST_THE_BUMPS_SLOWLY), 1);
}
