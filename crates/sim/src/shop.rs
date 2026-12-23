//! What the driver buys for the bike, at the counter of the repair shop.

use crate::{
    Outcome,
    tariffs::{ShopTariffs, Tariffs},
    wallet::Wallet,
};

/// An object sold at the counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// An umbrella that shelters the driver and the client.
    Umbrella,
    /// A padlock for the parked bike.
    Padlock,
    /// A luxurious finish.
    Finish,
}

impl Item {
    /// Every object sold at the counter.
    pub const ALL: [Self; 3] = [Self::Umbrella, Self::Padlock, Self::Finish];

    /// Price of the object, in FCFA.
    #[must_use]
    pub fn price(self, tariffs: &ShopTariffs) -> i64 {
        match self {
            Self::Umbrella => tariffs.umbrella,
            Self::Padlock => tariffs.padlock,
            Self::Finish => tariffs.finish,
        }
    }
}

/// What is fitted to the bike. Each object is bought once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Kit {
    umbrella: bool,
    padlock: bool,
    finish: bool,
}

impl Kit {
    /// Whether the object is fitted to the bike.
    #[must_use]
    pub fn has(self, item: Item) -> bool {
        match item {
            Item::Umbrella => self.umbrella,
            Item::Padlock => self.padlock,
            Item::Finish => self.finish,
        }
    }

    /// The kit with the object added.
    #[must_use]
    pub fn with(mut self, item: Item) -> Self {
        match item {
            Item::Umbrella => self.umbrella = true,
            Item::Padlock => self.padlock = true,
            Item::Finish => self.finish = true,
        }
        self
    }
}

/// Why the counter refused a purchase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// The object is already fitted to the bike.
    #[error("already fitted")]
    AlreadyFitted,
    /// The wallet holds less than the price.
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
/// [`Refusal::NotEnoughMoney`] when the wallet holds less than the price.
pub fn buy(
    item: Item,
    kit: &mut Kit,
    wallet: &mut Wallet,
    tariffs: &Tariffs,
) -> Result<Outcome, Refusal> {
    if kit.has(item) {
        return Err(Refusal::AlreadyFitted);
    }
    let price = item.price(&tariffs.shop);
    if wallet.total() < price {
        return Err(Refusal::NotEnoughMoney);
    }
    wallet.pay(price);
    *kit = kit.with(item);
    Ok(Outcome { paid: price, delay: tariffs.time.shop_visit, ..Outcome::default() })
}

#[cfg(test)]
mod tests {
    use super::*;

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
            buy(Item::Umbrella, &mut kit, &mut wallet, &tariffs),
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
            buy(Item::Umbrella, &mut kit, &mut wallet, &tariffs),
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
        assert!(buy(Item::Umbrella, &mut kit, &mut refused_wallet, &tariffs).is_err());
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
            assert!(buy(item, &mut kit, &mut wallet, &tariffs).is_ok());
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
        assert!(buy(Item::Umbrella, &mut kit, &mut wallet, &tariffs).is_ok());
        assert_eq!(
            buy(Item::Umbrella, &mut kit, &mut wallet, &tariffs),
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
            buy(Item::Padlock, &mut kit, &mut wallet, &tariffs),
            Err(Refusal::AlreadyFitted)
        );
    }

    #[test]
    fn mobile_money_alone_can_pay() {
        let tariffs = tariffs();
        let price = Item::Finish.price(&tariffs.shop);
        let mut wallet = Wallet { cash: 0, mobile: price };
        let mut kit = Kit::default();
        assert!(buy(Item::Finish, &mut kit, &mut wallet, &tariffs).is_ok());
        assert_eq!(wallet, Wallet { cash: 0, mobile: 0 });
    }

    #[test]
    fn cash_and_mobile_money_together_can_pay() {
        let tariffs = tariffs();
        let price = Item::Padlock.price(&tariffs.shop);
        let mut wallet = Wallet { cash: price / 2, mobile: price - price / 2 };
        let mut kit = Kit::default();
        assert!(buy(Item::Padlock, &mut kit, &mut wallet, &tariffs).is_ok());
        assert_eq!(wallet, Wallet { cash: 0, mobile: 0 });
    }

    #[test]
    fn every_item_has_its_tariff_price() {
        let tariffs = tariffs();
        assert_eq!(Item::Umbrella.price(&tariffs.shop), tariffs.shop.umbrella);
        assert_eq!(Item::Padlock.price(&tariffs.shop), tariffs.shop.padlock);
        assert_eq!(Item::Finish.price(&tariffs.shop), tariffs.shop.finish);
    }
}
