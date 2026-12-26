//! Prices of a bar. The rules are in [`crate::drink`].

use serde::Deserialize;

use super::CheckpointTariffs;

/// Prices of a bar.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarTariffs {
    /// A large bottle of beer.
    pub beer: i64,
    /// A small glass of strong alcohol.
    pub spirit: i64,
    /// Ginger juice, without alcohol.
    pub juice: i64,
}

impl BarTariffs {
    /// Whether each glass costs money, and riding drunk more than the usual fine.
    pub(super) fn is_valid(&self, checkpoint: &CheckpointTariffs) -> bool {
        let prices = [self.beer, self.spirit, self.juice];
        prices.iter().all(|&price| price > 0) && checkpoint.drunk_fine > checkpoint.fine
    }
}

#[cfg(test)]
mod tests {
    use crate::tariffs::{TariffError, Tariffs};

    #[test]
    fn refuses_alcohol_that_costs_nothing() {
        for (price, free) in [("beer = 600", "beer = 0"), ("drunk_fine = 3000", "drunk_fine = 9")] {
            let text = include_str!("../../../../data/tariffs.toml").replace(price, free);
            assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::FreeDrink)), "{price}");
        }
    }
}
