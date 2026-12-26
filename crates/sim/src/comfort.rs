//! A client who is shaken or kept waiting too much asks to get off, and the ride is lost.
//!
//! Only hard jolts count, so a bad road taken slowly is bearable. It takes a bad road and a
//! careless driver together to lose a client on the way. Waiting adds to the jolts: a client
//! complains during one visit to the shop, and does not stay for a second one. So does a ride that
//! takes too long: see [`crate::hurry`]. An animal that bites makes them angry at once.

use crate::tariffs::Income;

/// Sudden speed change in any direction that a client does not mind, in metres per second.
const BEARABLE: f32 = 1.2;
/// Jolting and waiting that an ordinary client accepts before getting off.
const ORDINARY_PATIENCE: f32 = 10.0;
/// Patience lost per second of waiting.
const WAITING: f32 = 0.1;
/// Patience lost per second of a chase after someone else, which this client never asked for.
const CHASING: f32 = 0.25;
/// Share of a client's own patience that a bite takes. A calm client complains at once, and only one
/// who already complains gets off.
const BITE: f32 = 0.5;

/// Whether a client minds this sudden speed change, in metres per second.
#[must_use]
pub fn is_felt(speed_change: f32) -> bool {
    speed_change.abs() > BEARABLE
}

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
    /// Jolting and waiting that the client has suffered so far.
    discomfort: f32,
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
        Self { patience: ORDINARY_PATIENCE * share, discomfort: 0.0 }
    }

    /// Gives the client another share of the ordinary patience, above 0. The share already used stays the
    /// same, so a change of weather alone never changes a mood.
    pub fn set_patience(&mut self, share: f32) {
        let patience = ORDINARY_PATIENCE * share;
        self.discomfort *= patience / self.patience;
        self.patience = patience;
    }

    /// Shakes the client. `speed_change` is the sudden speed change in any direction, in metres
    /// per second.
    pub fn jolt(&mut self, speed_change: f32) {
        let excess = (speed_change.abs() - BEARABLE).max(0.0);
        self.discomfort += excess * excess;
    }

    /// Keeps the client waiting on the bike.
    pub fn wait(&mut self, seconds: u32) {
        self.discomfort += seconds as f32 * WAITING;
    }

    /// Leaves the client alone on the bike for a moment, while the driver walks.
    pub fn left_alone(&mut self, seconds: f32) {
        self.discomfort += seconds * WAITING;
    }

    /// Takes the client along on a chase after someone else.
    pub fn chase(&mut self, seconds: f32) {
        self.discomfort += seconds * CHASING;
    }

    /// Lets an animal bite the driver, right in front of the client.
    pub fn bite(&mut self) {
        self.discomfort += self.patience * BITE;
    }

    /// Lets the client sit through a ride that takes too long. `share` is the part of an ordinary
    /// patience that it uses up.
    pub fn delay(&mut self, share: f32) {
        self.discomfort += share * ORDINARY_PATIENCE;
    }

    /// How the client feels now.
    #[must_use]
    pub fn mood(&self) -> Mood {
        if self.discomfort >= self.patience {
            Mood::WantsOff
        } else if self.discomfort >= self.patience / 2.0 {
            Mood::Worried
        } else {
            Mood::Calm
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tariffs::Tariffs;

    const INCOME: Income = Income { fare: 300, tip: 100 };

    fn after_shop_visits(visits: u32) -> Mood {
        let visit = Tariffs::shipped().unwrap().time.shop_visit;
        let mut client = Comfort::default();
        (0..visits).for_each(|_| client.wait(visit));
        client.mood()
    }

    fn after_shop_visits_of(seconds: u32) -> Mood {
        let mut client = Comfort::default();
        client.wait(seconds);
        client.mood()
    }

    fn after(jolts: &[f32]) -> Mood {
        let mut client = Comfort::default();
        jolts.iter().for_each(|&jolt| client.jolt(jolt));
        client.mood()
    }

    #[test]
    fn a_client_left_alone_loses_patience_as_in_the_shop() {
        let mut alone = Comfort::default();
        (0..64 * 60).for_each(|_| alone.left_alone(1.0 / 64.0));
        assert_eq!(alone.mood(), after_shop_visits_of(60));
        alone.left_alone(60.0);
        assert_eq!(alone.mood(), Mood::WantsOff);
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
    fn a_change_of_patience_changes_no_mood_by_itself() {
        for jolts in [0, 1, 2, 3, 4] {
            let mut client = Comfort::default();
            (0..jolts).for_each(|_| client.jolt(3.0));
            let before = client.mood();
            for share in [0.7, 1.0, 0.8, 0.5, 1.0] {
                client.set_patience(share);
                assert_eq!(client.mood(), before, "after {jolts} jolts, with {share}");
            }
        }
    }

    #[test]
    fn a_client_whose_patience_drops_minds_the_next_jolts_like_an_impatient_one() {
        let jolts_until_off = |mut client: Comfort| {
            (1..100).find(|_| {
                client.jolt(2.0);
                client.mood() == Mood::WantsOff
            })
        };
        let mut changed = Comfort::default();
        changed.set_patience(0.5);
        let impatient = jolts_until_off(Comfort::with_patience(0.5));
        assert_eq!(jolts_until_off(changed), impatient);
        assert!(impatient < jolts_until_off(Comfort::default()));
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

    #[test]
    fn one_shop_visit_makes_a_calm_client_worried_without_losing_them() {
        assert_eq!(after_shop_visits(1), Mood::Worried);
    }

    #[test]
    fn two_shop_visits_lose_the_client() {
        assert_eq!(after_shop_visits(2), Mood::WantsOff);
    }

    #[test]
    fn a_bite_makes_anyone_angry_and_a_second_one_loses_them() {
        for share in [0.5, 0.6, 0.7, 1.0] {
            let mut client = Comfort::with_patience(share);
            client.bite();
            assert_eq!(client.mood(), Mood::Worried, "with {share}");
            client.bite();
            assert_eq!(client.mood(), Mood::WantsOff, "with {share}");
        }
    }

    #[test]
    fn a_bite_alone_never_loses_a_client_who_was_calm() {
        let mut client = Comfort::default();
        client.wait(49);
        assert_eq!(client.mood(), Mood::Calm);
        client.bite();
        assert_eq!(client.mood(), Mood::Worried);
    }

    #[test]
    fn waiting_and_jolting_add_up() {
        let mut client = Comfort::default();
        client.wait(40);
        client.jolt(3.0);
        assert_eq!(client.mood(), Mood::Worried);
    }
}
