//! Rides the bike over a hill without a window.

use std::{f32::consts::PI, time::Duration};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    ground::Shape,
    parts::Damage,
};
use benskin_sim::{
    map::Hill,
    parts::{Broken, Part},
    relief::Relief,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_micros(15_625);
/// Its top is on the main street.
const HILL: Hill = Hill { middle: (0.0, -200.0), radius: 120.0, height: 8.8 };
const FOOT: f32 = HILL.middle.1 + HILL.radius;
const HALF_WAY: f32 = HILL.middle.1 + HILL.radius / 2.0;
/// Beside the middle of the street: nothing holds a bike exactly on the line there.
const LINE: f32 = 0.1;

/// The bike with its first client and this damage, on smooth ground, at `z`.
fn new_app(broken: Broken, z: f32, turn: f32) -> App {
    let mut app = App::new();
    let shape = Shape(Relief::flat().on_hills(vec![HILL]));
    let y = shape.0.height(LINE, z) + 0.55;
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(shape);
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut Damage), With<Bike>>();
    for (mut place, mut damage) in bikes.iter_mut(world) {
        *place = Transform::from_xyz(LINE, y, z).with_rotation(Quat::from_rotation_y(turn));
        damage.0 = broken;
    }
    app
}

/// Holds the throttle for this long, and gives the place and the speed at the end, and how far the
/// bottom of the bike was under the ground at most.
fn hold(app: &mut App, throttle: f32, seconds: u16) -> (Vec3, f32, f32) {
    app.insert_resource(Controls { throttle, steer: 0.0 });
    let mut now = (Vec3::ZERO, 0.0, 0.0f32);
    for _ in 0..64 * seconds {
        app.update();
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
        let (place, velocity) = bikes.single(world).unwrap();
        let (at, speed) = (place.translation, velocity.length());
        let ground = world.resource::<Shape>().0.height(at.x, at.z);
        now = (at, speed, now.2.max(ground - (at.y - 0.5)));
    }
    now
}

#[test]
fn a_bike_with_a_client_climbs_over_a_hill_and_never_sinks_into_it() {
    let (up, _, sunk) = hold(&mut new_app(Broken::default(), FOOT, 0.0), 1.0, 14);
    assert!(up.z < HILL.middle.1 && sunk < 0.1, "at {up}, {sunk} m under the ground");
    let (down, _, sunk) = hold(&mut new_app(Broken::default(), HILL.middle.1, PI), 1.0, 10);
    assert!(down.z > HALF_WAY && sunk < 0.1, "at {down}, {sunk} m under the ground");
}

#[test]
fn a_tired_engine_starts_half_way_up() {
    let tired = Broken::default().with(Part::Engine);
    let (at, speed, _) = hold(&mut new_app(tired, HALF_WAY, 0.0), 1.0, 8);
    assert!(at.z < HALF_WAY - 10.0 && speed > 2.0, "{} m at {speed} m/s", HALF_WAY - at.z);
}

#[test]
fn a_bike_stays_where_it_stops_half_way_up() {
    let mut app = new_app(Broken::default(), HALF_WAY, 0.0);
    let (at, ..) = hold(&mut app, 0.0, 1);
    let (later, ..) = hold(&mut app, 0.0, 4);
    assert!(at.distance(later) < 0.05, "from {at} to {later}");
}
