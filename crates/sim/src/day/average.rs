//! Simulated days in a row, and what they bring on average.

use super::{DayReport, Driver, play, play_under};
use crate::{
    tariffs::Tariffs,
    weather::{Sky, Weather},
};

/// Plays days in a row, with the seeds that follow `first_seed`. What is on the bike and
/// in the wallet in the evening is still there the next morning, a debt and broken parts included. So is what the
/// other riders think.
#[must_use]
pub fn play_in_a_row(
    driver: impl Into<Driver>,
    tariffs: &Tariffs,
    first_seed: u64,
    days: u32,
) -> Vec<DayReport> {
    let mut driver = driver.into();
    (0..u64::from(days))
        .map(|day| {
            let report = play(driver, tariffs, first_seed + day);
            driver.kit = report.kit;
            driver.broken = report.broken;
            driver.wallet = report.wallet;
            driver.loan = report.loan;
            driver.respect = report.respect;
            driver.owners = report.owners;
            driver.closed = report.closed;
            driver.is_wanted = report.is_wanted;
            report
        })
        .collect()
}

/// Average net result over many days, in FCFA.
#[must_use]
pub fn average_net(driver: impl Into<Driver>, tariffs: &Tariffs, days: u32) -> i64 {
    let driver = driver.into();
    average(days, |seed| play(driver, tariffs, seed))
}

/// Average net result of one day over many runs of `days` days in a row, in FCFA. What the other
/// riders think has time to grow.
#[must_use]
pub fn average_net_in_a_row(
    driver: impl Into<Driver>,
    tariffs: &Tariffs,
    runs: u32,
    days: u32,
) -> i64 {
    let driver = driver.into();
    let run = |run| play_in_a_row(driver, tariffs, u64::from(run * days), days);
    let total: i64 = (0..runs).flat_map(run).map(|day| day.net).sum();
    total / i64::from(runs * days).max(1)
}

/// Average net result over many days of the same weather, in FCFA.
#[must_use]
pub fn average_net_in(
    weather: Weather,
    driver: impl Into<Driver>,
    tariffs: &Tariffs,
    days: u32,
) -> i64 {
    let (sky, driver) = (Sky::always(weather), driver.into());
    average(days, |seed| play_under(&sky, driver, tariffs, seed))
}

fn average(days: u32, play: impl Fn(u64) -> DayReport) -> i64 {
    if days == 0 {
        return 0;
    }
    let total: i64 = (0..days).map(|day| play(u64::from(day)).net).sum();
    total / i64::from(days)
}
