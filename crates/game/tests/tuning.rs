//! Rides with each handling, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel, SIZE},
    client::Client,
    ground::Shape,
};
use benskin_sim::{relief::Relief, riding::Handling};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FAST: Controls = Controls { throttle: 1.0, steer: 0.0 };

fn app(handling: Handling, shape: Option<Shape>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
        .insert_resource(Feel(handling));
    if let Some(shape) = shape {
        app.insert_resource(shape);
    }
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn flat(handling: Handling) -> App {
    app(handling, Some(Shape(Relief::flat())))
}

fn hold(app: &mut App, controls: Controls, frames: u32) {
    app.insert_resource(controls);
    (0..frames).for_each(|_| app.update());
}

fn bike(app: &mut App) -> Option<(Transform, Vec3)> {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
    bikes.single(world).ok().map(|(&place, velocity)| (place, velocity.0))
}

fn clients(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Client>().iter(world).count()
}

/// Every handling at the same time, because each ride takes long.
fn with_each(check: fn(Handling)) {
    std::thread::scope(|rides| {
        for handling in Handling::TO_COMPARE {
            rides.spawn(move || check(handling));
        }
    });
}

/// The rule of `ride.rs`, whatever the handling.
#[test]
fn careful_riding_over_three_bumps_keeps_the_client() {
    with_each(|handling| {
        let mut app = flat(handling);
        hold(&mut app, Controls { throttle: 0.3, steer: 0.0 }, 2_400);
        assert!(bike(&mut app).unwrap().0.translation.z < -135.0, "{}", handling.name);
        assert_eq!(clients(&mut app), 1, "{}", handling.name);
    });
}

#[test]
fn careless_riding_over_three_bumps_loses_the_client() {
    with_each(|handling| {
        let mut app = flat(handling);
        hold(&mut app, FAST, 900);
        assert_eq!(clients(&mut app), 0, "{}", handling.name);
    });
}

#[test]
fn every_handling_gets_to_speed_then_stops_in_two_seconds() {
    with_each(|handling| {
        let mut app = flat(handling);
        hold(&mut app, FAST, 180);
        assert!(bike(&mut app).unwrap().1.z < -13.0, "{}", handling.name);
        hold(&mut app, Controls { throttle: -1.0, steer: 0.0 }, 125);
        assert!(bike(&mut app).unwrap().1.z > -0.05, "{}", handling.name);
    });
}

/// Share of the time when no wheel touches the real street, at full speed.
fn in_the_air(handling: Handling) -> Option<f32> {
    const FRAMES: u16 = 500;
    let mut app = app(handling, None);
    let shape = app.world().resource::<Shape>().0.clone();
    hold(&mut app, FAST, 120);
    let mut flying = 0;
    for _ in 0..FRAMES {
        app.update();
        let Vec3 { x, y, z } = bike(&mut app)?.0.translation;
        flying += u16::from(y - SIZE.y / 2.0 - shape.height(x, z) > 0.08);
    }
    Some(f32::from(flying) / f32::from(FRAMES))
}

#[test]
fn a_planted_bike_spends_less_time_in_the_air_than_today() {
    let [today, .., planted] = Handling::TO_COMPARE;
    let (today, planted) = (in_the_air(today).unwrap(), in_the_air(planted).unwrap());
    assert!(planted < today, "today {today}, planted {planted}");
}
