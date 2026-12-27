//! What follows a stolen bike: the owner lends an old, slow one and adds a debt. The driver's own
//! bike waits at the scrapyard until he buys it back, with everything that was on it.

use crate::{
    Outcome,
    bike_kind::BikeKind,
    shop::{Item, Kit},
    tariffs::Tariffs,
    wallet::{Pays, Wallet},
};

/// Share of the top speed that the old bike still reaches.
const OLD: f32 = 0.8;
/// Share of the pull that its worn engine still has.
const WORN: f32 = 0.75;

/// Which bike the driver rides.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Loan {
    /// His usual one.
    #[default]
    None,
    /// The old bike that the owner lends. The usual one waits at the scrapyard.
    OldBike {
        /// What is on the bike that waits.
        waits: Kit,
    },
}

impl Loan {
    /// Whether the driver rides the old bike.
    #[must_use]
    pub fn is_old(self) -> bool {
        self != Self::None
    }

    /// Whether this thing waits at the scrapyard, on the driver's own bike or beside it.
    #[must_use]
    pub fn keeps(self, item: Item) -> bool {
        matches!(self, Self::OldBike { waits } if waits.has(item))
    }

    /// The same for a driver on this kind of bike: the owner lends an old taxi, never
    /// another bike.
    #[must_use]
    pub fn on(self, kind: BikeKind) -> Self {
        if kind == BikeKind::Taxi { self } else { Self::None }
    }

    /// Share of the top speed that the bike still reaches.
    #[must_use]
    pub fn top_speed(self) -> f32 {
        if self.is_old() { OLD } else { 1.0 }
    }

    /// Share of its usual pull with which the bike gains speed.
    #[must_use]
    pub fn pickup(self) -> f32 {
        if self.is_old() { WORN } else { 1.0 }
    }

    /// The bike is gone, with its kit. The owner lends the old one, even if it leaves a debt.
    ///
    /// An old bike can be stolen too. The driver's own bike then still waits.
    ///
    /// The outcome reports what was paid. The caller must not take it from the wallet again.
    pub fn lose_the_bike(
        &mut self,
        kit: &mut Kit,
        wallet: &mut Wallet,
        tariffs: &Tariffs,
    ) -> Outcome {
        match self {
            Self::None => *self = Self::OldBike { waits: *kit },
            // The bikes that he bought in the meantime wait beside his usual one.
            Self::OldBike { waits } => {
                let bikes = Item::ALL.into_iter().filter(|it| it.bike().is_some() && kit.has(*it));
                *waits = bikes.fold(*waits, Kit::with).on(waits.rides());
            }
        }
        *kit = Kit::default();
        let paid = tariffs.theft.lent_bike;
        wallet.pay(paid);
        Outcome { paid, delay: tariffs.time.new_bike, ..Outcome::default() }
    }

    /// Buys the driver's own bike back. Returns `None`, and changes nothing, when it is not at the
    /// scrapyard or when he has less than the price in what he pays with.
    ///
    /// He keeps what he bought for the old bike.
    ///
    /// The outcome reports what was paid. The caller must not take it from the wallet again.
    pub fn buy_back(
        &mut self,
        pays: Pays,
        kit: &mut Kit,
        wallet: &mut Wallet,
        tariffs: &Tariffs,
    ) -> Option<Outcome> {
        let Self::OldBike { waits } = *self else { return None };
        let paid = tariffs.theft.buy_back;
        if !wallet.spend(paid, pays) {
            return None;
        }
        *self = Self::None;
        let both = Item::ALL.into_iter().filter(|&item| waits.has(item)).fold(*kit, Kit::with);
        *kit = both.on(waits.rides());
        Some(Outcome { paid, delay: tariffs.time.shop_visit, ..Outcome::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tariffs() -> Tariffs {
        Tariffs::shipped().expect("shipped tariffs are valid")
    }

    #[test]
    fn a_stolen_bike_leaves_a_slow_one_and_a_debt() {
        let tariffs = tariffs();
        let mut kit = Kit::default().with(Item::Umbrella);
        let (mut loan, mut wallet) = (Loan::default(), Wallet { cash: 100, mobile: 0 });
        let outcome = loan.lose_the_bike(&mut kit, &mut wallet, &tariffs);
        assert_eq!(kit, Kit::default());
        assert_eq!(wallet.total(), 100 - tariffs.theft.lent_bike);
        assert_eq!(outcome.paid, tariffs.theft.lent_bike);
        assert!(loan.top_speed() < Loan::None.top_speed());
    }

    #[test]
    fn he_buys_his_own_bike_back_with_everything_on_it() {
        let tariffs = tariffs();
        let price = tariffs.theft.buy_back;
        let mut kit = Kit::default().with(Item::Umbrella);
        let (mut loan, mut wallet) = (Loan::default(), Wallet::default());
        loan.lose_the_bike(&mut kit, &mut wallet, &tariffs);
        kit = kit.with(Item::Padlock);
        wallet = Wallet { cash: price - 1, mobile: price };
        assert_eq!(loan.buy_back(Pays::Cash, &mut kit, &mut wallet, &tariffs), None);
        assert!(loan.is_old());
        let bought = loan.buy_back(Pays::Phone, &mut kit, &mut wallet, &tariffs);
        assert_eq!(bought.map(|outcome| outcome.paid), Some(price));
        assert_eq!(wallet, Wallet { cash: price - 1, mobile: 0 });
        assert_eq!(kit, Kit::default().with(Item::Umbrella).with(Item::Padlock));
        assert!(!loan.is_old());
        assert_eq!(loan.buy_back(Pays::Both, &mut kit, &mut wallet, &tariffs), None);
    }

    #[test]
    fn his_own_bike_still_waits_when_the_old_one_is_stolen_too() {
        let tariffs = tariffs();
        let own = Kit::default().with(Item::Finish);
        let (mut kit, mut loan, mut wallet) = (own, Loan::default(), Wallet::default());
        loan.lose_the_bike(&mut kit, &mut wallet, &tariffs);
        kit = kit.with(Item::Padlock);
        loan.lose_the_bike(&mut kit, &mut wallet, &tariffs);
        assert_eq!((loan, kit), (Loan::OldBike { waits: own }, Kit::default()));
    }

    #[test]
    fn a_stolen_trail_bike_always_comes_back_with_the_usual_one() {
        let tariffs = tariffs();
        let rich = Wallet { cash: 1_000_000, mobile: 0 };
        for before in [true, false] {
            let (mut kit, mut loan, mut wallet) = (Kit::default(), Loan::default(), rich);
            if before {
                kit = kit.with(Item::TrailBike);
            }
            loan.lose_the_bike(&mut kit, &mut wallet, &tariffs);
            assert_eq!(kit, Kit::default());
            if !before {
                kit = kit.with(Item::TrailBike);
                assert!(!loan.on(kit.rides()).is_old(), "his own new bike is not slow");
                loan.lose_the_bike(&mut kit, &mut wallet, &tariffs);
            }
            assert!(loan.buy_back(Pays::Cash, &mut kit, &mut wallet, &tariffs).is_some());
            assert!(kit.has(Item::TrailBike), "bought before the first theft: {before}");
            // He rides again what he rode when the first thief came.
            assert_eq!(kit.rides() == BikeKind::Trail, before);
        }
    }

    #[test]
    fn a_thief_never_makes_one_of_three_bikes_disappear() {
        let tariffs = tariffs();
        let mut wallet = Wallet { cash: 1_000_000, mobile: 0 };
        let (mut kit, mut loan) = (Kit::default().with(Item::TrailBike), Loan::default());
        loan.lose_the_bike(&mut kit, &mut wallet, &tariffs);
        kit = kit.with(Item::Scooter);
        loan.lose_the_bike(&mut kit, &mut wallet, &tariffs);
        assert!(loan.keeps(Item::TrailBike) && loan.keeps(Item::Scooter));
        assert!(loan.buy_back(Pays::Cash, &mut kit, &mut wallet, &tariffs).is_some());
        assert_eq!(kit, Kit::default().with(Item::Scooter).with(Item::TrailBike));
    }
}
