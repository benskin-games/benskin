//! Lines spoken by officers, bandits, runaway clients, other riders, the owners of yards and
//! people who move house, in French and English.
//!
//! The words are a clue. An honest officer names a paper, a corrupt one hints, and an impostor
//! gets the job wrong. All three wear a uniform that looks right, and no line names a force, so
//! each line fits any of them.

mod bandit;
mod corrupt_officer;
mod honest_officer;
mod impostor;
mod mover;
mod other_rider;
mod owner;
mod runaway;

use super::{Joke, Line};
use crate::checkpoint::Officer;

/// Who speaks on the road, besides the passengers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    /// Someone in uniform at a checkpoint.
    Officer(Officer),
    /// A bandit who poses as a client.
    Bandit,
    /// A client who leaves without paying.
    Runaway,
    /// Another moto-taxi rider, who wants the same clients.
    OtherRider,
    /// Someone whose yard, passage or veranda is a shortcut.
    Owner,
    /// Someone who moves house, or brings a pig home from the market.
    Mover,
}

/// Someone the driver has to read.
#[derive(Debug, Clone, Copy)]
pub struct Stranger {
    /// Who speaks.
    pub who: Speaker,
    /// The one trait that gives them away.
    pub habit: &'static str,
    /// What they say.
    pub jokes: &'static [Joke],
}

impl Stranger {
    /// Every version of every joke, in order.
    pub fn lines(&self) -> impl Iterator<Item = &Line> + '_ {
        self.jokes.iter().flat_map(|joke| &joke.versions)
    }
}

impl Speaker {
    /// Everything this speaker says.
    #[must_use]
    pub fn jokes(self) -> &'static [Joke] {
        STRANGERS
            .iter()
            .find(|stranger| stranger.who == self)
            .map_or(&[], |stranger| stranger.jokes)
    }
}

/// Every stranger.
pub const STRANGERS: [Stranger; 8] = [
    honest_officer::HONEST_OFFICER,
    corrupt_officer::CORRUPT_OFFICER,
    impostor::IMPOSTOR,
    bandit::BANDIT,
    runaway::RUNAWAY,
    other_rider::OTHER_RIDER,
    owner::OWNER,
    mover::MOVER,
];

#[cfg(test)]
mod tests;
