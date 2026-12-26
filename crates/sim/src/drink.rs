//! What the driver drinks at a bar, and what it does to him.
//!
//! Alcohol has no good side: he answers late, the police stop him more often and smell it, and he
//! gets away from them less. It goes away with time, or with a night of sleep.

mod glass;

pub use glass::{Glass, SIPS, Sip};

use crate::{
    reaction::Reaction,
    tariffs::BarTariffs,
    wallet::{Pays, Wallet},
};

/// How long the body needs for one beer, in seconds of the day: about an hour.
const ONE_BEER: f32 = 120.0;
/// Nobody serves a driver who has drunk this much, in beers.
pub const REFUSED_FROM: f32 = 5.0;
/// Nobody gets drunker, in beers.
const MOST: f32 = 6.5;
/// An officer smells it from here, in beers.
const SMELLS_FROM: f32 = 0.5;
/// How much later the bike answers for each beer, in seconds.
const LATER: f32 = 0.08;
/// The share of the speed of his hands that each beer takes.
const SLOWER: f32 = 0.1;
/// How much more often the police stop him for each beer, as a share: his bike does not go straight.
const SEEN: f32 = 0.4;
/// How much more often he crashes for each beer, as a share.
const CRASHES: f32 = 0.6;
/// Share of his chance to get away from an officer that each beer takes.
const CAUGHT: f32 = 0.15;

/// What a bar serves. The names on the bottles are invented: see the words of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drink {
    /// A large bottle of beer.
    Beer,
    /// A small glass of strong alcohol.
    Spirit,
    /// Ginger juice, without alcohol.
    Juice,
}

impl Drink {
    /// Everything that a bar serves, in the order of the counter.
    pub const ALL: [Self; 3] = [Self::Beer, Self::Spirit, Self::Juice];

    /// Its price, in FCFA.
    #[must_use]
    pub fn price(self, tariffs: &BarTariffs) -> i64 {
        match self {
            Self::Beer => tariffs.beer,
            Self::Spirit => tariffs.spirit,
            Self::Juice => tariffs.juice,
        }
    }

    /// How much alcohol a whole glass has, in beers.
    #[must_use]
    pub fn alcohol(self) -> f32 {
        match self {
            Self::Beer => 1.0,
            Self::Spirit => 1.5,
            Self::Juice => 0.0,
        }
    }
}

/// How drunk the driver is, in beers.
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct Drunk(f32);

impl Drunk {
    /// Without any alcohol.
    pub const SOBER: Self = Self(0.0);

    /// After this many beers.
    #[must_use]
    pub fn after(beers: f32) -> Self {
        Self(beers.clamp(0.0, MOST))
    }

    /// How many beers he still feels.
    #[must_use]
    pub fn beers(self) -> f32 {
        self.0
    }

    /// The same after this share of a glass.
    #[must_use]
    pub fn with(self, drink: Drink, share: f32) -> Self {
        Self::after(self.0 + drink.alcohol() * share)
    }

    /// The same some seconds later.
    #[must_use]
    pub fn later(self, seconds: f32) -> Self {
        Self::after(self.0 - seconds / ONE_BEER)
    }

    /// Whether he has drunk nothing, or it is all gone.
    #[must_use]
    pub fn is_sober(self) -> bool {
        self.0 <= 0.0
    }

    /// Whether the bar still serves him this. Whoever is too drunk still gets a juice.
    #[must_use]
    pub fn is_served(self, drink: Drink) -> bool {
        drink.alcohol() == 0.0 || self.0 < REFUSED_FROM
    }

    /// How late he answers, and how slow his hands are.
    #[must_use]
    pub fn reaction(self) -> Reaction {
        Reaction::new(LATER * self.0, 1.0 - SLOWER * self.0)
    }

    /// Whether an officer who talks to him smells it.
    #[must_use]
    pub fn smells(self) -> bool {
        self.0 >= SMELLS_FROM
    }

    /// Chance of a police check for him, from that of a sober driver.
    #[must_use]
    pub fn check_chance(self, sober: f32) -> f32 {
        (sober * (1.0 + SEEN * self.0)).min(1.0)
    }

    /// Chance of a crash for him, from that of a sober driver.
    #[must_use]
    pub fn crash_chance(self, sober: f32) -> f32 {
        (sober * (1.0 + CRASHES * self.0)).min(1.0)
    }

    /// Chance that he gets away from an officer, from that of a sober driver.
    #[must_use]
    pub fn escape_chance(self, sober: f32) -> f32 {
        sober * (1.0 - CAUGHT * self.0).max(0.0)
    }
}

/// Why the bar did not serve the driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// He has drunk too much already.
    #[error("too drunk")]
    TooDrunk,
    /// He has less than the price in what he pays with.
    #[error("not enough money")]
    NotEnoughMoney,
}

/// Buys a drink. A refusal takes nothing. Returns the price that was paid.
///
/// # Errors
///
/// Returns [`Refusal::TooDrunk`] when the bar serves him no more alcohol, and
/// [`Refusal::NotEnoughMoney`] when he cannot pay.
pub fn order(
    drink: Drink,
    drunk: Drunk,
    wallet: &mut Wallet,
    tariffs: &BarTariffs,
) -> Result<i64, Refusal> {
    let price = drink.price(tariffs);
    if !drunk.is_served(drink) {
        Err(Refusal::TooDrunk)
    } else if !wallet.spend(price, Pays::Both) {
        Err(Refusal::NotEnoughMoney)
    } else {
        Ok(price)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tariffs::Tariffs;

    fn bar() -> BarTariffs {
        Tariffs::shipped().unwrap().bar
    }

    /// Nope's rule: nothing about alcohol is good for the player.
    #[test]
    fn each_beer_makes_everything_worse() {
        for beers in 0..5 {
            let [less, more] = [beers, beers + 1].map(|beers| Drunk::after(beers as f32));
            assert!(more.reaction().late() > less.reaction().late());
            assert!(more.reaction().hands() < less.reaction().hands());
            assert!(more.check_chance(0.2) > less.check_chance(0.2));
            assert!(more.crash_chance(0.02) > less.crash_chance(0.02));
            assert!(more.escape_chance(0.5) < less.escape_chance(0.5));
        }
    }

    #[test]
    fn a_sober_driver_rides_as_before() {
        let sober = Drunk::SOBER;
        assert_eq!(sober.reaction(), Reaction::SHARP);
        assert_eq!((sober.check_chance(0.2), sober.escape_chance(0.5)), (0.2, 0.5));
        assert!(!sober.smells() && Drunk::SOBER.with(Drink::Beer, 1.0).smells());
    }

    #[test]
    fn it_goes_away_with_time_only() {
        let drunk = Drunk::after(2.0);
        assert!(drunk.later(ONE_BEER).beers() < drunk.beers());
        assert!(drunk.later(2.0 * ONE_BEER).is_sober());
        assert_eq!(drunk.with(Drink::Juice, 1.0), drunk);
    }

    #[test]
    fn a_drink_costs_its_price() {
        let mut wallet = Wallet { cash: 5_000, mobile: 0 };
        let paid = order(Drink::Beer, Drunk::SOBER, &mut wallet, &bar());
        assert_eq!((paid, wallet.cash), (Ok(bar().beer), 5_000 - bar().beer));
    }

    #[test]
    fn whoever_is_too_drunk_only_gets_a_juice() {
        let (mut wallet, drunk) = (Wallet { cash: 5_000, mobile: 0 }, Drunk::after(REFUSED_FROM));
        assert_eq!(order(Drink::Spirit, drunk, &mut wallet, &bar()), Err(Refusal::TooDrunk));
        assert_eq!(wallet.cash, 5_000);
        assert!(order(Drink::Juice, drunk, &mut wallet, &bar()).is_ok());
    }

    #[test]
    fn nobody_drinks_on_credit() {
        let mut wallet = Wallet { cash: bar().beer - 1, mobile: 0 };
        let refused = order(Drink::Beer, Drunk::SOBER, &mut wallet, &bar());
        assert_eq!((refused, wallet.cash), (Err(Refusal::NotEnoughMoney), bar().beer - 1));
    }
}
