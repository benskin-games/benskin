//! How often a simulated driver stops at a bar.

use crate::{
    drink::{self, Drink, Drunk},
    tariffs::Tariffs,
    wallet::Wallet,
};

/// He stops at a bar after this many rides.
const RIDES_BETWEEN_BARS: u32 = 4;

/// What a driver does at the bars that he passes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Drinks {
    /// He rides on.
    #[default]
    Never,
    /// He has a ginger juice each time.
    Juice,
    /// He has one beer in the day.
    OneBeer,
    /// He has a beer each time.
    Beer,
    /// He has a strong one each time.
    Spirit,
}

impl Drinks {
    /// Every habit.
    pub const ALL: [Self; 5] = [Self::Never, Self::Juice, Self::OneBeer, Self::Beer, Self::Spirit];

    /// What he orders after this many rides.
    fn orders(self, rides: u32) -> Option<Drink> {
        let drink = match self {
            Self::Never => return None,
            Self::OneBeer if rides > RIDES_BETWEEN_BARS => return None,
            Self::Juice => Drink::Juice,
            Self::OneBeer | Self::Beer => Drink::Beer,
            Self::Spirit => Drink::Spirit,
        };
        rides.is_multiple_of(RIDES_BETWEEN_BARS).then_some(drink)
    }
}

/// How drunk the driver is during the day.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Bar {
    drunk: Drunk,
    since: u32,
}

impl Bar {
    /// How drunk he is at this second of the day.
    pub(super) fn drunk_at(&self, second: u32) -> Drunk {
        self.drunk.later(second.saturating_sub(self.since) as f32)
    }

    /// He stops at a bar if that is his habit. Returns the time that he loses.
    pub(super) fn visit(
        &mut self,
        habit: Drinks,
        rides: u32,
        second: u32,
        wallet: &mut Wallet,
        tariffs: &Tariffs,
    ) -> u32 {
        let Some(drink) = habit.orders(rides) else { return 0 };
        let drunk = self.drunk_at(second);
        if drink::order(drink, drunk, wallet, &tariffs.bar).is_err() {
            return 0;
        }
        (self.drunk, self.since) = (drunk.with(drink, 1.0), second);
        tariffs.time.glass
    }
}
