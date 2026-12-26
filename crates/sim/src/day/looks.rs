//! Simulated drivers and the quarters that look for a clean bike. The rule is in
//! [`crate::standards`].

use fastrand::Rng;

use crate::{
    comfort::Mood,
    fare::Fare,
    standards::{Bonus, Quarter, Record},
    tariffs::Tariffs,
    wallet::Wallet,
    wash::{Answer, resolve},
    weather::Weather,
};

/// Keeps these quarters apart from the other luck of a day.
const LOOKS_SEED: u64 = 0xC1EA_4B1C_5EED_0481;
/// How often a client waits in each quarter, about as in the large town. Most of the banks stand on the
/// main street.
const OFTEN: [(Quarter, f32); 3] =
    [(Quarter::Offices, 0.03), (Quarter::Villas, 0.08), (Quarter::Banks, 0.1)];
/// How much more often for a driver who stays near them.
const MORE_OFTEN: f32 = 3.0;
/// Mud that one ride in the rain throws on what is still clean, and one on a road that dries.
const MUD: (f32, f32) = (0.4, 0.02);

/// How often it rained the evening before, and the mud that is still on the bike.
const YESTERDAY: (f32, f32) = (0.4, 0.5);

/// When a driver lets someone wash the bike.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Washes {
    /// Never.
    #[default]
    Never,
    /// As soon as mud is seen, even in the rain.
    Always,
    /// Once the rain is over, and two clients like this one add more for a clean bike than a wash costs.
    WhenItPays,
}

/// How a driver looks after the bike, and for whom.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Care {
    /// When they let someone wash it.
    pub washes: Washes,
    /// Whether they stay near the quarters that look for a clean bike.
    pub stays_near: bool,
}

/// The bike and the name of the driver, as clients see them.
pub(super) struct Looks {
    rng: Rng,
    care: Care,
    mud: f32,
    record: Record,
    /// How busy the day is, from 0 to 1.
    busy: f32,
}

impl Looks {
    pub(super) fn new(care: Care, seed: u64) -> Self {
        let mut rng = Rng::with_seed(seed ^ LOOKS_SEED);
        let busy = rng.f32();
        let mud = if rng.f32() < YESTERDAY.0 { YESTERDAY.1 } else { 0.0 };
        Self { rng, care, mud, record: Record::default(), busy }
    }

    /// What the next client pays, who may wait in such a quarter. The driver may wash the bike
    /// first, around the corner.
    pub(super) fn pays(
        &mut self,
        fare: Fare,
        (hour, weather): (f32, Weather),
        tariffs: &Tariffs,
        (wallet, elapsed): (&mut Wallet, &mut u32),
    ) -> Fare {
        let often = if self.care.stays_near { MORE_OFTEN } else { 1.0 };
        let mut roll = self.rng.f32() / often;
        let quarter = OFTEN.into_iter().find_map(|(quarter, share)| {
            roll -= share;
            (roll < 0.0).then_some(quarter)
        });
        let paid = |mud: f32| {
            let bonus = quarter.map_or_else(Bonus::default, |quarter| {
                let demand = quarter.demand(hour, self.busy);
                Bonus::of(quarter, demand, mud, self.record, &tariffs.income)
            });
            bonus.on(fare, &tariffs.income)
        };
        let washes = match self.care.washes {
            Washes::Never => false,
            Washes::Always => self.mud > MUD.1,
            Washes::WhenItPays => {
                weather != Weather::Rain
                    && paid(0.0).price - paid(self.mud).price > tariffs.wash.bike / 2
            }
        };
        let fare = paid(if washes { 0.0 } else { self.mud });
        if washes {
            let washed = resolve(Answer::Pay, tariffs);
            wallet.settle(washed);
            *elapsed += washed.delay;
            self.mud = 0.0;
        }
        fare
    }

    /// The ride is over.
    pub(super) fn ends(&mut self, mood: Mood, weather: Weather) {
        self.record.ends(mood);
        let thrown = if weather == Weather::Rain { MUD.0 } else { MUD.1 };
        self.mud += (1.0 - self.mud) * thrown;
    }
}
