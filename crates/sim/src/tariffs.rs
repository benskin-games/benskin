//! Prices and durations, read from `data/tariffs.toml`.

use serde::Deserialize;

/// Why a tariff file was refused.
#[derive(Debug, thiserror::Error)]
pub enum TariffError {
    /// The file is not valid TOML or misses a field.
    #[error("invalid tariff file: {0}")]
    Parse(#[from] toml::de::Error),
    /// A ride must take time, or a day would never end.
    #[error("time.ride must be greater than zero")]
    ZeroRide,
    /// Rain shortens a ride, but the ride must still take time.
    #[error("time.saved_by_rain must be less than time.ride")]
    NoRideInTheRain,
    /// A purchase must never give money.
    #[error("no price in shop may be negative")]
    NegativePrice,
}

/// Every number the game balance depends on.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tariffs {
    /// Whether the team has replaced the placeholder amounts.
    pub calibrated: bool,
    /// Money a passenger brings.
    pub income: Income,
    /// Running costs.
    pub costs: Costs,
    /// Amounts asked at a police checkpoint.
    pub checkpoint: CheckpointTariffs,
    /// Prices at the counter of the repair shop.
    pub shop: ShopTariffs,
    /// Durations in seconds.
    pub time: Durations,
}

/// Money a passenger brings.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Income {
    /// Price of a ride.
    pub fare: i64,
    /// Extra for a smooth, quick ride.
    pub tip: i64,
}

/// Running costs.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Costs {
    /// Fuel burnt by one ride.
    pub fuel_per_ride: i64,
    /// Repairing the bike after an assault.
    pub repair: i64,
    /// What the owner of the bike expects every evening.
    pub owner_fee: i64,
    /// Fee for one mobile money deposit.
    pub deposit_fee: i64,
}

/// Amounts asked at a police checkpoint.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckpointTariffs {
    /// Official fine.
    pub fine: i64,
    /// Bribe after bargaining.
    pub gombo: i64,
}

/// Prices at the counter of the repair shop. Each object is bought once.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShopTariffs {
    /// An umbrella that shelters the driver and the client.
    pub umbrella: i64,
    /// A padlock for the parked bike.
    pub padlock: i64,
    /// A luxurious finish.
    pub finish: i64,
}

/// Durations in seconds.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Durations {
    /// Length of a working day.
    pub day: u32,
    /// Length of an ordinary ride.
    pub ride: u32,
    /// How much sooner the next client comes in the rain.
    pub saved_by_rain: u32,
    /// Lost each time a client refuses the bike.
    pub refusal: u32,
    /// One purchase at the counter.
    pub shop_visit: u32,
    /// The longest chase after a client who fled.
    pub chase: u32,
    /// The detour to a mobile money kiosk, and the wait there.
    pub deposit: u32,
}

impl Tariffs {
    /// Reads tariffs from TOML text.
    ///
    /// # Errors
    ///
    /// Returns [`TariffError`] when the text is malformed, a ride takes no time or a price of the
    /// shop is negative.
    pub fn from_toml(text: &str) -> Result<Self, TariffError> {
        let tariffs: Self = toml::from_str(text)?;
        if tariffs.time.ride == 0 {
            return Err(TariffError::ZeroRide);
        }
        if tariffs.time.saved_by_rain >= tariffs.time.ride {
            return Err(TariffError::NoRideInTheRain);
        }
        let ShopTariffs { umbrella, padlock, finish } = tariffs.shop;
        if [umbrella, padlock, finish].iter().any(|price| price.is_negative()) {
            return Err(TariffError::NegativePrice);
        }
        Ok(tariffs)
    }

    /// Tariffs shipped with the game.
    ///
    /// # Errors
    ///
    /// Returns [`TariffError`] when `data/tariffs.toml` is invalid.
    pub fn shipped() -> Result<Self, TariffError> {
        Self::from_toml(include_str!("../../../data/tariffs.toml"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_file_is_valid() {
        assert!(Tariffs::shipped().is_ok());
    }

    #[test]
    fn refuses_a_ride_that_takes_no_time() {
        let text = include_str!("../../../data/tariffs.toml").replace("ride = 80", "ride = 0");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::ZeroRide)));
    }

    #[test]
    fn refuses_rain_that_saves_the_whole_ride() {
        let text = include_str!("../../../data/tariffs.toml")
            .replace("saved_by_rain = 10", "saved_by_rain = 80");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::NoRideInTheRain)));
    }

    #[test]
    fn refuses_an_object_that_gives_money() {
        for price in ["umbrella = ", "padlock = ", "finish = "] {
            let text =
                include_str!("../../../data/tariffs.toml").replace(price, &format!("{price}-"));
            assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::NegativePrice)));
        }
    }
}
