//! What a clean bike costs.

use serde::Deserialize;

/// What a driver pays beside the road for a clean bike.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WashTariffs {
    /// The bike, with the shoes of everyone on it.
    pub bike: i64,
}

#[cfg(test)]
mod tests {
    use crate::tariffs::{TariffError, Tariffs};

    #[test]
    fn refuses_a_wash_that_costs_nothing_or_takes_no_time() {
        let shipped = include_str!("../../../../data/tariffs.toml");
        for (wash, none) in [("bike = 200", "bike = 0"), ("\nwash = 8", "\nwash = 0")] {
            let tariffs = Tariffs::from_toml(&shipped.replace(wash, none));
            assert!(matches!(tariffs, Err(TariffError::FreeWash)), "{none}");
        }
    }
}
