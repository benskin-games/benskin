//! Gets off the bike, walks and gets back on, without a window.

use std::time::Duration;

use avian3d::prelude::Position;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    bike_motion::OnStand,
    busy::{Busy, Mend},
    ground::Shape,
    on_foot::{ChangeSeat, HEIGHT, OnFoot, Steps},
    parts::Damage,
    purse::{KIOSK, Purse},
    stir::Wades,
};
use benskin_sim::{
    on_foot::{Push, RUNNING_SPEED, WALKING_SPEED, WALKS_UP_TO},
    parts::{Broken, Part},
    relief::Relief,
    tariffs::Tariffs,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FAST: Controls = Controls { throttle: 1.0, steer: 0.0 };
const RUNS: Push = Push { right: 0.0, ahead: 1.0 };
const WALKS: Push = Push { right: 0.0, ahead: WALKS_UP_TO };
const FRAMES_PER_SECOND: f32 = 64.0;

/// The player on flat ground.
struct Street(App);

impl Street {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
            .insert_resource(Shape(Relief::flat()));
        app.finish();
        app.cleanup();
        let mut street = Self(app);
        street.wait(0.5);
        street
    }

    fn wait(&mut self, seconds: f32) -> &mut Self {
        (0..(seconds * FRAMES_PER_SECOND) as u32).for_each(|_| self.0.update());
        self
    }

    fn ride(&mut self, controls: Controls, seconds: f32) -> &mut Self {
        self.0.insert_resource(controls);
        self.wait(seconds)
    }

    fn walk(&mut self, push: Push, seconds: f32) -> &mut Self {
        self.0.insert_resource(Steps(push));
        self.wait(seconds)
    }

    /// He gets off or on, and has the time for it.
    fn press(&mut self) -> &mut Self {
        self.press_for(1.6)
    }

    fn press_for(&mut self, seconds: f32) -> &mut Self {
        self.0.world_mut().write_message(ChangeSeat);
        self.wait(seconds)
    }

    fn put<Who: Component>(&mut self, at: Vec3) -> &mut Self {
        let world = self.0.world_mut();
        let mut places = world.query_filtered::<&mut Position, With<Who>>();
        places.iter_mut(world).for_each(|mut place| place.0 = at);
        self
    }

    fn breaks(&mut self, broken: Broken) -> &mut Self {
        let world = self.0.world_mut();
        world.query::<&mut Damage>().iter_mut(world).for_each(|mut damage| damage.0 = broken);
        self
    }

    fn broken(&mut self) -> Broken {
        let world = self.0.world_mut();
        world.query::<&Damage>().iter(world).map(|damage| damage.0).next().unwrap_or_default()
    }

    fn mend(&mut self) -> &mut Self {
        self.0.world_mut().write_message(Mend);
        self.wait(0.1)
    }

    fn cash(&mut self) -> i64 {
        self.0.world().resource::<Purse>().wallet().cash
    }

    fn place<Who: Component>(&mut self) -> Option<Vec3> {
        let world = self.0.world_mut();
        let mut places = world.query_filtered::<&Transform, With<Who>>();
        places.single(world).ok().map(|place| place.translation)
    }

    fn count<Who: Component>(&mut self) -> usize {
        let world = self.0.world_mut();
        world.query_filtered::<(), With<Who>>().iter(world).count()
    }
}

#[test]
fn he_gets_off_next_to_the_bike_and_back_on() {
    let mut street = Street::new();
    street.press();
    let (bike, driver) = (street.place::<Bike>().unwrap(), street.place::<OnFoot>().unwrap());
    let away = bike.xz().distance(driver.xz());
    assert!((0.5..1.6).contains(&away), "{away} m away");
    assert_eq!(street.count::<OnStand>(), 1);
    street.press();
    assert_eq!((street.count::<OnFoot>(), street.count::<OnStand>()), (0, 0));
}

#[test]
fn he_does_not_walk_before_he_is_off_and_does_not_ride_before_he_sits() {
    let mut street = Street::new();
    street.press_for(0.1);
    let before = street.place::<OnFoot>().unwrap();
    street.walk(RUNS, 0.8);
    assert!(street.place::<OnFoot>().unwrap().distance(before) < 0.05, "he walked away");
    street.walk(RUNS, 1.0).walk(Push::default(), 0.5);
    assert!(street.place::<OnFoot>().unwrap().distance(before) > 1.0, "he never got off");

    let mut street = Street::new();
    let bike = street.press().place::<Bike>().unwrap();
    street.press_for(0.1).ride(FAST, 0.8);
    assert_eq!((street.count::<OnFoot>(), street.count::<OnStand>()), (1, 1));
    assert!(street.place::<Bike>().unwrap().distance(bike) < 0.05);
}

#[test]
fn he_walks_to_the_side_of_the_bike_before_he_gets_on() {
    let mut street = Street::new();
    let bike = street.press().place::<Bike>().unwrap();
    street.put::<OnFoot>(Vec3::new(bike.x + 1.9, HEIGHT / 2.0, bike.z)).wait(0.2).press_for(0.6);
    let driver = street.place::<OnFoot>().unwrap();
    assert!((0.6..1.2).contains(&(driver.x - bike.x)), "{driver} is not beside {bike}");
    street.wait(2.0);
    assert_eq!(street.count::<OnFoot>(), 0);
}

#[test]
fn he_never_jumps_off_a_bike_that_rides() {
    let mut street = Street::new();
    street.ride(FAST, 2.0).press();
    assert_eq!(street.count::<OnFoot>(), 0);
}

#[test]
fn he_walks_and_runs_on_the_ground_while_the_bike_stays() {
    for (push, speed) in [(WALKS, WALKING_SPEED), (RUNS, RUNNING_SPEED)] {
        let mut street = Street::new();
        let bike = street.press().place::<Bike>().unwrap();
        let from = street.walk(push, 1.0).place::<OnFoot>().unwrap();
        let to = street.walk(push, 2.0).place::<OnFoot>().unwrap();
        let measured = from.xz().distance(to.xz()) / 2.0;
        assert!((measured - speed).abs() < 0.1 * speed, "{measured} m/s for {speed}");
        assert!((to.y - HEIGHT / 2.0).abs() < 0.1, "his middle is at {}", to.y);
        assert!(street.place::<Bike>().unwrap().distance(bike) < 0.01);
    }
}

#[test]
fn he_stirs_the_water_with_longer_and_harder_steps_when_he_runs() {
    let mut street = Street::new();
    street.press();
    for (push, steps) in [(WALKS, Wades::PERSON), (RUNS, Wades::RUNNER), (WALKS, Wades::PERSON)] {
        street.walk(push, 1.0);
        let world = street.0.world_mut();
        let feet = world.query_filtered::<&Wades, With<OnFoot>>().single(world);
        assert_eq!(feet.ok(), Some(&steps));
    }
}

#[test]
fn he_walks_around_his_bike_and_not_through_it() {
    let mut street = Street::new();
    let bike = street.press().place::<Bike>().unwrap();
    let mut nearest = f32::MAX;
    for _ in 0..60 {
        // To the right, where the bike is.
        let driver = street.walk(Push { right: 1.0, ahead: 0.0 }, 0.05).place::<OnFoot>();
        nearest = nearest.min(driver.unwrap().xz().distance(bike.xz()));
    }
    assert!(nearest > 0.45, "{nearest} m from the middle of the bike");
    assert!(street.place::<Bike>().unwrap().distance(bike) < 0.01);
}

#[test]
fn he_gets_back_on_only_next_to_the_bike() {
    let mut street = Street::new();
    street.press().walk(RUNS, 2.0).press();
    assert_eq!(street.count::<OnFoot>(), 1);
}

#[test]
fn the_ground_is_there_wherever_he_goes_and_the_bike_still_rides_after() {
    let mut street = Street::new();
    street.press().walk(RUNS, 40.0);
    let driver = street.place::<OnFoot>().unwrap();
    assert!((driver.y - HEIGHT / 2.0).abs() < 0.3, "{driver}");
    assert!(street.place::<Bike>().unwrap().xz().distance(driver.xz()) > 100.0);

    let mut street = Street::new();
    let bike = street.press().press().place::<Bike>().unwrap();
    street.ride(FAST, 3.0);
    assert!(street.place::<Bike>().unwrap().distance(bike) > 5.0);
}

#[test]
fn he_mends_a_small_part_in_a_few_seconds_and_stays_there_meanwhile() {
    let lasts = Tariffs::shipped().unwrap().time.mend as f32;
    let broken = Broken::default().with(Part::Wheel).with(Part::Mirror);
    let mut street = Street::new();
    street.breaks(broken).press().mend();
    let before = street.place::<OnFoot>().unwrap();
    street.walk(RUNS, lasts - 1.0).press_for(0.1);
    assert_eq!((street.broken(), street.count::<Busy>()), (broken, 1));
    assert!(street.place::<OnFoot>().unwrap().distance(before) < 0.1, "he walked away");
    street.walk(Push::default(), 1.5);
    assert_eq!((street.broken(), street.count::<Busy>()), (Broken::default().with(Part::Wheel), 0));
    street.mend();
    assert_eq!(street.count::<Busy>(), 0, "a wheel needs the shop");
}

#[test]
fn he_pays_at_the_kiosk_only_on_foot() {
    let mut street = Street::new();
    street.0.world_mut().resource_mut::<Purse>().update(|wallet| wallet.cash = 1_000);
    street.put::<Bike>(Vec3::new(KIOSK.x - 3.0, 0.55, KIOSK.y)).wait(3.0);
    assert_eq!(street.cash(), 1_000, "nobody gets off to pay");
    street.press().put::<OnFoot>(Vec3::new(KIOSK.x, HEIGHT / 2.0, KIOSK.y + 2.0)).wait(1.5);
    assert_eq!((street.cash(), street.count::<Busy>()), (0, 1));
    street.wait(Tariffs::shipped().unwrap().time.pay as f32);
    assert_eq!(street.count::<Busy>(), 0);
}
