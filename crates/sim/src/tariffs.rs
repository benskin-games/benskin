//! Prices and durations, read from `data/tariffs.toml`.

use serde::Deserialize;

use crate::parts::Part;

mod moving;

pub use moving::MovingTariffs;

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
    #[error("income.variation.most must be at least 0 and less than 1")]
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
    /// What a driver knocks over must be paid for.
    #[error("each price in yards must be greater than zero")]
    FreeBelonging,
    /// Nobody moves things for free, and a lost one always costs something.
    #[error("each price in moving must be greater than zero")]
    FreeMove,
    /// Nobody puts up a pole for nothing.
    #[error("the price in poles must be greater than zero")]
    FreePole,
    /// A crew that needs no time would divide by zero, and a closed street always costs time.
    #[error("time.raise_pole and time.around_pole must be greater than zero")]
    PoleInNoTime,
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
    /// Money around someone who moves house.
    pub moving: MovingTariffs,
    /// What a driver pays for a pole that he knocked over.
    pub poles: PoleTariffs,
    /// Durations in seconds.
    pub time: Durations,
}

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
}

/// Money around a stolen bike.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TheftTariffs {
    /// For someone who looks after the parked bike for a while.
    pub guard: i64,
    /// For someone who looks after the bike for a whole night.
    pub night_guard: i64,
    /// What the owner adds to the debt when he lends an old bike.
    pub lent_bike: i64,
    /// The driver's own bike, at the scrapyard.
    pub buy_back: i64,
}

/// What a driver pays for the things that he knocks over in a yard.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YardTariffs {
    /// A pot, with what was in it.
    pub pot: i64,
    /// A wooden bench.
    pub bench: i64,
}

/// What a driver pays for a pole that he knocked over.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoleTariffs {
    /// The crew of the power company puts it up at once.
    pub repair: i64,
}

/// Durations in seconds.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Durations {
    /// Length of a working day.
    pub day: u32,
    /// To find the next client and let them on and off. The way comes on top.
    pub ride: u32,
    /// How much sooner the next client comes in the rain.
    pub saved_by_rain: u32,
    /// Lost each time a client refuses the bike.
    pub refusal: u32,
    /// The driver ties the things of someone who moves on the rack.
    pub load: u32,
    /// He stops on the way to tie loose ropes again.
    pub tie: u32,
    /// He goes back for a thing that fell.
    pub fetch: u32,
    /// How long the client on board waits while a second one gets on.
    pub board: u32,
    /// One purchase at the counter.
    pub shop_visit: u32,
    /// The longest chase after a client who fled.
    pub chase: u32,
    /// The detour to a mobile money kiosk, and the wait there.
    pub deposit: u32,
    /// One visit to the repair shop, however many parts are broken.
    pub repair: u32,
    /// How long the driver counts the money at a counter.
    pub pay: u32,
    /// How long the driver mends one small part himself.
    pub mend: u32,
    /// The way around a police check, over a bad road.
    pub detour: u32,
    /// Looking for colleagues to park beside, and the walk from there.
    pub park: u32,
    /// The wait for the old bike of the owner, after a theft.
    pub new_bike: u32,
    /// The way home in the evening.
    pub way_home: u32,
    /// How much sooner a client comes where other riders look for one too.
    pub saved_by_a_crowd: u32,
    /// The wait for another client, after another rider took the first one.
    pub next_client: u32,
    /// How long the driver helps a rider who has broken down.
    pub help: u32,
    /// Looking for another client, after the driver refused a stranger.
    pub search: u32,
    /// The detour to a lit crossroads that is near.
    pub lights_near: u32,
    /// The same for one that is far.
    pub lights_far: u32,
    /// Lost when a bandit takes the cash.
    pub robbery: u32,
    /// What a shortcut through a yard saves.
    pub shortcut: u32,
    /// Lost when a shortcut is closed, and the driver has to turn back.
    pub turn_back: u32,
    /// How long the crew needs to put up a pole.
    pub raise_pole: u32,
    /// The way around a street that a pole closes.
    pub around_pole: u32,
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
        let ShopTariffs { umbrella, padlock, finish } = tariffs.shop;
        if [umbrella, padlock, finish].iter().any(|price| price.is_negative()) {
            return Err(TariffError::NegativePrice);
        }
        if Part::ALL.iter().any(|part| part.price(&tariffs.repairs) <= 0) {
            return Err(TariffError::FreeRepair);
        }
        let TheftTariffs { guard, night_guard, lent_bike, buy_back } = tariffs.theft;
        if [guard, night_guard, lent_bike, buy_back].iter().any(|&price| price <= 0) {
            return Err(TariffError::FreeTheft);
        }
        if tariffs.yards.pot <= 0 || tariffs.yards.bench <= 0 {
            return Err(TariffError::FreeBelonging);
        }
        if !tariffs.moving.is_valid() {
            return Err(TariffError::FreeMove);
        }
        if tariffs.poles.repair <= 0 {
            return Err(TariffError::FreePole);
        }
        if tariffs.time.raise_pole == 0 || tariffs.time.around_pole == 0 {
            return Err(TariffError::PoleInNoTime);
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
        let text = include_str!("../../../data/tariffs.toml").replace("most = 0.2", "most = 1.0");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::WrongVariation)));
    }

    #[test]
    fn refuses_a_free_repair() {
        let text = include_str!("../../../data/tariffs.toml").replace("mirror = 150", "mirror = 0");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::FreeRepair)));
    }

    #[test]
    fn refuses_a_theft_that_costs_nothing() {
        for price in ["\nguard = ", "\nlent_bike = ", "\nbuy_back = "] {
            let text =
                include_str!("../../../data/tariffs.toml").replace(price, &format!("{price}-"));
            assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::FreeTheft)));
        }
    }

    #[test]
    fn refuses_a_pot_that_costs_nothing() {
        let text = include_str!("../../../data/tariffs.toml").replace("pot = 150", "pot = 0");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::FreeBelonging)));
    }

    #[test]
    fn refuses_a_move_that_costs_nothing() {
        let text = include_str!("../../../data/tariffs.toml").replace("\npiece = ", "\npiece = -");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::FreeMove)));
    }

    #[test]
    fn refuses_a_pole_that_costs_nothing() {
        let text = include_str!("../../../data/tariffs.toml").replace("repair = 700", "repair = 0");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::FreePole)));
    }

    #[test]
    fn refuses_a_pole_that_takes_no_time() {
        let shipped = include_str!("../../../data/tariffs.toml");
        for (time, none) in
            [("raise_pole = 12", "raise_pole = 0"), ("around_pole = 30", "around_pole = 0")]
        {
            let tariffs = Tariffs::from_toml(&shipped.replace(time, none));
            assert!(matches!(tariffs, Err(TariffError::PoleInNoTime)), "{none}");
        }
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
