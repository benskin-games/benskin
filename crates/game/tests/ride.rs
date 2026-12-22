//! Rides the bike without a window.

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
};
use bevy::{ecs::query::QuerySingleError, prelude::*, time::TimeUpdateStrategy};

fn ride(controls: Controls, frames: u32) -> Result<Transform, QuerySingleError> {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));
    app.finish();
    app.cleanup();
    app.update();
    app.insert_resource(controls);
    for _ in 0..frames {
        app.update();
    }
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
    bikes.single(world).copied()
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
