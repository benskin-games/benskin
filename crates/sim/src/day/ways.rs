//! How far the clients of a simulated day go, and what they pay for it.

use fastrand::Rng;

use super::NIGHTFALL;
use crate::{
    destination::{Way, ride_seconds},
    fare::{Conditions, Fare},
    hurry::Hurry,
    tariffs::Tariffs,
    weather::Weather,
};

/// Keeps where the clients go apart from the other luck of a day.
const WAYS_SEED: u64 = 0xD157_A9CE_5EED_0083;

/// Where the clients of this day go.
pub(super) fn dice(seed: u64) -> Rng {
    Rng::with_seed(seed ^ WAYS_SEED)
}

/// How long the driver is busy with a ride on which the chances of a day are the usual ones, in
/// seconds: a check, or a crash.
const USUAL_RIDE: f32 = 80.0;
/// The first and the last hour of a day.
const HOURS: (f32, f32) = (7.0, 22.0);

/// The hour at this second of the day.
pub(super) fn hour(second: u32, tariffs: &Tariffs) -> f32 {
    HOURS.0 + (HOURS.1 - HOURS.0) * second as f32 / tariffs.time.day as f32
}

/// One client of a simulated day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Wish {
    pub(super) way: Way,
    pub(super) hurry: Hurry,
    pub(super) gives_in: f32,
}

impl Wish {
    pub(super) fn rolled(rng: &mut Rng) -> Self {
        let way = Way::usual(ride_seconds(rng.f32()));
        Self { way, hurry: Hurry::ALL[rng.usize(..Hurry::ALL.len())], gives_in: rng.f32() }
    }

    /// How many usual rides this one is worth, for what can happen on it.
    pub(super) fn exposure(&self, tariffs: &Tariffs) -> f32 {
        (tariffs.time.ride as f32 + self.way.seconds) / USUAL_RIDE
    }

    /// What they pay when they get on at this second of the day.
    pub(super) fn fare(&self, tariffs: &Tariffs, weather: Weather, second: u32) -> Fare {
        let now = Conditions {
            weather,
            is_dark: second as f32 > NIGHTFALL * tariffs.time.day as f32,
            hour: hour(second, tariffs),
            hurry: self.hurry,
            gives_in: self.gives_in,
        };
        tariffs.income.fare(&self.way, &now)
    }
}
