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
    /// A second bike for the bad roads. The driver swaps it for the taxi at the counter.
    TrailBike,
}

impl Item {
    /// Every object sold at the counter.
    pub const ALL: [Self; 4] = [Self::Umbrella, Self::Padlock, Self::Finish, Self::TrailBike];

    /// Price of the object, in FCFA.
    #[must_use]
    pub fn price(self, tariffs: &ShopTariffs) -> i64 {
        match self {
            Self::Umbrella => tariffs.umbrella,
            Self::Padlock => tariffs.padlock,
            Self::Finish => tariffs.finish,
            Self::TrailBike => tariffs.trail_bike,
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
        }
    }

    /// The kit with the object added. The driver leaves the shop on a new bike.
    #[must_use]
    pub fn with(mut self, item: Item) -> Self {
        match item {
            Item::Umbrella => self.umbrella = true,
            Item::Padlock => self.padlock = true,
            Item::Finish => self.finish = true,
            Item::TrailBike => (self.trail_bike, self.rides) = (true, BikeKind::Trail),
        }
        self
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

    /// The same things on the other bike of the driver, or `None` when he has only one.
    #[must_use]
    pub fn swapped(self) -> Option<Self> {
        let other = match self.rides {
            BikeKind::Taxi => BikeKind::Trail,
            BikeKind::Trail => BikeKind::Taxi,
        };
        self.trail_bike.then(|| self.on(other))
    }

    /// Whether an umbrella is open over the driver and the client. It opens by itself in the rain,
    /// and closes after it.
    #[must_use]
    pub fn shelters_from(self, weather: Weather) -> bool {
        self.umbrella && weather == Weather::Rain
    }

    /// Share of the grip that is left to the bike in this weather. A fast bike turns wider under an
    /// open umbrella, and a slow one feels nothing.
    #[must_use]
    pub fn grip(self, weather: Weather) -> f32 {
        if self.shelters_from(weather) { GRIP_IN_THE_WIND } else { 1.0 }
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
mod tests {
    use super::*;
    use crate::riding::{Handling, TOP_SPEED};

    fn tariffs() -> Tariffs {
        Tariffs::shipped().expect("shipped tariffs are valid")
    }

    #[test]
    fn the_exact_price_is_enough() {
        let tariffs = tariffs();
        let price = Item::Umbrella.price(&tariffs.shop);
        let mut wallet = Wallet { cash: price, mobile: 0 };
        let mut kit = Kit::default();
        assert_eq!(
            buy(Item::Umbrella, Pays::Both, &mut kit, &mut wallet, &tariffs),
            Ok(Outcome { paid: price, delay: tariffs.time.shop_visit, ..Outcome::default() })
        );
        assert_eq!(wallet, Wallet { cash: 0, mobile: 0 });
        assert!(kit.has(Item::Umbrella));
    }

    #[test]
    fn one_fcfa_less_is_refused() {
        let tariffs = tariffs();
        let price = Item::Umbrella.price(&tariffs.shop);
        let mut wallet = Wallet { cash: price - 1, mobile: 0 };
        let mut kit = Kit::default();
        assert_eq!(
            buy(Item::Umbrella, Pays::Both, &mut kit, &mut wallet, &tariffs),
            Err(Refusal::NotEnoughMoney)
        );
    }

    #[test]
    fn a_refusal_changes_nothing() {
        let tariffs = tariffs();
        let price = Item::Umbrella.price(&tariffs.shop);
        let wallet = Wallet { cash: price - 1, mobile: 0 };
        let mut refused_wallet = wallet;
        let mut kit = Kit::default();
        assert!(buy(Item::Umbrella, Pays::Both, &mut kit, &mut refused_wallet, &tariffs).is_err());
        assert_eq!(refused_wallet, wallet);
        assert_eq!(kit, Kit::default());
    }

    #[test]
    fn buying_one_object_does_not_fit_the_others() {
        let tariffs = tariffs();
        for item in Item::ALL {
            let mut kit = Kit::default();
            let price = item.price(&tariffs.shop);
            let mut wallet = Wallet { cash: price, mobile: 0 };
            assert!(buy(item, Pays::Both, &mut kit, &mut wallet, &tariffs).is_ok());
            for other in Item::ALL {
                assert_eq!(kit.has(other), other == item);
            }
        }
    }

    #[test]
    fn a_second_umbrella_is_refused_and_costs_nothing() {
        let tariffs = tariffs();
        let price = Item::Umbrella.price(&tariffs.shop);
        let mut wallet = Wallet { cash: price, mobile: 0 };
        let mut kit = Kit::default();
        assert!(buy(Item::Umbrella, Pays::Both, &mut kit, &mut wallet, &tariffs).is_ok());
        assert_eq!(
            buy(Item::Umbrella, Pays::Both, &mut kit, &mut wallet, &tariffs),
            Err(Refusal::AlreadyFitted)
        );
        assert_eq!(wallet, Wallet { cash: 0, mobile: 0 });
        assert!(kit.has(Item::Umbrella));
    }

    #[test]
    fn already_fitted_wins_over_not_enough_money() {
        let tariffs = tariffs();
        let mut kit = Kit::default().with(Item::Padlock);
        let mut wallet = Wallet::default();
        assert_eq!(
            buy(Item::Padlock, Pays::Both, &mut kit, &mut wallet, &tariffs),
            Err(Refusal::AlreadyFitted)
        );
    }

    #[test]
    fn mobile_money_alone_can_pay() {
        let tariffs = tariffs();
        let price = Item::Finish.price(&tariffs.shop);
        let mut wallet = Wallet { cash: 0, mobile: price };
        let mut kit = Kit::default();
        assert!(buy(Item::Finish, Pays::Both, &mut kit, &mut wallet, &tariffs).is_ok());
        assert_eq!(wallet, Wallet { cash: 0, mobile: 0 });
    }

    #[test]
    fn cash_and_mobile_money_together_can_pay() {
        let tariffs = tariffs();
        let price = Item::Padlock.price(&tariffs.shop);
        let mut wallet = Wallet { cash: price / 2, mobile: price - price / 2 };
        let mut kit = Kit::default();
        assert!(buy(Item::Padlock, Pays::Both, &mut kit, &mut wallet, &tariffs).is_ok());
        assert_eq!(wallet, Wallet { cash: 0, mobile: 0 });
    }

    #[test]
    fn only_an_umbrella_opens_and_only_in_the_rain() {
        let umbrella = Kit::default().with(Item::Umbrella);
        let others = Kit::default().with(Item::Padlock).with(Item::Finish);
        assert!(umbrella.shelters_from(Weather::Rain) && !others.shelters_from(Weather::Rain));
        assert_eq!(others.grip(Weather::Rain), 1.0);
        for weather in [Weather::Dry, Weather::StrongSun] {
            assert!(!umbrella.shelters_from(weather), "{weather:?}");
            assert_eq!(umbrella.grip(weather), 1.0, "{weather:?}");
        }
    }

    #[test]
    fn an_open_umbrella_widens_the_turns_of_a_fast_bike_only() {
        let bare = Handling::PLAYER;
        let open = bare.with_grip(Kit::default().with(Item::Umbrella).grip(Weather::Rain));
        assert!(open.turn_rate(TOP_SPEED, 1.0) < 0.8 * bare.turn_rate(TOP_SPEED, 1.0));
        assert_eq!(open.turn_rate(3.0, 1.0), bare.turn_rate(3.0, 1.0));
    }

    #[test]
    fn a_driver_who_pays_in_cash_keeps_his_mobile_money() {
        let tariffs = tariffs();
        let price = Item::Umbrella.price(&tariffs.shop);
        let mut kit = Kit::default();
        let mut wallet = Wallet { cash: price - 1, mobile: price };
        let refused = buy(Item::Umbrella, Pays::Cash, &mut kit, &mut wallet, &tariffs);
        assert_eq!(refused, Err(Refusal::NotEnoughMoney));
        assert!(buy(Item::Umbrella, Pays::Phone, &mut kit, &mut wallet, &tariffs).is_ok());
        assert_eq!(wallet, Wallet { cash: price - 1, mobile: 0 });
    }

    #[test]
    fn every_item_has_its_tariff_price() {
        let tariffs = tariffs();
        assert_eq!(Item::Umbrella.price(&tariffs.shop), tariffs.shop.umbrella);
        assert_eq!(Item::Padlock.price(&tariffs.shop), tariffs.shop.padlock);
        assert_eq!(Item::Finish.price(&tariffs.shop), tariffs.shop.finish);
    }

    #[test]
    fn the_trail_bike_has_its_tariff_price() {
        let tariffs = tariffs();
        assert_eq!(Item::TrailBike.price(&tariffs.shop), tariffs.shop.trail_bike);
    }

    #[test]
    fn the_driver_swaps_only_a_bike_that_he_bought() {
        assert_eq!(Kit::default().swapped(), None);
        let new = Kit::default().with(Item::Umbrella).with(Item::TrailBike);
        assert_eq!(new.rides(), BikeKind::Trail);
        let taxi = new.swapped().expect("he has two bikes");
        assert_eq!((taxi.rides(), taxi.has(Item::Umbrella)), (BikeKind::Taxi, true));
        assert_eq!(taxi.swapped(), Some(new));
    }
}
