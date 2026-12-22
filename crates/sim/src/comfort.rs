//! A client who is shaken too much asks to get off, and the ride is lost.
//!
//! Only hard jolts count, so a bad road taken slowly is bearable. It takes a bad road and a
//! careless driver together to lose a client.

use crate::tariffs::Income;

/// Sudden speed change in any direction that a client does not mind, in metres per second.
const BEARABLE: f32 = 1.2;
/// Jolting that an ordinary client accepts before getting off.
const ORDINARY_PATIENCE: f32 = 10.0;

/// How a client feels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    /// Enjoys the ride and will tip.
    Calm,
    /// Complains, and will not tip. The driver's last warning.
    Worried,
    /// Asks to get off without paying.
    WantsOff,
}

impl Mood {
    /// What the client pays on arrival, in FCFA.
    #[must_use]
    pub fn payment(self, income: &Income) -> i64 {
        match self {
            Self::Calm => income.fare + income.tip,
            Self::Worried => income.fare,
            Self::WantsOff => 0,
        }
    }
}

/// The patience of one client. Two clients on the same bike each have their own.
#[derive(Debug, Clone, PartialEq)]
pub struct Comfort {
    patience: f32,
    jolting: f32,
}

impl Default for Comfort {
    fn default() -> Self {
        Self::with_patience(1.0)
    }
}

impl Comfort {
    /// A client with a share of the ordinary patience: 0.5 for a groom holding a cake.
    #[must_use]
    pub fn with_patience(share: f32) -> Self {
        Self { patience: ORDINARY_PATIENCE * share, jolting: 0.0 }
    }

    /// Shakes the client. `speed_change` is the sudden speed change in any direction, in metres
    /// per second.
    pub fn jolt(&mut self, speed_change: f32) {
        let excess = (speed_change.abs() - BEARABLE).max(0.0);
        self.jolting += excess * excess;
    }

    /// How the client feels now.
    #[must_use]
    pub fn mood(&self) -> Mood {
        if self.jolting >= self.patience {
            Mood::WantsOff
        } else if self.jolting >= self.patience / 2.0 {
            Mood::Worried
        } else {
            Mood::Calm
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INCOME: Income = Income { fare: 300, tip: 100 };

    fn after(jolts: &[f32]) -> Mood {
        let mut client = Comfort::default();
        jolts.iter().for_each(|&jolt| client.jolt(jolt));
        client.mood()
    }

    #[test]
    fn a_bad_road_taken_slowly_never_loses_the_client() {
        assert_eq!(after(&[BEARABLE; 500]), Mood::Calm);
    }

    #[test]
    fn a_bad_road_taken_fast_loses_the_client() {
        assert_eq!(after(&[3.0; 4]), Mood::WantsOff);
    }

    #[test]
    fn the_client_complains_before_getting_off() {
        assert_eq!(after(&[3.0; 2]), Mood::Worried);
    }

    #[test]
    fn landing_shakes_as_much_as_taking_off() {
        assert_eq!(after(&[-3.0; 4]), after(&[3.0; 4]));
    }

    #[test]
    fn an_impatient_client_leaves_sooner() {
        let mut groom = Comfort::with_patience(0.5);
        groom.jolt(3.0);
        groom.jolt(3.0);
        assert_eq!(groom.mood(), Mood::WantsOff);
    }

    #[test]
    fn a_client_who_gets_off_pays_nothing() {
        assert_eq!(Mood::WantsOff.payment(&INCOME), 0);
    }

    #[test]
    fn a_worried_client_pays_without_a_tip() {
        assert_eq!(Mood::Worried.payment(&INCOME), INCOME.fare);
    }
}
