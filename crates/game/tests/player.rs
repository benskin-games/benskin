//! Rides the way the player does, with the handling of the player and without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    client::Client,
    ground::Shape,
    parts::Damage,
};
use benskin_sim::{
    parts::{Broken, Part},
    relief::Relief,
    riding::TOP_SPEED,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FAST: Controls = Controls { throttle: 1.0, steer: 0.0 };
const BRAKE: Controls = Controls { throttle: -1.0, steer: 0.0 };
/// What Shift asks for.
const SLOW: Controls = Controls { throttle: 0.36, steer: 0.0 };
const FRAMES_PER_SECOND: u16 = 64;

/// A bike on its way, on the street with its speed bumps.
struct Ride(App);

impl Ride {
    /// On flat ground.
    fn new() -> Self {
        Self::on(Shape(Relief::flat()))
    }

    fn on(shape: Shape) -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
            .insert_resource(shape);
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

/// How far the bike is to the right after six seconds, with only the throttle held.
fn drift(broken: Broken) -> Option<f32> {
    // The real ground, which has slopes to the side.
    let mut ride = Ride::on(Shape::default());
    let world = ride.0.world_mut();
    world.query::<&mut Damage>().iter_mut(world).for_each(|mut damage| damage.0 = broken);
    ride.hold(FAST, 6.0).bike().map(|(place, _)| place.x)
}

#[test]
fn a_whole_bike_goes_straight_and_only_a_bent_wheel_pulls_it_to_the_right() {
    let others = Broken::ALL.without(Part::Wheel);
    for broken in [Broken::default(), others] {
        let x = drift(broken).unwrap();
        assert!(x.abs() < 0.05, "{broken:?} drifts by {x} m");
    }
    let x = drift(Broken::default().with(Part::Wheel)).unwrap();
    assert!(x > 1.0, "a bent wheel only moves the bike by {x} m");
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
