//! Where the bike sleeps, and whether it is still there in the morning.
//!
//! The driver may end the day anywhere. Home is safe but far, a guard is safe but wants money, and
//! the street is free but risky. There is one chance for the whole night. The game shows the
//! [`Risk`] before the driver decides.

use crate::{
    shop::{Item, Kit},
    tariffs::Tariffs,
    theft::{Company, Spot},
    wallet::{Pays, Wallet},
};

/// Share of the thieves who still take a bike with a padlock: they have the whole night.
const PADLOCK: f32 = 0.25;

/// Where the bike sleeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bed {
    /// Behind the gate of the driver's yard.
    Home,
    /// Where someone looks after it all night, for money.
    Guarded,
    /// At any other place of the town.
    Street(Spot),
}

/// What the driver is told before he leaves the bike for the night.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risk {
    /// The bike will be there.
    None,
    /// It would be bad luck.
    Small,
    /// It happens.
    Real,
    /// Many bikes disappear here.
    High,
}

impl Bed {
    /// How likely the bike is gone in the morning, from 0 to 1.
    #[must_use]
    pub fn chance(self, kit: Kit) -> f32 {
        let Self::Street(Spot { lit, company }) = self else { return 0.0 };
        let alone = match (company, lit) {
            // Some of them sleep on their bikes.
            (Company::Colleagues, _) => 0.01,
            (Company::Trader, true) => 0.03,
            (Company::Trader, false) | (Company::Nobody, true) => 0.06,
            (Company::Nobody, false) => 0.12,
        };
        if kit.has(Item::Padlock) { alone * PADLOCK } else { alone }
    }

    /// The same in one word.
    #[must_use]
    pub fn risk(self, kit: Kit) -> Risk {
        match self.chance(kit) {
            0.0 => Risk::None,
            ..0.02 => Risk::Small,
            ..0.05 => Risk::Real,
            _ => Risk::High,
        }
    }

    /// Whether the bike is gone in the morning. `chance`, from 0 to 1, decides: a low one is bad
    /// luck.
    #[must_use]
    pub fn is_robbed(self, kit: Kit, chance: f32) -> bool {
        chance < self.chance(kit)
    }

    /// What this night costs, in FCFA.
    #[must_use]
    pub fn price(self, tariffs: &Tariffs) -> i64 {
        if self == Self::Guarded { tariffs.theft.night_guard } else { 0 }
    }

    /// Pays for the night. Returns `false`, and takes nothing, when the driver has less than the
    /// price: no guard waits for his money until the morning.
    pub fn pay(self, wallet: &mut Wallet, tariffs: &Tariffs) -> bool {
        let price = self.price(tariffs);
        price == 0 || wallet.spend(price, Pays::Both)
    }
}

/// What the evening and the night cost, in FCFA. The driver reads it in the morning.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Bill {
    /// The share of the owner of the bike.
    pub owner: i64,
    /// The guard.
    pub guard: i64,
    /// The repairs that the driver chose.
    pub repairs: i64,
    /// The old bike that the owner lends after a theft.
    pub lent_bike: i64,
}

impl Bill {
    /// Everything together.
    #[must_use]
    pub fn total(self) -> i64 {
        self.owner + self.guard + self.repairs + self.lent_bike
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn street(lit: bool, company: Company) -> Bed {
        Bed::Street(Spot { lit, company })
    }

    #[test]
    fn nobody_steals_a_bike_at_home_or_under_the_eyes_of_a_guard() {
        for bed in [Bed::Home, Bed::Guarded] {
            assert_eq!(bed.risk(Kit::default()), Risk::None);
            assert!(!bed.is_robbed(Kit::default(), 0.0));
        }
    }

    #[test]
    fn a_dark_and_empty_street_is_the_worst_place() {
        let kit = Kit::default();
        let risk = |lit, company| street(lit, company).risk(kit);
        assert_eq!(risk(false, Company::Nobody), Risk::High);
        assert_eq!(risk(true, Company::Trader), Risk::Real);
        assert_eq!(risk(true, Company::Colleagues), Risk::Small);
        let dark = street(false, Company::Nobody);
        assert!(dark.chance(kit) > street(true, Company::Nobody).chance(kit));
    }

    #[test]
    fn a_padlock_lowers_the_risk_and_never_removes_it() {
        let (bare, locked) = (Kit::default(), Kit::default().with(Item::Padlock));
        for lit in [true, false] {
            for company in [Company::Nobody, Company::Trader, Company::Colleagues] {
                let bed = street(lit, company);
                assert!(bed.chance(locked) < bed.chance(bare));
                assert!(bed.risk(locked) > Risk::None);
            }
        }
    }

    #[test]
    fn a_guard_wants_his_money_before_the_night() {
        let tariffs = Tariffs::shipped().expect("shipped tariffs are valid");
        let price = tariffs.theft.night_guard;
        let mut wallet = Wallet { cash: price - 1, mobile: 0 };
        assert!(!Bed::Guarded.pay(&mut wallet, &tariffs));
        assert_eq!(wallet.total(), price - 1);
        assert!(Bed::Home.pay(&mut wallet, &tariffs));
        wallet.cash = price;
        assert!(Bed::Guarded.pay(&mut wallet, &tariffs));
        assert_eq!(wallet.total(), 0);
    }
}
