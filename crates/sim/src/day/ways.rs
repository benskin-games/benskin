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

/// How long the driver is busy with a ride on which the chances of a day are the usual ones, in
/// seconds: a check, or a crash.
const USUAL_RIDE: f32 = 80.0;
/// The first and the last hour of a day.
const HOURS: (f32, f32) = (7.0, 22.0);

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
        let share = second as f32 / tariffs.time.day as f32;
        let now = Conditions {
            weather,
            is_dark: share > NIGHTFALL,
            hour: HOURS.0 + (HOURS.1 - HOURS.0) * share,
            hurry: self.hurry,
            gives_in: self.gives_in,
        };
        tariffs.income.fare(&self.way, &now)
    }
}
