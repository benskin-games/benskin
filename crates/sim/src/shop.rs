//! What the driver buys for the bike, at the counter of the repair shop.

use crate::{
    Outcome,
    bike_kind::BikeKind,
    tariffs::{ShopTariffs, Tariffs},
    wallet::{Pays, Wallet},
    weather::Weather,
};

/// Share of its grip that is left to a bike under an open umbrella: the wind pulls on it.
const GRIP_IN_THE_WIND: f32 = 0.65;

/// An object sold at the counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// An umbrella that shelters the driver and the client.
    Umbrella,
    /// A padlock for the parked bike.
    Padlock,
    /// A luxurious finish.
    Finish,
    /// Another bike, for the bad roads. The driver swaps his bikes at the counter.
    TrailBike,
    /// Another bike, light and quick in a town.
    Scooter,
    /// Another bike, long enough for six clients.
    Giant,
    /// A tricycle with a roof and a bench for three clients.
    Keke,
    /// A tricycle with a steel box for heavy loads.
    Cargo,
}

impl Item {
    /// Every object sold at the counter.
    pub const ALL: [Self; 8] = [
        Self::Umbrella,
        Self::Padlock,
        Self::Finish,
        Self::TrailBike,
        Self::Scooter,
        Self::Giant,
        Self::Keke,
        Self::Cargo,
    ];

    /// Price of the object, in FCFA.
    #[must_use]
    pub fn price(self, tariffs: &ShopTariffs) -> i64 {
        match self {
            Self::Umbrella => tariffs.umbrella,
            Self::Padlock => tariffs.padlock,
            Self::Finish => tariffs.finish,
            Self::TrailBike => tariffs.trail_bike,
            Self::Scooter => tariffs.scooter,
            Self::Giant => tariffs.giant,
            Self::Keke => tariffs.keke,
            Self::Cargo => tariffs.cargo,
        }
    }

    /// The bike that this object is, or `None` for something that goes on a bike.
    #[must_use]
    pub fn bike(self) -> Option<BikeKind> {
        match self {
            Self::Umbrella | Self::Padlock | Self::Finish => None,
            Self::TrailBike => Some(BikeKind::Trail),
            Self::Scooter => Some(BikeKind::Scooter),
            Self::Giant => Some(BikeKind::Giant),
            Self::Keke => Some(BikeKind::Keke),
            Self::Cargo => Some(BikeKind::Cargo),
        }
    }
}

/// What is fitted to the bike, and which bike that is. Each object is bought once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Kit {
    umbrella: bool,
    padlock: bool,
    finish: bool,
    trail_bike: bool,
    scooter: bool,
    giant: bool,
    keke: bool,
    cargo: bool,
    rides: BikeKind,
}

impl Kit {
    /// Whether the object is fitted to the bike.
    #[must_use]
    pub fn has(self, item: Item) -> bool {
        match item {
            Item::Umbrella => self.umbrella,
            Item::Padlock => self.padlock,
            Item::Finish => self.finish,
            Item::TrailBike => self.trail_bike,
            Item::Scooter => self.scooter,
            Item::Giant => self.giant,
            Item::Keke => self.keke,
            Item::Cargo => self.cargo,
        }
    }

    /// The kit with the object added. The driver leaves the shop on a new bike.
    #[must_use]
    pub fn with(mut self, item: Item) -> Self {
        match item {
            Item::Umbrella => self.umbrella = true,
            Item::Padlock => self.padlock = true,
            Item::Finish => self.finish = true,
            Item::TrailBike => self.trail_bike = true,
            Item::Scooter => self.scooter = true,
            Item::Giant => self.giant = true,
            Item::Keke => self.keke = true,
            Item::Cargo => self.cargo = true,
        }
        self.on(item.bike().unwrap_or(self.rides))
    }

    /// The bike that the driver rides with this kit.
    #[must_use]
    pub fn rides(self) -> BikeKind {
        self.rides
    }

    /// The same things on a bike of this kind.
    #[must_use]
    pub fn on(self, rides: BikeKind) -> Self {
        Self { rides, ..self }
    }

    /// The same things on this bike of the driver, or on his taxi when he already rides this one. `None`
    /// when he has no such bike.
    #[must_use]
    pub fn swapped(self, item: Item) -> Option<Self> {
        let bike = item.bike().filter(|_| self.has(item))?;
        Some(self.on(if self.rides == bike { BikeKind::Taxi } else { bike }))
    }

    /// Whether an umbrella is open over the driver and the client. It opens by itself in the rain,
    /// and closes after it. Nobody opens one under a roof.
    #[must_use]
    pub fn opens_the_umbrella(self, weather: Weather) -> bool {
        self.umbrella && !self.rides.has_a_roof() && weather == Weather::Rain
    }

    /// Whether this weather reaches neither the driver nor the client: an umbrella or a roof is over them.
    #[must_use]
    pub fn shelters_from(self, weather: Weather) -> bool {
        self.opens_the_umbrella(weather) || (self.rides.has_a_roof() && weather == Weather::Rain)
    }

    /// Share of the grip that is left to the bike in this weather. A fast bike turns wider under an
    /// open umbrella, and a slow one feels nothing.
    #[must_use]
    pub fn grip(self, weather: Weather) -> f32 {
        if self.opens_the_umbrella(weather) { GRIP_IN_THE_WIND } else { 1.0 }
    }
}

/// Why the counter refused a purchase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// The object is already fitted to the bike.
    #[error("already fitted")]
    AlreadyFitted,
    /// The driver has less than the price in what he pays with.
    #[error("not enough money")]
    NotEnoughMoney,
}

/// Buys an object, takes its price from the wallet and fits it to the bike.
///
/// The outcome reports what was paid. The caller must not take it from the wallet again.
///
/// An object is bought once, so [`Refusal::AlreadyFitted`] wins over
/// [`Refusal::NotEnoughMoney`]. A refusal leaves the wallet and the kit unchanged.
///
/// # Errors
///
/// Returns [`Refusal::AlreadyFitted`] when the object is fitted, and
/// [`Refusal::NotEnoughMoney`] when the driver has less than the price in what he pays with.
pub fn buy(
    item: Item,
    pays: Pays,
    kit: &mut Kit,
    wallet: &mut Wallet,
    tariffs: &Tariffs,
) -> Result<Outcome, Refusal> {
    if kit.has(item) {
        return Err(Refusal::AlreadyFitted);
    }
    let price = item.price(&tariffs.shop);
    if !wallet.spend(price, pays) {
        return Err(Refusal::NotEnoughMoney);
    }
    *kit = kit.with(item);
    Ok(Outcome { paid: price, delay: tariffs.time.shop_visit, ..Outcome::default() })
}

#[cfg(test)]
mod tests;
