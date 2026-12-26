//! What a ride pays. The rule is in [`crate::fare`].

use serde::Deserialize;

/// Money a passenger brings.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Income {
    /// What every ride costs, however short.
    pub start: i64,
    /// For each kilometre of the normal way.
    pub per_km: i64,
    /// For a kilometre with average danger of an accident.
    pub accidents_per_km: i64,
    /// For a kilometre without street lamps, at night.
    pub thieves_per_km: i64,
    /// For each police check to expect.
    pub per_check: i64,
    /// Prices are whole coins of this value.
    pub coin: i64,
    /// Extra for a smooth, quick ride.
    pub tip: i64,
    /// What moves the price from one ride to the next.
    pub variation: Variation,
    /// What some quarters add for a clean bike and a good driver.
    pub standards: Standards,
}

/// What moves the price of the same way from one ride to the next, as shares of it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variation {
    /// All of it together, up or down.
    pub most: f32,
    /// In the rain.
    pub rain: f32,
    /// When everyone goes to work or home.
    pub rush_hour: f32,
    /// In the heat of the day.
    pub quiet_hour: f32,
    /// For a client who is late.
    pub rushed: f32,
    /// For a client who has all day.
    pub unhurried: f32,
    /// How far a client bargains, up or down.
    pub bargain: f32,
}

/// What the clients of some quarters add at most, as shares of the price. The rule is in
/// [`crate::standards`].
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Standards {
    /// Around the ministries.
    pub offices: f32,
    /// Beside villas.
    pub villas: f32,
    /// Beside banks.
    pub banks: f32,
}
