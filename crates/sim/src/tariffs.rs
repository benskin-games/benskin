//! Prices and durations, read from `data/tariffs.toml`.

use serde::Deserialize;

use crate::parts::Part;

mod bar;
mod damage;
mod fish;
mod income;
mod moving;
mod time;
mod wash;

pub use bar::BarTariffs;
pub use damage::{HitTariffs, PoleTariffs, YardTariffs};
pub use fish::FishTariffs;
pub use income::{Income, Standards, Variation};
pub use moving::MovingTariffs;
pub use time::Durations;
pub use wash::WashTariffs;

/// Why a tariff file was refused.
#[derive(Debug, thiserror::Error)]
pub enum TariffError {
    /// The file is not valid TOML or misses a field.
    #[error("invalid tariff file: {0}")]
    Parse(#[from] toml::de::Error),
    /// A ride must take time, or a day would never end.
    #[error("time.ride must be greater than zero")]
    ZeroRide,
    /// A longer or riskier way never costs less, and a price needs a coin.
    #[error("no price in income may be negative, and its coin must be greater than zero")]
    WrongFare,
    /// The moment never makes a ride free.
    #[error(
        "the shares in income.variation.most and income.standards must be at least 0 and less than 1"
    )]
    WrongVariation,
    /// Rain shortens a ride, but the ride must still take time.
    #[error("time.saved_by_rain must be less than time.ride")]
    NoRideInTheRain,
    /// A purchase must never give money.
    #[error("no price in shop may be negative")]
    NegativePrice,
    /// Nobody guards a bike for free, and a stolen one always costs something.
    #[error("each price in theft must be greater than zero")]
    FreeTheft,
    /// A repair must cost something, or the driver would never see that it happened.
    #[error("each price in repairs must be greater than zero")]
    FreeRepair,
    /// Alcohol always costs something: money, and more than the usual fine at a check.
    #[error("each price in bar must be greater than zero, and drunk_fine greater than fine")]
    FreeDrink,
    /// What a driver knocks over must be paid for.
    #[error("each price in yards must be greater than zero")]
    FreeBelonging,
    /// Nobody moves things for free, and a lost one always costs something.
    #[error("each price in moving must be greater than zero")]
    FreeMove,
    /// Nobody puts up a pole for nothing.
    #[error("the price in poles must be greater than zero")]
    FreePole,
    /// Whoever falls gets something, and a flight never pays off.
    #[error("hits.crowd must be greater than zero, and hits.fled greater than hits.crowd")]
    FreeHit,
    /// A crew that needs no time would divide by zero, and a closed street always costs time.
    #[error("time.raise_pole and time.around_pole must be greater than zero")]
    PoleInNoTime,
    /// Only a river washes a bike for nothing.
    #[error("the price in wash and time.wash must be greater than zero")]
    FreeWash,
    /// A fish that takes nothing is no crook, and one that takes more than there is would make a debt.
    #[error("fish.least must be greater than zero, and at most fish.most, which is at most 1")]
    WrongFish,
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
    /// Price of the repair of each broken part.
    pub repairs: RepairTariffs,
    /// Prices at the counter of the repair shop.
    pub shop: ShopTariffs,
    /// Money around a stolen bike.
    pub theft: TheftTariffs,
    /// What a driver pays for the things that he knocks over in a yard.
    pub yards: YardTariffs,
    /// Prices of a bar.
    pub bar: BarTariffs,
    /// Money around someone who moves house.
    pub moving: MovingTariffs,
    /// What a driver pays for a pole that he knocked over.
    pub poles: PoleTariffs,
    /// What a driver pays for someone whom he knocked over.
    pub hits: HitTariffs,
    /// What a driver pays beside the road for a clean bike.
    pub wash: WashTariffs,
    /// What the fish that speaks takes.
    pub fish: FishTariffs,
    /// Durations in seconds.
    pub time: Durations,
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
    /// Fine for riding in the rain without a light.
    pub light_fine: i64,
    /// Fine for two clients on one bike.
    pub crowd_fine: i64,
    /// Fine for riding after drinking alcohol.
    pub drunk_fine: i64,
    /// Bribe after bargaining.
    pub gombo: i64,
}

/// Price of the repair of each broken part.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepairTariffs {
    /// A broken headlamp.
    pub headlamp: i64,
    /// A bent wheel.
    pub wheel: i64,
    /// A bent mudguard.
    pub mudguard: i64,
    /// A torn seat.
    pub seat: i64,
    /// A missing mirror.
    pub mirror: i64,
    /// A tired engine.
    pub engine: i64,
    /// A worn chain.
    pub chain: i64,
    /// Brakes that hold badly.
    pub brakes: i64,
    /// Dead springs.
    pub shocks: i64,
    /// A broken tail lamp.
    pub tail_lamp: i64,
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
    /// Another bike, for the bad roads. To swap bikes costs nothing.
    pub trail_bike: i64,
    /// Another bike, light and quick in a town.
    pub scooter: i64,
    /// Another bike, long enough for six clients.
    pub giant: i64,
    /// A tricycle with a roof and a bench for three clients.
    pub keke: i64,
    /// The tricycle with a steel box for heavy loads.
    pub cargo: i64,
}

/// Money around a stolen bike.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TheftTariffs {
    /// For someone who looks after the parked bike for a while.
    pub guard: i64,
    /// For someone who looks after the bike for a whole night.
    pub night_guard: i64,
    /// For a room behind a gate, for the driver and his bike, for one night.
    pub night_room: i64,
    /// What the owner adds to the debt when he lends an old bike.
    pub lent_bike: i64,
    /// The driver's own bike, at the scrapyard.
    pub buy_back: i64,
}

impl Tariffs {
    /// Reads tariffs from TOML text.
    ///
    /// # Errors
    ///
    /// Returns [`TariffError`] when the text is malformed, a ride takes no time, a price of the
    /// shop is negative, or a repair or a theft is free.
    pub fn from_toml(text: &str) -> Result<Self, TariffError> {
        let tariffs: Self = toml::from_str(text)?;
        if tariffs.time.ride == 0 {
            return Err(TariffError::ZeroRide);
        }
        if tariffs.time.saved_by_rain >= tariffs.time.ride {
            return Err(TariffError::NoRideInTheRain);
        }
        let Income {
            start, per_km, accidents_per_km, thieves_per_km, per_check, coin, tip, ..
        } = tariffs.income;
        let amounts = [start, per_km, accidents_per_km, thieves_per_km, per_check, tip];
        if coin <= 0 || amounts.iter().any(|amount| amount.is_negative()) {
            return Err(TariffError::WrongFare);
        }
        if !(0.0..1.0).contains(&tariffs.income.variation.most) {
            return Err(TariffError::WrongVariation);
        }
        let Standards { offices, villas, banks } = tariffs.income.standards;
        if ![offices, villas, banks].iter().all(|share| (0.0..1.0).contains(share)) {
            return Err(TariffError::WrongVariation);
        }
        let ShopTariffs { umbrella, padlock, finish, trail_bike, scooter, giant, keke, cargo } =
            tariffs.shop;
        if [umbrella, padlock, finish, trail_bike, scooter, giant, keke, cargo]
            .iter()
            .any(|price| price.is_negative())
        {
            return Err(TariffError::NegativePrice);
        }
        if Part::ALL.iter().any(|part| part.price(&tariffs.repairs) <= 0) {
            return Err(TariffError::FreeRepair);
        }
        let TheftTariffs { guard, night_guard, night_room, lent_bike, buy_back } = tariffs.theft;
        if [guard, night_guard, night_room, lent_bike, buy_back].iter().any(|&price| price <= 0) {
            return Err(TariffError::FreeTheft);
        }
        if tariffs.yards.pot <= 0 || tariffs.yards.bench <= 0 {
            return Err(TariffError::FreeBelonging);
        }
        if !tariffs.bar.is_valid(&tariffs.checkpoint) {
            return Err(TariffError::FreeDrink);
        }
        if !tariffs.moving.is_valid() {
            return Err(TariffError::FreeMove);
        }
        if tariffs.poles.repair <= 0 {
            return Err(TariffError::FreePole);
        }
        if !tariffs.hits.is_valid() {
            return Err(TariffError::FreeHit);
        }
        if tariffs.time.raise_pole == 0 || tariffs.time.around_pole == 0 {
            return Err(TariffError::PoleInNoTime);
        }
        if tariffs.wash.bike <= 0 || tariffs.time.wash == 0 {
            return Err(TariffError::FreeWash);
        }
        tariffs.fish.check()?;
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
        let text = include_str!("../../../data/tariffs.toml").replace("\nride = 60", "\nride = 0");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::ZeroRide)));
    }

    #[test]
    fn refuses_rain_that_saves_the_whole_ride() {
        let text = include_str!("../../../data/tariffs.toml")
            .replace("saved_by_rain = 10", "saved_by_rain = 60");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::NoRideInTheRain)));
    }

    #[test]
    fn refuses_a_fare_that_falls_with_the_length_or_has_no_coin() {
        for (price, wrong) in [("per_km = ", "per_km = -"), ("coin = 25", "coin = 0")] {
            let text = include_str!("../../../data/tariffs.toml").replace(price, wrong);
            assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::WrongFare)), "{wrong}");
        }
    }

    #[test]
    fn refuses_a_moment_that_makes_a_ride_free() {
        let shipped = include_str!("../../../data/tariffs.toml");
        for (share, wrong) in [("most = 0.2", "most = 1.0"), ("villas = 0.4", "villas = -0.1")] {
            let tariffs = Tariffs::from_toml(&shipped.replace(share, wrong));
            assert!(matches!(tariffs, Err(TariffError::WrongVariation)), "{wrong}");
        }
    }

    #[test]
    fn refuses_a_free_repair() {
        let text = include_str!("../../../data/tariffs.toml").replace("mirror = 150", "mirror = 0");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::FreeRepair)));
    }

    #[test]
    fn refuses_a_theft_that_costs_nothing() {
        for price in ["\nguard = ", "\nnight_room = ", "\nlent_bike = ", "\nbuy_back = "] {
            let text =
                include_str!("../../../data/tariffs.toml").replace(price, &format!("{price}-"));
            assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::FreeTheft)));
        }
    }

    #[test]
    fn refuses_a_move_that_costs_nothing() {
        let text = include_str!("../../../data/tariffs.toml").replace("\npiece = ", "\npiece = -");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::FreeMove)));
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
