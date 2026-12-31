//! What a driver pays for what he knocks over.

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

/// What a driver pays after he knocked someone over.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HitTariffs {
    /// The people around the one who fell ask for it at once.
    pub crowd: i64,
    /// At the next check, for whoever rode away from them.
    pub fled: i64,
}

impl HitTariffs {
    /// A hit always costs something, and to ride away never costs less than to pay.
    pub(super) fn is_valid(&self) -> bool {
        self.crowd > 0 && self.fled > self.crowd
    }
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
    fn refuses_a_free_hit_and_a_flight_that_pays_off() {
        let shipped = include_str!("../../../../data/tariffs.toml");
        for (price, wrong) in [("crowd = 500", "crowd = 0"), ("fled = 1500", "fled = 500")] {
            let tariffs = Tariffs::from_toml(&shipped.replace(price, wrong));
            assert!(matches!(tariffs, Err(TariffError::FreeHit)), "{wrong}");
        }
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
}
