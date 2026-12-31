//! The people who saw the driver hit someone on foot. They stand around the bike and want money for the
//! one who fell. Whoever rides away from them pays more at the next check of the police.
//!
//! Places are in metres, as `(x, z)` on the ground. Nobody is ever hurt.

use crate::{
    Outcome,
    checkpoint::{Officer, Response},
    tariffs::Tariffs,
};

type Place = (f32, f32);

/// A driver this far from them fled, in metres.
pub const FLED: f32 = 25.0;
/// They wait this long for their money, in seconds. Then they tell the police.
pub const PATIENCE: f32 = 60.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 1.0;
/// The text of a saved game whose driver the police look for.
const WANTED: &str = "wanted";

/// What the driver does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Gives them the money at once.
    Pay,
    /// Rides away, or lets them wait.
    Flee,
}

/// What the answer costs now. Whoever flees pays later: see [`Witnesses::at_a_check`].
#[must_use]
pub fn resolve(answer: Answer, tariffs: &Tariffs) -> Outcome {
    match answer {
        Answer::Pay => {
            Outcome { paid: tariffs.hits.crowd, delay: tariffs.time.pay, ..Outcome::default() }
        }
        Answer::Flee => Outcome::default(),
    }
}

/// They want their money.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Claim {
    at: Place,
    /// Since the hit, in seconds.
    since: f32,
    /// Whether the driver stopped, so that they stand around the bike.
    is_around: bool,
}

/// What changed around the driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// The driver stopped, and people come to the bike.
    Gather,
    /// The driver fled. The police look for them from now on.
    Fled,
}

/// What people saw, and whether the police know it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Witnesses {
    claim: Option<Claim>,
    is_wanted: bool,
}

impl Witnesses {
    /// Nobody waits, and the police look for the driver or not.
    #[must_use]
    pub fn of(is_wanted: bool) -> Self {
        Self { claim: None, is_wanted }
    }

    /// Someone fell here. People who already wait for their money ask for no more.
    pub fn see_a_hit(&mut self, at: Place) {
        self.claim.get_or_insert(Claim { at, since: 0.0, is_around: false });
    }

    /// Some seconds pass, with the driver `at` this place and this fast.
    pub fn wait(&mut self, at: Place, speed: f32, seconds: f32) -> Option<Change> {
        let claim = self.claim.as_mut()?;
        claim.since += seconds;
        let far = (at.0 - claim.at.0).hypot(at.1 - claim.at.1);
        if far > FLED || claim.since > PATIENCE {
            self.flee();
            return Some(Change::Fled);
        }
        if claim.is_around || speed.abs() > STOPPED {
            return None;
        }
        // They come to the bike, which slid on after the hit.
        (claim.at, claim.is_around) = (at, true);
        Some(Change::Gather)
    }

    /// The driver leaves them without money. Returns whether anyone waited.
    pub fn flee(&mut self) -> bool {
        let waited = self.claim.take().is_some();
        self.is_wanted |= waited;
        waited
    }

    /// The driver gave them the money. A flight from before is not forgotten.
    pub fn take_the_money(&mut self) {
        self.claim = None;
    }

    /// Whether they wait for their money.
    #[must_use]
    pub fn wait_for_money(&self) -> bool {
        self.claim.is_some()
    }

    /// Whether the police look for the driver.
    #[must_use]
    pub fn is_wanted(&self) -> bool {
        self.is_wanted
    }

    /// Adds the price of the flight to what a check costs, and says whether it did. A thief in uniform knows
    /// nothing about it, and nobody asks a driver who `escaped` from a corrupt officer.
    pub fn at_a_check(
        &mut self,
        (officer, response): (Officer, Response),
        escaped: bool,
        outcome: Outcome,
        tariffs: &Tariffs,
    ) -> (Outcome, bool) {
        let is_asked = match officer {
            Officer::Honest => true,
            Officer::Corrupt => response != Response::Flee || !escaped,
            Officer::Impostor => false,
        };
        if !is_asked || !std::mem::take(&mut self.is_wanted) {
            return (outcome, false);
        }
        (Outcome { paid: outcome.paid + tariffs.hits.fled, ..outcome }, true)
    }

    /// What a saved game keeps. Whoever leaves the game while people wait fled from them.
    #[must_use]
    pub fn to_text(&self) -> &'static str {
        if self.is_wanted || self.claim.is_some() { WANTED } else { "" }
    }

    /// Reads it again. Any other text is a driver whom nobody looks for.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        Self::of(text.trim() == WANTED)
    }
}

#[cfg(test)]
mod tests;
