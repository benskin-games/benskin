//! What simulated drivers do with strangers. Their rule is in [`crate::bandit`].

use fastrand::Rng;

use super::CLUE_READING_CHANCE;
use crate::{
    Outcome,
    bandit::{
        Answer, Clues, Lights, Payment, STRANGERS, Stranger, best_on_the_way, resolve, takes,
    },
    tariffs::Tariffs,
};

/// Keeps strangers apart from what happens on the road, which has the same seed.
pub(super) const STRANGER_SEED: u64 = 0x57A4_96E4_5EED_0033;
/// How often a lit crossroads is near.
const NEAR_THE_LIGHTS: f32 = 0.5;

/// How often the driver notices the second bike. It stays there, so he rarely misses it.
const SEES_THE_BIKE: f32 = 0.95;

/// How a simulated driver decides about a stranger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trust {
    /// Reads the clues, and misses one time in five each of them.
    ReadsClues,
    /// Takes everyone wherever they want.
    GoesOn,
    /// Never takes a stranger.
    RefusesStrangers,
    /// Refuses whoever shows a clue before the ride, and goes on with the others.
    RefusesAnyClue,
    /// Turns towards a lit crossroads with every stranger.
    Reroutes,
    /// Takes everyone, and drops off whoever shows a clue.
    DropsOff,
}

impl Trust {
    /// Every way of deciding.
    pub const ALL: [Self; 6] = [
        Self::ReadsClues,
        Self::GoesOn,
        Self::RefusesStrangers,
        Self::RefusesAnyClue,
        Self::Reroutes,
        Self::DropsOff,
    ];
}

/// A stranger who wants a ride, and what the driver notices.
#[derive(Debug, Clone, Copy)]
pub(super) struct Meeting {
    stranger: Stranger,
    noticed: Clues,
    lights: Lights,
}

impl Meeting {
    /// The next client, when it is a stranger.
    pub(super) fn rolled(rng: &mut Rng) -> Option<Self> {
        let is_stranger = rng.f32() < STRANGERS;
        let stranger = Stranger::met(std::array::from_fn(|_| rng.f32()));
        let mut hears = |shown: bool| rng.f32() < CLUE_READING_CHANCE && shown;
        let noticed = Clues {
            vague: hears(stranger.clues.vague),
            never_bargains: hears(stranger.clues.never_bargains),
            followed: rng.f32() < SEES_THE_BIKE && stranger.clues.followed,
        };
        let lights = if rng.f32() < NEAR_THE_LIGHTS { Lights::Near } else { Lights::Far };
        is_stranger.then_some(Self { stranger, noticed, lights })
    }

    /// What it costs to refuse them, when this driver does.
    pub(super) fn refused(&self, trust: Trust, tariffs: &Tariffs) -> Option<Outcome> {
        let refuses = match trust {
            Trust::ReadsClues => !takes(self.noticed),
            Trust::RefusesStrangers => true,
            Trust::RefusesAnyClue => self.noticed.before_the_ride().count() > 0,
            Trust::GoesOn | Trust::Reroutes | Trust::DropsOff => false,
        };
        refuses.then(|| resolve(self.stranger.is_bandit, Answer::Refuse, self.lights, tariffs).0)
    }

    /// How the ride with them ends.
    pub(super) fn ends(&self, trust: Trust, tariffs: &Tariffs) -> (Outcome, Payment) {
        let answer = match trust {
            Trust::ReadsClues => best_on_the_way(self.noticed, self.lights),
            Trust::Reroutes => Answer::Reroute,
            Trust::DropsOff if self.noticed.count() > 0 => Answer::DropOff,
            Trust::DropsOff | Trust::GoesOn | Trust::RefusesStrangers | Trust::RefusesAnyClue => {
                Answer::GoOn
            }
        };
        resolve(self.stranger.is_bandit, answer, self.lights, tariffs)
    }
}
