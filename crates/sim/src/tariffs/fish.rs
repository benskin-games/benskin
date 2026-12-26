//! What the fish that speaks takes.

use serde::Deserialize;

use super::TariffError;

/// The share of the cash that the fish steals. It lies between the two, from 0 to 1.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FishTariffs {
    /// The smallest share.
    pub least: f32,
    /// The largest one.
    pub most: f32,
}

impl FishTariffs {
    pub(super) fn check(&self) -> Result<(), TariffError> {
        let is_valid = 0.0 < self.least && self.least <= self.most && self.most <= 1.0;
        if is_valid { Ok(()) } else { Err(TariffError::WrongFish) }
    }
}

#[cfg(test)]
mod tests {
    use crate::tariffs::{TariffError, Tariffs};

    #[test]
    fn refuses_a_fish_that_takes_nothing_or_more_than_there_is() {
        let shipped = include_str!("../../../../data/tariffs.toml");
        let section = shipped.find("[fish]").unwrap();
        for (share, wrong) in [("least = 0.1", "least = 0.0"), ("most = 0.6", "most = 1.1")] {
            let (before, fish) = shipped.split_at(section);
            let tariffs = Tariffs::from_toml(&format!("{before}{}", fish.replace(share, wrong)));
            assert!(matches!(tariffs, Err(TariffError::WrongFish)), "{wrong}");
        }
    }
}
