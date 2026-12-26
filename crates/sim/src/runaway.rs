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
    slip,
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
    /// How fast they run on this ground, in metres per second.
    speed: f32,
}

impl Runaway {
    /// Someone who just jumped off at `place` and runs towards `direction`.
    #[must_use]
    pub fn from(place: (f32, f32), direction: (f32, f32)) -> Self {
        let velocity = scaled(unit(direction), RUNNING_SPEED);
        Self { place, velocity, since: 0.0, chased: 0.0, speed: RUNNING_SPEED }
    }

    /// Tells the runner how much of the dry grip is left. With less, they run more slowly.
    pub fn runs_on(&mut self, grip: f32) {
        self.speed = RUNNING_SPEED * slip::on_foot(grip);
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

    /// What the runner, who owes this price, left the driver with once the chase is over.
    #[must_use]
    pub fn outcome(&self, end: End, price: i64, tariffs: &Tariffs) -> RunawayOutcome {
        let response =
            if self.chased > 0.0 { RunawayResponse::Chase } else { RunawayResponse::LetGo };
        // Someone else on the bike already lost patience, second by second.
        let outcome = resolve_runaway(response, end == End::Caught, false, price, tariffs);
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
        self.velocity = scaled(direction, self.speed);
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
mod tests;
