use super::*;
use crate::{
    comfort::Mood,
    riding::{TOP_SPEED, next_speed, turn_rate},
    weather::Weather,
};

const STEP: f32 = 1.0 / 64.0;
const STREET: Bounds = Bounds { middle: (0.0, 0.0), half: (290.0, 12.0), ahead: (0.0, 1.0) };

fn tariffs() -> Tariffs {
    Tariffs::shipped().unwrap()
}

/// A driver on the shared rules of riding, who starts at rest and looks towards -z.
struct Driver {
    place: (f32, f32),
    angle: f32,
    speed: f32,
}

impl Driver {
    fn new() -> Self {
        Self { place: (0.0, 0.0), angle: 0.0, speed: 0.0 }
    }

    fn ahead(&self) -> (f32, f32) {
        (-self.angle.sin(), -self.angle.cos())
    }

    fn ride(&mut self, throttle: f32, steer: f32) -> Pursuer {
        self.speed = next_speed(self.speed, throttle, STEP);
        self.angle += turn_rate(self.speed, steer) * STEP;
        let velocity = scaled(self.ahead(), self.speed);
        self.place = (self.place.0 + velocity.0 * STEP, self.place.1 + velocity.1 * STEP);
        Pursuer { place: self.place, velocity }
    }

    /// Rides after `runner`, never faster than `close_speed` when near.
    fn chase(&mut self, runner: &Runaway, close_speed: f32) -> Pursuer {
        let to = minus(runner.place(), self.place);
        let ahead = self.ahead();
        // Left is positive.
        let side = ahead.1 * to.0 - ahead.0 * to.1;
        let steer = side.atan2(dot(ahead, to)).clamp(-1.0, 1.0);
        let wanted = if length(to) < 12.0 { close_speed } else { TOP_SPEED };
        self.ride(wanted / TOP_SPEED, steer)
    }
}

/// The end, how long it took, and the runner.
fn chase(
    direction: (f32, f32),
    others: &mut [Comfort],
    mut ride: impl FnMut(&mut Driver, &Runaway) -> Pursuer,
) -> (End, f32, Runaway) {
    let mut runner = Runaway::from((0.0, 0.7), direction);
    let mut driver = Driver::new();
    let longest = tariffs().time.chase;
    for step in 1..10_000u16 {
        let bike = ride(&mut driver, &runner);
        if let Some(end) = runner.run(&bike, others.iter_mut(), STREET, longest, STEP) {
            return (end, f32::from(step) * STEP, runner);
        }
    }
    panic!("the chase never ends");
}

/// Sixteen ways to run off, all around the bike.
fn directions() -> impl Iterator<Item = (f32, f32)> {
    (0..16u8).map(|way| turned((1.0, 0.0), f32::from(way) * std::f32::consts::TAU / 16.0))
}

fn caught(close_speed: f32) -> usize {
    directions()
        .filter(|&way| {
            chase(way, &mut [], |driver, runner| driver.chase(runner, close_speed)).0 == End::Caught
        })
        .count()
}

#[test]
fn a_driver_who_slows_down_close_to_the_runner_catches_them() {
    assert!(caught(7.0) >= 12, "only {} of 16", caught(7.0));
}

#[test]
fn a_driver_who_charges_catches_nobody() {
    assert_eq!(caught(TOP_SPEED), 0);
}

#[test]
fn a_chase_never_lasts_more_than_twenty_seconds() {
    for close_speed in [5.0, 7.0, 9.0, TOP_SPEED] {
        for way in directions() {
            let (_, seconds, _) =
                chase(way, &mut [], |driver, runner| driver.chase(runner, close_speed));
            assert!(seconds <= 20.0, "{seconds} s at {close_speed} m/s");
        }
    }
}

#[test]
fn a_driver_who_rides_on_or_stays_loses_only_the_fare() {
    for throttle in [0.0, 1.0] {
        for way in [(1.0, 0.0), (-1.0, 0.0), (1.0, 1.0)] {
            let mut other = [Comfort::default()];
            let (end, seconds, runner) =
                chase(way, &mut other, |driver, _| driver.ride(throttle, 0.0));
            let outcome = runner.outcome(end, 300, &tariffs());
            assert_eq!((end, outcome.recovered), (End::Gone, 0));
            assert_eq!(other[0].mood(), Mood::Calm);
            assert!(throttle == 0.0 || seconds < 10.0, "still followed after {seconds} s");
        }
    }
}

#[test]
fn a_driver_who_never_moves_never_chased() {
    let mut other = [Comfort::default()];
    let (end, _, runner) = chase((1.0, 0.0), &mut other, |driver, _| driver.ride(0.0, 0.0));
    let nothing = RunawayOutcome { recovered: 0, tip_lost: 0, delay: 0 };
    assert_eq!(runner.outcome(end, 300, &tariffs()), nothing);
    assert_eq!(other, [Comfort::default()]);
}

#[test]
fn a_caught_runner_pays_the_fare() {
    let runner = Runaway { chased: 4.2, ..Runaway::from((0.0, 0.0), (1.0, 0.0)) };
    let tariffs = tariffs();
    let outcome = runner.outcome(End::Caught, 850, &tariffs);
    assert_eq!((outcome.recovered, outcome.delay), (850, 5));
    assert_eq!(runner.outcome(End::Gone, 850, &tariffs).recovered, 0);
}

#[test]
fn a_chase_costs_the_other_client_patience_as_long_as_it_lasts() {
    let mut other = [Comfort::default()];
    let (_, _, runner) = chase((1.0, 0.0), &mut other, |driver, runner| driver.chase(runner, 7.0));
    let mut expected = Comfort::default();
    for _ in 0..(runner.chased / STEP).round() as u32 {
        expected.chase(STEP);
    }
    assert!(runner.chased > 0.0);
    assert_eq!(other, [expected]);
}

/// The longest chase takes the tip of a calm client, and never loses them on its own.
#[test]
fn the_longest_chase_worries_a_calm_client_in_every_weather() {
    for weather in [Weather::Dry, Weather::StrongSun, Weather::Rain] {
        let mut other = Comfort::with_patience(weather.patience(false));
        other.chase(tariffs().time.chase as f32);
        assert_eq!(other.mood(), Mood::Worried, "{weather:?}");
    }
}

#[test]
fn the_runner_stays_in_the_street() {
    let mut runner = Runaway::from((11.0, 289.0), (1.0, 1.0));
    let behind = Pursuer { place: (5.0, 283.0), velocity: (0.0, 0.0) };
    for _ in 0..600 {
        runner.run(&behind, [], STREET, 1_000, STEP);
        let (x, z) = runner.place();
        assert!(x.abs() < 12.2 && z.abs() < 290.2, "the runner is at {x}, {z}");
    }
}

#[test]
fn a_driver_on_top_of_the_runner_is_safe() {
    let mut runner = Runaway::from((0.0, 0.0), (0.0, 0.0));
    let here = Pursuer { place: (0.0, 0.0), velocity: (0.0, 0.0) };
    runner.run(&here, [], STREET, 20, STEP);
    assert!(runner.place().0.is_finite() && runner.place().1.is_finite());
}

/// How long the plan takes to reach this at a steady speed, from `away` metres.
fn until(plan: &mut Plan, mut away: f32, speed: f32, wanted: Nerves) -> Option<f32> {
    (1..4_000u16)
        .find(|_| {
            away -= speed * STEP;
            plan.ride(away.abs(), speed, STEP) == wanted
        })
        .map(|step| f32::from(step) * STEP)
}

#[test]
fn the_clue_comes_three_seconds_before_the_jump_even_at_full_speed() {
    let mut plan = Plan::default();
    assert!(until(&mut plan, 100.0, 14.0, Nerves::LooksAround).is_some());
    let warned = until(&mut plan, NERVOUS_FROM, 0.0, Nerves::Jumps);
    assert!(warned.is_some_and(|seconds| seconds >= CLUE_SECONDS - 0.1), "{warned:?}");
}

#[test]
fn the_client_never_jumps_off_a_bike_that_rides_or_far_from_the_place() {
    assert_eq!(until(&mut Plan::default(), 100.0, 5.0, Nerves::Jumps), None);
    assert_eq!(until(&mut Plan::default(), 100.0, 0.0, Nerves::Jumps), None);
}

/// The driver cannot calm the client down by turning back.
#[test]
fn a_nervous_client_still_jumps_far_from_the_place() {
    let mut plan = Plan::default();
    plan.ride(NERVOUS_FROM, 10.0, STEP);
    assert!(until(&mut plan, 200.0, 0.0, Nerves::Jumps).is_some());
}
