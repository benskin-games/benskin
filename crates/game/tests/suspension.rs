//! Rides over holes and jumps, without a window: what the springs take, and what a driver who stands can
//! do.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    bumps::Bump,
    flight::{Flight, Stance, StandAsked},
    ground::Shape,
    look::Device,
    parts::Damage,
    springs::Sprung,
};
use benskin_sim::{relief::Relief, suspension::Springs};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_micros(15_625);
const PACE: f32 = 20.0;

type TheBike = (&'static mut Transform, &'static mut LinearVelocity, &'static Flight);

struct Ride(App);

impl Ride {
    /// The bike on flat ground at [`PACE`], with a driver who stands or sits.
    fn new(stands: bool) -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .insert_resource(Shape(Relief::flat()));
        app.finish();
        app.cleanup();
        app.update();
        let mut ride = Self(app);
        ride.asks(1.0, 0.0, stands);
        ride.bike(|_, velocity| velocity.0 = Vec3::NEG_Z * PACE);
        // He needs a moment to stand up.
        ride.later(20);
        ride.bike(|_, velocity| velocity.0 = Vec3::NEG_Z * PACE);
        ride
    }

    fn asks(&mut self, throttle: f32, steer: f32, stands: bool) {
        self.0.insert_resource(Controls { throttle, steer }).insert_resource(StandAsked(stands));
    }

    fn bike<T>(
        &mut self,
        look: impl FnOnce(&mut Transform, &mut LinearVelocity) -> T,
    ) -> Option<T> {
        let world = self.0.world_mut();
        let mut bikes = world.query_filtered::<TheBike, With<Bike>>();
        let (mut place, mut velocity, _) = bikes.single_mut(world).ok()?;
        Some(look(&mut place, &mut velocity))
    }

    fn flies(&mut self) -> bool {
        let world = self.0.world_mut();
        world.query_filtered::<&Flight, With<Bike>>().single(world).is_ok_and(Flight::is_on)
    }

    fn later(&mut self, steps: u32) {
        for _ in 0..steps {
            self.0.update();
        }
    }

    fn speed(&mut self) -> f32 {
        self.bike(|_, velocity| velocity.xz().length()).unwrap_or(f32::NAN)
    }

    /// Throws the bike up this fast, and gives how many steps it flies and how fast it rides then.
    fn jump(&mut self, up: f32) -> (u32, f32) {
        self.bike(|_, velocity| velocity.y = up);
        let mut steps = 0;
        self.later(6);
        while self.flies() {
            self.later(1);
            steps += 1;
            assert!(steps < 640, "the bike never lands");
        }
        self.later(1);
        (steps, self.speed())
    }
}

#[test]
fn neither_the_engine_nor_the_brakes_do_anything_in_a_long_jump() {
    for throttle in [1.0, -1.0] {
        let mut ride = Ride::new(false);
        ride.bike(|_, velocity| velocity.y = 7.0);
        ride.later(24);
        ride.asks(throttle, 1.0, false);
        assert!(ride.flies());
        let (speed, way) = (ride.speed(), ride.bike(|place, _| place.forward()).unwrap());
        ride.later(24);
        assert!(ride.flies());
        let now = ride.speed();
        assert!((now - speed).abs() < 0.05, "from {speed} to {now} m/s with {throttle}");
        assert!(
            way.dot(*ride.bike(|place, _| place.forward()).unwrap()) > 0.999,
            "he turned the bike"
        );
    }
}

#[test]
fn a_driver_who_stands_keeps_his_speed_when_he_lands() {
    let (_, sits) = Ride::new(false).jump(8.0);
    let (_, stands) = Ride::new(true).jump(6.0);
    println!("{sits} m/s, and {stands} m/s for one who stood");
    assert!(sits < 0.85 * PACE, "a hard landing costs nothing: {sits} m/s");
    assert!(stands > 0.9 * PACE, "his legs take nothing: {stands} m/s");
}

#[test]
fn a_driver_who_stands_lays_the_bike_along_the_ground() {
    let nose = |stands: bool| {
        let mut ride = Ride::new(stands);
        ride.bike(|place, velocity| {
            velocity.y = 6.0;
            place.rotate_local_x(0.5);
        });
        ride.later(40);
        assert!(ride.flies());
        ride.bike(|place, _| place.forward().y.asin()).unwrap()
    };
    let (sits, stands) = (nose(false), nose(true));
    assert!(sits > 0.1 && stands < 0.3 * sits, "{sits} and {stands} radians");
}

#[test]
fn a_driver_who_stands_turns_the_bike_a_little_in_the_air() {
    let turned = |stands: bool| {
        let mut ride = Ride::new(stands);
        ride.bike(|_, velocity| velocity.y = 7.0);
        ride.later(18);
        ride.asks(1.0, 1.0, stands);
        ride.later(40);
        assert!(ride.flies());
        ride.bike(|place, _| place.forward().x.abs()).unwrap()
    };
    let (sits, stands) = (turned(false), turned(true));
    assert!(sits < 0.02 && stands > 0.08, "{sits} and {stands}");
}

/// The most that he stands, and how much of his speed is left, after a jump without any button.
fn by_himself(device: Device, up: f32) -> (f32, f32) {
    let mut ride = Ride::new(false);
    ride.0.insert_resource(device);
    // A speed bump further on is another jump.
    let world = ride.0.world_mut();
    let bumps: Vec<_> = world.query_filtered::<Entity, With<Bump>>().iter(world).collect();
    bumps.into_iter().for_each(|bump| assert!(world.despawn(bump)));
    ride.bike(|_, velocity| velocity.y = up);
    let mut most = 0.0_f32;
    let mut landed = None;
    for step in 0..160 {
        ride.later(1);
        most = most.max(ride.0.world().resource::<Stance>().0);
        if step > 6 && landed.is_none() && !ride.flies() {
            ride.later(1);
            landed = Some(ride.speed());
        }
    }
    assert_eq!(ride.0.world().resource::<Stance>().0, 0.0, "he never sits down again");
    (most, landed.unwrap_or(f32::NAN))
}

#[test]
fn on_a_touchscreen_a_driver_stands_up_by_himself_for_a_jump() {
    let (most, speed) = by_himself(Device::Touch, 6.0);
    assert_eq!(most, 1.0);
    assert!(speed > 0.9 * PACE, "his legs take nothing: {speed} m/s");
    for device in [Device::Keys, Device::Gamepad] {
        let (most, slower) = by_himself(device, 6.0);
        assert!(most == 0.0 && slower < speed, "{device:?} has a button: {most}, {slower} m/s");
    }
}

#[test]
fn on_a_touchscreen_he_stays_on_the_seat_over_a_hole() {
    assert_eq!(by_himself(Device::Touch, 3.0).0, 0.0);
}

#[test]
fn a_slow_driver_sits_down() {
    let mut ride = Ride::new(true);
    ride.asks(-1.0, 0.0, true);
    ride.later(300);
    assert_eq!(ride.0.world().resource::<benskin::flight::Stance>().0, 0.0);
}

#[test]
fn soft_springs_keep_a_bike_closer_to_the_road() {
    let highest = |springs: Springs| {
        let mut ride = Ride::new(false);
        let world = ride.0.world_mut();
        let mut bikes = world.query_filtered::<(&mut Sprung, &mut Damage), With<Bike>>();
        for (mut sprung, _) in bikes.iter_mut(world) {
            sprung.0 = springs;
        }
        let ahead = ride.bike(|place, _| place.translation.z).unwrap() - 6.0;
        let x = ride.bike(|place, _| place.translation.x).unwrap();
        ride.0.world_mut().spawn(benskin::hazard::pothole(x, ahead));
        let mut highest = f32::MIN;
        for _ in 0..64 {
            ride.later(1);
            highest = highest.max(ride.bike(|place, _| place.translation.y).unwrap());
        }
        highest
    };
    let (taxi, off_road) = (highest(Springs::TAXI), highest(Springs::OFF_ROAD));
    println!("{taxi} m, and {off_road} m on soft springs");
    assert!(taxi > 0.6 && off_road < taxi - 0.05);
}
