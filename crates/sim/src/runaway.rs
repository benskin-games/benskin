//! A client who jumps off without paying and runs. The driver chases or rides on.
//!
//! Nothing asks the driver to choose: riding after the runner is the chase, and riding on lets
//! them go. The runner is slower than a bike but turns at once, so a driver who charges misses,
//! and one who slows down close to the runner catches them. Nobody is ever hit.
//!
//! Places are in metres, as `(x, z)` on the ground.

use crate::{
    comfort::Comfort,
    passenger::{RunawayOutcome, RunawayResponse, STOPPED, resolve_runaway},
    tariffs::Tariffs,
};

/// The driver always sees the clue for at least this long before the jump, in seconds.
const CLUE_SECONDS: f32 = 3.0;
/// The clue starts this close to where the client said they go, in metres: before the place where
/// an honest client holds the fare up.
const NERVOUS_FROM: f32 = 45.0;

/// How fast the runner goes, in metres per second.
pub const RUNNING_SPEED: f32 = 5.0;
/// The driver catches a runner who is this close, in metres.
const REACH: f32 = 1.8;
/// A driver on a faster bike cannot catch anyone, in metres per second.
const GRAB_SPEED: f32 = 8.0;
/// Nobody is caught before this, in seconds: the runner starts next to the bike.
const HEAD_START: f32 = 2.0;
/// The runner jumps aside from a fast bike at this distance, in metres.
const DODGES_FROM: f32 = 7.0;
/// Further than this, the driver has let the runner go, in metres.
const LOST_FROM: f32 = 30.0;
/// A bike that comes this fast towards the runner is chasing them, in metres per second.
const CHASING_SPEED: f32 = 2.0;
/// The runner changes side this often, in seconds.
const WEAVES_EVERY: f32 = 1.5;
/// How far the runner turns away from the straight line, in radians.
const WEAVE: f32 = 0.7;

/// What a client who plans to flee shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nerves {
    /// Sits like any other client.
    Quiet,
    /// Leans out and looks for a way off: the clue.
    LooksAround,
    /// Jumps off now.
    Jumps,
}

/// The plan of a client who will flee.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Plan {
    /// Whether the clue has started. It never stops before the jump.
    nervous: bool,
    /// How long the client has shown the clue, in seconds.
    shown: f32,
}

impl Plan {
    /// Rides on for a moment, `away` metres from where the client said they go. The client jumps the first time that the bike stops, once the
    /// driver had the time to see the clue.
    pub fn ride(&mut self, away: f32, speed: f32, seconds: f32) -> Nerves {
        self.nervous |= away <= NERVOUS_FROM;
        if !self.nervous {
            return Nerves::Quiet;
        }
        self.shown += seconds;
        if self.shown >= CLUE_SECONDS && speed.abs() < STOPPED {
            Nerves::Jumps
        } else {
            Nerves::LooksAround
        }
    }
}

/// The driver's bike, as the runner sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pursuer {
    /// Where the bike is.
    pub place: (f32, f32),
    /// In metres per second.
    pub velocity: (f32, f32),
}

/// Where the runner is allowed to go, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    /// The middle of the street.
    pub middle: (f32, f32),
    /// How far from the middle, along the street and across it.
    pub half: (f32, f32),
    /// The direction of the street, with the length 1.
    pub ahead: (f32, f32),
}

/// How the runner left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// The driver caught them, and they pay the fare.
    Caught,
    /// They got away with the fare.
    Gone,
}

/// A client on the run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Runaway {
    place: (f32, f32),
    velocity: (f32, f32),
    /// How long they have run, in seconds.
    since: f32,
    /// How long the driver has chased them, in seconds.
    chased: f32,
}

impl Runaway {
    /// Someone who just jumped off at `place` and runs towards `direction`.
    #[must_use]
    pub fn from(place: (f32, f32), direction: (f32, f32)) -> Self {
        Self { place, velocity: scaled(unit(direction), RUNNING_SPEED), since: 0.0, chased: 0.0 }
    }

    /// Where the runner is.
    #[must_use]
    pub fn place(&self) -> (f32, f32) {
        self.place
    }

    /// Where the runner goes, in metres per second.
    #[must_use]
    pub fn velocity(&self) -> (f32, f32) {
        self.velocity
    }

    /// Whether the driver rides after the runner.
    #[must_use]
    pub fn is_chased_by(&self, driver: &Pursuer) -> bool {
        dot(driver.velocity, unit(minus(self.place, driver.place))) > CHASING_SPEED
    }

    /// Runs for a moment. A chase that lasts `longest` seconds is over, wherever the driver is.
    ///
    /// Someone else on the bike minds only the seconds of the chase, not the runner.
    pub fn run<'a>(
        &mut self,
        driver: &Pursuer,
        others: impl IntoIterator<Item = &'a mut Comfort>,
        bounds: Bounds,
        longest: u32,
        seconds: f32,
    ) -> Option<End> {
        self.since += seconds;
        if self.is_chased_by(driver) {
            self.chased += seconds;
            others.into_iter().for_each(|other| other.chase(seconds));
        }
        self.flee(driver, bounds, seconds);

        let distance = length(minus(self.place, driver.place));
        let catchable = self.chased > 0.0 && self.since > HEAD_START;
        if self.since >= longest as f32 || distance > LOST_FROM {
            Some(End::Gone)
        } else if distance < REACH && catchable && length(driver.velocity) <= GRAB_SPEED {
            Some(End::Caught)
        } else {
            None
        }
    }

    /// What the runner left the driver with, once the chase is over.
    #[must_use]
    pub fn outcome(&self, end: End, tariffs: &Tariffs) -> RunawayOutcome {
        let response =
            if self.chased > 0.0 { RunawayResponse::Chase } else { RunawayResponse::LetGo };
        // Someone else on the bike already lost patience, second by second.
        let outcome = resolve_runaway(response, end == End::Caught, false, tariffs);
        RunawayOutcome { delay: self.chased.ceil() as u32, ..outcome }
    }

    fn flee(&mut self, driver: &Pursuer, bounds: Bounds, seconds: f32) {
        let away = minus(self.place, driver.place);
        let speed = length(driver.velocity);
        let charged = speed > GRAB_SPEED && length(away) < DODGES_FROM;
        let mut direction = if charged && self.is_chased_by(driver) {
            // Straight out of the way, on the side where the runner already is.
            let right = turned(unit(driver.velocity), std::f32::consts::FRAC_PI_2);
            scaled(right, if dot(right, away) < 0.0 { -1.0 } else { 1.0 })
        } else if self.since < WEAVES_EVERY {
            unit(self.velocity)
        } else {
            let left = ((self.since / WEAVES_EVERY) as u32).is_multiple_of(2);
            turned(unit(away), if left { WEAVE } else { -WEAVE })
        };
        // At the edge, the runner turns back into the street.
        let (x, z) = self.place;
        let from_the_middle = minus(self.place, bounds.middle);
        let sides = [bounds.ahead, (-bounds.ahead.1, bounds.ahead.0)];
        for (side, half) in sides.into_iter().zip([bounds.half.0, bounds.half.1]) {
            let (out, going) = (dot(from_the_middle, side), dot(direction, side));
            if out.abs() >= half && out * going > 0.0 {
                direction = minus(direction, scaled(side, 2.0 * going));
            }
        }
        self.velocity = scaled(direction, RUNNING_SPEED);
        self.place = (x + self.velocity.0 * seconds, z + self.velocity.1 * seconds);
    }
}

fn dot(one: (f32, f32), other: (f32, f32)) -> f32 {
    one.0 * other.0 + one.1 * other.1
}

fn length(of: (f32, f32)) -> f32 {
    of.0.hypot(of.1)
}

fn minus(one: (f32, f32), other: (f32, f32)) -> (f32, f32) {
    (one.0 - other.0, one.1 - other.1)
}

fn scaled(of: (f32, f32), by: f32) -> (f32, f32) {
    (of.0 * by, of.1 * by)
}

/// The same direction, one metre long. Any direction does when there is none.
fn unit(of: (f32, f32)) -> (f32, f32) {
    let length = length(of);
    if length > f32::EPSILON { scaled(of, 1.0 / length) } else { (1.0, 0.0) }
}

fn turned((x, z): (f32, f32), angle: f32) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    (x * cos - z * sin, x * sin + z * cos)
}

#[cfg(test)]
mod tests {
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
                chase(way, &mut [], |driver, runner| driver.chase(runner, close_speed)).0
                    == End::Caught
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
                let outcome = runner.outcome(end, &tariffs());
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
        assert_eq!(runner.outcome(end, &tariffs()), nothing);
        assert_eq!(other, [Comfort::default()]);
    }

    #[test]
    fn a_caught_runner_pays_the_fare() {
        let runner = Runaway { chased: 4.2, ..Runaway::from((0.0, 0.0), (1.0, 0.0)) };
        let tariffs = tariffs();
        let outcome = runner.outcome(End::Caught, &tariffs);
        assert_eq!((outcome.recovered, outcome.delay), (tariffs.income.fare, 5));
        assert_eq!(runner.outcome(End::Gone, &tariffs).recovered, 0);
    }

    #[test]
    fn a_chase_costs_the_other_client_patience_as_long_as_it_lasts() {
        let mut other = [Comfort::default()];
        let (_, _, runner) =
            chase((1.0, 0.0), &mut other, |driver, runner| driver.chase(runner, 7.0));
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
}
