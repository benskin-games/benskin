//! Bandits who pose as clients, and the clues that give them away.
//!
//! Now and then, a client is a stranger: someone whom the driver never saw before. Few of them are
//! bandits. Three clues speak against them, and honest strangers show some of these too, so one
//! clue is never a proof.
//!
//! The scene ends before any violence: a bandit takes money and time, and nobody is hurt.

use crate::{Outcome, tariffs::Tariffs};

mod follower;
mod ride;

pub use follower::Follower;
pub use ride::{Moment, PULLED_OVER, Ride, Step, TALKS, aside, from_the_lights};

/// Share of the clients who are strangers.
pub const STRANGERS: f32 = 0.25;
/// Share of the strangers who are bandits.
const BANDITS: f32 = 0.20;
/// How often a stranger shows each clue: a bandit, then someone honest.
const VAGUE: (f32, f32) = (0.85, 0.4);
const NEVER_BARGAINS: (f32, f32) = (0.85, 0.4);
const FOLLOWED: (f32, f32) = (0.95, 0.1);

/// What speaks against a stranger.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Clues {
    /// They cannot say where they go. The driver hears it before they get on.
    pub vague: bool,
    /// They take the first price. The driver hears it as they get on.
    pub never_bargains: bool,
    /// A second bike rides behind. The driver sees it on the way.
    pub followed: bool,
}

impl Clues {
    /// The clues that the driver has before he sets off.
    #[must_use]
    pub fn before_the_ride(self) -> Self {
        Self { followed: false, ..self }
    }

    /// How many there are.
    #[must_use]
    pub fn count(self) -> u8 {
        [self.vague, self.never_bargains, self.followed].map(u8::from).iter().sum()
    }
}

/// Someone whom the driver never saw before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stranger {
    /// Whether they are here to rob the driver.
    pub is_bandit: bool,
    /// What the driver can notice.
    pub clues: Clues,
}

impl Stranger {
    /// Who waits there, for four rolls between 0 and 1: one for who it is, then one for each clue.
    #[must_use]
    pub fn met([who, vague, bargains, followed]: [f32; 4]) -> Self {
        let is_bandit = who < BANDITS;
        let shows = |roll: f32, (bandit, honest): (f32, f32)| {
            roll < if is_bandit { bandit } else { honest }
        };
        let clues = Clues {
            vague: shows(vague, VAGUE),
            never_bargains: shows(bargains, NEVER_BARGAINS),
            followed: shows(followed, FOLLOWED),
        };
        Self { is_bandit, clues }
    }
}

/// What the driver does with a stranger. No button asks for it: where he rides and stops is the
/// answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Rides on before they get on.
    Refuse,
    /// Turns towards a lit crossroads. A bandit does not like to be seen there, and gets off.
    Reroute,
    /// Pulls over, and lets them get off.
    DropOff,
    /// Rides where they say.
    GoOn,
}

/// How far the next lit crossroads is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lights {
    /// Almost on the way.
    Near,
    /// On the other side of the neighbourhood.
    Far,
}

/// What a stranger pays at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Payment {
    /// Nothing.
    Nothing,
    /// The fare, and nothing for the detour.
    FareOnly,
    /// What any client pays, by their mood.
    ByMood,
}

/// What an answer costs beside the ride itself, and what the stranger pays.
#[must_use]
pub fn resolve(
    is_bandit: bool,
    answer: Answer,
    lights: Lights,
    tariffs: &Tariffs,
) -> (Outcome, Payment) {
    let time = &tariffs.time;
    let lost = |delay| Outcome { delay, ..Outcome::default() };
    let honest = |payment| if is_bandit { Payment::Nothing } else { payment };
    match answer {
        Answer::Refuse => (lost(time.search), Payment::Nothing),
        Answer::Reroute => {
            let detour = match lights {
                Lights::Near => time.lights_near,
                Lights::Far => time.lights_far,
            };
            (lost(detour), honest(Payment::FareOnly))
        }
        // The half of the ride that is left out pays for the time to find someone else.
        Answer::DropOff => (Outcome::default(), Payment::Nothing),
        Answer::GoOn if is_bandit => (robbery(tariffs), Payment::Nothing),
        Answer::GoOn => (Outcome::default(), Payment::ByMood),
    }
}

/// What it costs to follow a bandit to the end: the cash, a repair and some time.
#[must_use]
pub fn robbery(tariffs: &Tariffs) -> Outcome {
    let delay = tariffs.time.robbery;
    Outcome { repair: tariffs.costs.repair, delay, robbed: true, ..Outcome::default() }
}

/// What someone who reads the clues does before the ride.
#[must_use]
pub fn takes(clues: Clues) -> bool {
    clues.before_the_ride().count() < 2
}

/// What someone who reads the clues does on the way.
#[must_use]
pub fn best_on_the_way(clues: Clues, lights: Lights) -> Answer {
    match (clues.followed, clues.before_the_ride().count()) {
        (false, _) | (true, 0) => Answer::GoOn,
        (true, 1) if lights == Lights::Near => Answer::Reroute,
        (true, _) => Answer::DropOff,
    }
}

#[cfg(test)]
mod tests;
