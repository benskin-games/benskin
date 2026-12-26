//! What a driver pays beside the road, for things that he broke or for a clean bike.

use serde::Deserialize;

/// What a driver pays for the things that he knocks over in a yard.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YardTariffs {
    /// A pot, with what was in it.
    pub pot: i64,
    /// A wooden bench.
    pub bench: i64,
}

/// What a driver pays for a pole that he knocked over.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoleTariffs {
    /// The crew of the power company puts it up at once.
    pub repair: i64,
}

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
    fn refuses_a_pot_that_costs_nothing() {
        let text = include_str!("../../../../data/tariffs.toml").replace("pot = 150", "pot = 0");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::FreeBelonging)));
    }

    #[test]
    fn refuses_a_pole_that_costs_nothing() {
        let text =
            include_str!("../../../../data/tariffs.toml").replace("repair = 700", "repair = 0");
        assert!(matches!(Tariffs::from_toml(&text), Err(TariffError::FreePole)));
    }

    #[test]
    fn refuses_a_pole_that_takes_no_time() {
        let shipped = include_str!("../../../../data/tariffs.toml");
        for (time, none) in
            [("raise_pole = 12", "raise_pole = 0"), ("around_pole = 30", "around_pole = 0")]
        {
            let tariffs = Tariffs::from_toml(&shipped.replace(time, none));
            assert!(matches!(tariffs, Err(TariffError::PoleInNoTime)), "{none}");
        }
    }

    #[test]
    fn refuses_a_wash_that_costs_nothing_or_takes_no_time() {
        let shipped = include_str!("../../../../data/tariffs.toml");
        for (wash, none) in [("bike = 200", "bike = 0"), ("\nwash = 8", "\nwash = 0")] {
            let tariffs = Tariffs::from_toml(&shipped.replace(wash, none));
            assert!(matches!(tariffs, Err(TariffError::FreeWash)), "{none}");
        }
    }
}
