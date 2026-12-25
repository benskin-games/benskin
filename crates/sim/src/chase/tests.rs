//! Rides past animals, without an engine.

use super::{
    animal::{Animal, Event, Phase, UNDER_A_BIKE, WARNING, farthest},
    plane::{Place, distance},
    *,
};
use crate::{comfort, map::Area, noise::Reaction, riding::TOP_SPEED};
use fastrand::Rng;

const STEP: f32 = 1.0 / 64.0;
const HOME: Place = (5.6, 0.0);

fn animal(beast: Beast) -> Animal {
    Animal::new(Home { beast, at: HOME, towards: (-1.0, 0.0) }, 7)
}

/// A bike that rides towards `-z` in the middle of the road.
fn bike(z: f32, speed: f32) -> Prey {
    let (ahead, velocity) = ((0.0, -1.0), (0.0, -speed));
    Prey { id: 1, kind: Kind::Bike, at: (0.0, z), velocity, ahead }
}

fn person(x: f32, z: f32) -> Prey {
    let at = (x, z);
    Prey { id: 2, kind: Kind::Person, at, velocity: (0.0, 0.0), ahead: (1.0, 0.0) }
}

/// What an animal does in 30 seconds while a bike rides past. Its speed
/// depends on where it is.
fn ride_past(animal: &mut Animal, speed: impl Fn(f32) -> f32) -> Vec<Event> {
    let mut z = 40.0;
    (0..30 * 64)
        .filter_map(|_| {
            z -= speed(z) * STEP;
            animal.step(&[bike(z, speed(z))], |_| true, STEP)
        })
        .collect()
}

#[test]
fn a_slow_bike_is_bitten_once_and_a_fast_one_gets_away() {
    for beast in [Beast::Dog, Beast::Goat] {
        let slow = ride_past(&mut animal(beast), |_| 5.0);
        assert_eq!(slow, [Event::Chases(1), Event::Bites(1)], "{beast:?}");
        let fast = ride_past(&mut animal(beast), |_| TOP_SPEED);
        assert_eq!(fast, [Event::Chases(1)], "{beast:?}");
    }
}

#[test]
fn a_bike_that_stops_in_time_is_left_alone() {
    let speed = |z: f32| if z > -6.0 { TOP_SPEED } else { 0.0 };
    let mut dog = animal(Beast::Dog);
    // The dog gets there, sees that nobody runs, and goes home.
    assert_eq!(ride_past(&mut dog, speed), [Event::Chases(1)]);
    assert_eq!(dog.at(), HOME);
}

#[test]
fn a_bike_that_stands_is_never_chased() {
    let mut dog = animal(Beast::Dog);
    assert!((0..64 * 20).all(|_| dog.step(&[bike(0.0, 0.0)], |_| true, STEP).is_none()));
}

#[test]
fn everyone_is_warned_before_the_run() {
    let mut dog = animal(Beast::Dog);
    let mut warned = 0.0;
    let mut z = 40.0;
    while !matches!(dog.phase(), Phase::Chases(..)) {
        z -= TOP_SPEED * STEP;
        dog.step(&[bike(z, TOP_SPEED)], |_| true, STEP);
        if matches!(dog.phase(), Phase::Watches(..)) {
            assert_eq!(dog.at(), HOME);
            warned += STEP;
        }
    }
    assert!(warned >= WARNING, "{warned}");
    assert!(z < 0.0, "the dog ran in front of the bike, at {z}");
}

#[test]
fn after_a_bite_it_takes_the_scrap_home_and_stays_calm() {
    let mut dog = animal(Beast::Dog);
    let mut z = 40.0;
    let mut carried = 0;
    while carried == 0 || dog.has_cloth() {
        z -= 5.0 * STEP;
        dog.step(&[bike(z, 5.0)], |_| true, STEP);
        carried += u32::from(dog.has_cloth());
    }
    assert!(carried > 64, "{carried}");
    assert_eq!((dog.at(), dog.has_cloth()), (HOME, false));
    // Another bike passes at once, in peace.
    z = 10.0;
    for _ in 0..64 * 4 {
        z -= 5.0 * STEP;
        assert_eq!(dog.step(&[bike(z, 5.0)], |_| true, STEP), None);
    }
}

#[test]
fn no_client_minds_a_bite_and_no_bike_goes_backwards() {
    for speed in [0.0, 0.4, 5.0, -3.0, TOP_SPEED] {
        assert!(!comfort::is_felt(tug(speed)), "{speed}");
        assert!((speed - tug(speed)) * speed >= 0.0, "{speed}");
    }
    assert!(!wobble(true).is_over());
}

#[test]
fn nobody_is_under_a_bike_for_long() {
    let mut dog = animal(Beast::Dog);
    dog.at = (0.1, 0.0);
    for _ in 0..8 {
        dog.step(&[bike(0.0, 0.0)], |_| true, STEP);
    }
    assert!(dog.at().0.abs() >= UNDER_A_BIKE.1 - 1e-3, "{:?}", dog.at());
}

#[test]
fn a_wall_stops_an_animal() {
    let mut dog = animal(Beast::Dog);
    let wall = Area::around((3.0, 0.0), (0.5, 100.0));
    let is_free = |at: Place| !wall.contains(at.0, at.1);
    let mut z = 40.0;
    for _ in 0..64 * 30 {
        z -= 5.0 * STEP;
        assert!(!matches!(dog.step(&[bike(z, 5.0)], is_free, STEP), Some(Event::Bites(_))));
        assert!(is_free(dog.at()));
    }
}

#[test]
fn a_hen_goes_for_whoever_steps_too_close_and_pecks_three_times() {
    let mut hen = animal(Beast::Hen);
    let events: Vec<_> = (0..64 * 8)
        .filter_map(|_| hen.step(&[person(HOME.0 - 1.0, 0.0)], |_| true, STEP))
        .collect();
    assert_eq!(events, [Event::Chases(2), Event::Bites(2), Event::Bites(2), Event::Bites(2)]);
}

#[test]
fn a_hen_sometimes_goes_for_someone_who_only_stands_near() {
    let attacks = |seconds: usize| {
        let started = |seed: &u64| {
            let mut hen = animal(Beast::Hen);
            hen.rng = Rng::with_seed(*seed);
            (0..64 * seconds).any(|_| hen.step(&[person(2.0, 0.0)], |_| true, STEP).is_some())
        };
        (0..100_u64).filter(started).count()
    };
    assert!((10..60).contains(&attacks(5)), "{}", attacks(5));
    assert!(attacks(60) > 90, "{}", attacks(60));
}

#[test]
fn hens_leave_bikes_alone_and_dogs_leave_people_alone() {
    assert!(ride_past(&mut animal(Beast::Hen), |_| 3.0).is_empty());
    let mut dog = animal(Beast::Dog);
    let someone = [person(HOME.0 - 1.0, 0.0)];
    assert!((0..64 * 20).all(|_| dog.step(&someone, |_| true, STEP).is_none()));
}

#[test]
fn nobody_ever_goes_farther_than_promised() {
    let mut dog = animal(Beast::Dog);
    let mut z = 40.0;
    for _ in 0..64 * 20 {
        z -= 9.4 * STEP;
        dog.step(&[bike(z, 9.4)], |_| true, STEP);
        assert!(distance(dog.at(), HOME) <= farthest());
    }
}

#[test]
fn a_loud_noise_ends_a_chase_and_the_animal_comes_back() {
    let mut dog = animal(Beast::Dog);
    let chases = |dog: &Animal| matches!(dog.phase(), Phase::Chases(..));
    let mut z = 40.0;
    while !chases(&dog) {
        z -= 5.0 * STEP;
        dog.step(&[bike(z, 5.0)], |_| true, STEP);
    }
    let noise = (0.0, z);
    dog.hears(Reaction::Starts, noise, 2.0);
    assert!(chases(&dog), "it only goes on");
    dog.hears(Reaction::Flees, noise, 5.0);
    let before = distance(dog.at(), noise);
    (0..64 * 2).for_each(|_| assert_eq!(dog.step(&[bike(z, 5.0)], |_| true, STEP), None));
    assert!(distance(dog.at(), noise) > before + 3.0);
    (0..64 * 30).for_each(|_| _ = dog.step(&[], |_| true, STEP));
    assert!(distance(dog.at(), HOME) < 0.1);
}

#[test]
fn an_animal_at_home_looks_where_a_noise_comes_from() {
    let mut goat = animal(Beast::Goat);
    goat.hears(Reaction::Looks, (HOME.0, 30.0), 2.0);
    assert!(goat.facing().1 > 0.99);
}
