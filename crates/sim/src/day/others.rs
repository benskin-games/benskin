//! The other riders whom a simulated driver meets in a day.

use fastrand::Rng;

use crate::{
    colleagues::{Answer, Deed, Respect, contest},
    tariffs::Durations,
};

/// Keeps the other riders apart from what happens on the road, which has the same seed.
const SEED: u64 = 0x5EED_0F41_7A15_0089;
/// How often another rider wants the same client.
const WANTED_BY_TWO: f32 = 0.35;
/// How often the driver is the first to stop.
const FIRST: f32 = 0.5;
/// How often a thief is there before the client is on the other bike.
const IN_TIME: f32 = 0.5;
/// How often a rider has broken down beside the road, on each ride.
const BROKEN_DOWN: f32 = 0.05;
/// How often a driver sees rightly who stopped first.
const READS: f32 = 0.8;

/// How a simulated driver treats the other riders.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Manners {
    /// Goes for a client when he is the first, and gives way when he is not. Is wrong one time in
    /// five. Stops for a rider who has broken down until they call him a colleague.
    #[default]
    ReadsTheRoad,
    /// Goes for every client, and stops for nobody.
    AlwaysRaces,
    /// Leaves every client to the other one, and stops for everybody.
    AlwaysGivesWay,
}

impl Manners {
    /// Every way to treat them.
    pub const ALL: [Self; 3] = [Self::ReadsTheRoad, Self::AlwaysRaces, Self::AlwaysGivesWay];

    fn answer(self, seems_first: bool) -> Answer {
        match self {
            Self::AlwaysRaces => Answer::Race,
            Self::ReadsTheRoad if seems_first => Answer::Race,
            Self::ReadsTheRoad | Self::AlwaysGivesWay => Answer::GiveWay,
        }
    }

    fn stops_for(self, respect: Respect) -> bool {
        match self {
            Self::AlwaysRaces => false,
            // Someone whom even the least friendly rider helps needs no more thanks.
            Self::ReadsTheRoad => !respect.helps(1.0),
            Self::AlwaysGivesWay => true,
        }
    }
}

/// How the driver came to a client, or did not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Search {
    /// Nobody else wanted this client.
    Alone,
    /// The driver has the client whom another rider wanted.
    Won,
    /// The other rider has the client.
    Lost,
}

/// The other riders of one day, and what they think of the driver.
pub(super) struct Others {
    rng: Rng,
    manners: Manners,
    pub(super) respect: Respect,
}

impl Others {
    pub(super) fn new(manners: Manners, respect: Respect, seed: u64) -> Self {
        Self { rng: Rng::with_seed(seed ^ SEED), manners, respect }
    }

    /// Whether the driver gets this client, whom another rider may want too.
    pub(super) fn take_the_client(&mut self) -> Search {
        let [wanted, first, reads, cuts, in_time] = std::array::from_fn(|_| self.rng.f32());
        if wanted >= WANTED_BY_TWO {
            return Search::Alone;
        }
        let is_first = first < FIRST;
        let answer = self.manners.answer(is_first == (reads < READS));
        let end = contest(answer, is_first, self.respect.cuts_in(cuts), in_time < IN_TIME);
        self.remember(end.deed);
        if end.has_client { Search::Won } else { Search::Lost }
    }

    /// The time that the driver spends on a rider who has broken down.
    pub(super) fn stop_for_one_in_trouble(&mut self, time: &Durations) -> u32 {
        if self.rng.f32() >= BROKEN_DOWN {
            return 0;
        }
        let stops = self.manners.stops_for(self.respect);
        self.remember(Some(if stops { Deed::Helped } else { Deed::RodePast }));
        if stops { time.help } else { 0 }
    }

    /// Whether someone helps the driver now.
    pub(super) fn help(&mut self) -> bool {
        self.respect.helps(self.rng.f32())
    }

    fn remember(&mut self, deed: Option<Deed>) {
        self.respect = deed.map_or(self.respect, |deed| self.respect.after(deed));
    }
}
