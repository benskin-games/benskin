//! Rides the way the player does, with the handling of the player and without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    client::Client,
    ground::Shape,
    turbo::TurboAsked,
};
use benskin_sim::{relief::Relief, riding::TOP_SPEED, turbo};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FAST: Controls = Controls { throttle: 1.0, steer: 0.0 };
const BRAKE: Controls = Controls { throttle: -1.0, steer: 0.0 };
/// What Shift asks for.
const SLOW: Controls = Controls { throttle: 0.36, steer: 0.0 };
const FRAMES_PER_SECOND: u16 = 64;

/// A bike on its way, on flat ground with speed bumps.
struct Ride(App);

impl Ride {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
            .insert_resource(Shape(Relief::flat()));
        app.finish();
        app.cleanup();
        app.update();
        Self(app)
    }

    fn hold(&mut self, controls: Controls, seconds: f32) -> &mut Self {
        self.0.insert_resource(controls);
        (0..(seconds * f32::from(FRAMES_PER_SECOND)) as u32).for_each(|_| self.0.update());
        self
    }

    fn bike(&mut self) -> Option<(Vec3, Vec3)> {
        let world = self.0.world_mut();
        let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
        bikes.single(world).ok().map(|(place, velocity)| (place.translation, velocity.0))
    }

    fn speed(&mut self) -> Option<f32> {
        self.bike().map(|(_, velocity)| velocity.xz().length())
    }

    fn clients(&mut self) -> usize {
        let world = self.0.world_mut();
        world.query::<&Client>().iter(world).count()
    }
}

#[test]
fn a_second_of_throttle_is_still_slow() {
    let speed = Ride::new().hold(FAST, 1.0).speed().unwrap();
    assert!((1.0..5.0).contains(&speed), "{speed} m/s");
}

#[test]
fn the_player_gets_close_to_the_top_speed_before_the_first_bump() {
    let speed = Ride::new().hold(FAST, 5.5).speed().unwrap();
    assert!(speed > 0.8 * TOP_SPEED, "{speed} m/s");
}

#[test]
fn the_turbo_pushes_for_a_moment_and_the_bike_keeps_the_speed() {
    let mut ride = Ride::new();
    let usual = ride.hold(FAST, 5.0).speed().unwrap();
    ride.0.insert_resource(TurboAsked(true));
    let fast = ride.hold(FAST, 1.5).speed().unwrap();
    println!("{usual} m/s, then {fast} m/s");
    assert!(fast > 1.1 * TOP_SPEED && fast <= turbo::TOP_SPEED + 0.1, "{fast} m/s");
    let empty = ride.hold(FAST, 1.6).speed().unwrap();
    let after = ride.hold(FAST, 1.5).speed().unwrap();
    println!("{empty} m/s when it is empty, then {after} m/s");
    assert!(after - empty < 0.5 * (fast - usual), "it still pushes once it is empty");
}

#[test]
fn a_turbo_without_the_throttle_does_nothing() {
    let mut ride = Ride::new();
    ride.0.insert_resource(TurboAsked(true));
    assert!(ride.hold(Controls::default(), 1.0).speed().unwrap() < 0.1);
}

#[test]
fn the_slow_mode_holds_a_slow_speed() {
    let mut ride = Ride::new();
    for _ in 0..3 {
        let speed = ride.hold(SLOW, 3.0).speed().unwrap();
        assert!((4.5..5.2).contains(&speed), "{speed} m/s");
    }
}

#[test]
fn the_slow_mode_does_not_brake_a_fast_bike_hard() {
    let mut ride = Ride::new();
    let fast = ride.hold(FAST, 4.0).speed().unwrap();
    let coasting = ride.hold(SLOW, 0.25).speed().unwrap();
    let braking = ride.hold(BRAKE, 0.25).speed().unwrap();
    assert!(fast - coasting < 0.8 * (coasting - braking), "{fast}, {coasting}, {braking} m/s");
}

#[test]
fn a_tap_on_a_steering_key_only_nudges_the_bike() {
    let mut ride = Ride::new();
    ride.hold(FAST, 3.0).hold(Controls { steer: 1.0, ..FAST }, 0.1).hold(FAST, 1.0);
    let (place, velocity) = ride.bike().unwrap();
    let angle = (-velocity.x).atan2(-velocity.z);
    println!("a tap turns the bike by {angle} radians, {} m aside", place.x);
    assert!((0.005..0.08).contains(&angle), "{angle} radians");
}

#[test]
fn the_brake_stops_the_player_in_less_than_a_second_and_a_half() {
    // A brake held much longer reverses.
    let speed = Ride::new().hold(FAST, 5.0).hold(BRAKE, 1.3).speed().unwrap();
    assert!(speed < 0.05, "{speed} m/s");
}

#[test]
fn careless_riding_over_three_bumps_loses_the_client() {
    assert_eq!(Ride::new().hold(FAST, 18.0).clients(), 0);
}

#[test]
fn slow_riding_over_three_bumps_keeps_the_client() {
    let mut ride = Ride::new();
    ride.hold(SLOW, 34.0);
    let (place, _) = ride.bike().unwrap();
    assert!(place.z < -135.0, "the bike only reached {place}");
    assert_eq!(ride.clients(), 1);
}
