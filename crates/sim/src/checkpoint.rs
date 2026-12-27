//! Three men in uniform, and no single reflex that beats them all.
//!
//! Nobody presses a button to answer them. Where the driver stops, or that they ride through, is
//! the answer.

use crate::{
    Outcome,
    drink::Drunk,
    region::Region,
    tariffs::{CheckpointTariffs, Durations},
    weather::Weather,
};

/// Chance of a check on a ride over a road that is neither good nor bad.
const USUAL_CHANCE: f32 = 0.20;
const PAPERS_VALID_CHANCE: f32 = 0.85;
const ESCAPE_CHANCE: f32 = 0.5;
/// How often a second officer waits on the way around a check. With less, always turning off would
/// earn more than reading the officers.
const SECOND_CHANCE: f32 = 0.6;

/// The officers watch a driver from this far before the line, in metres. Before that, the driver
/// can still turn off.
pub const WATCHED: f32 = 40.0;
/// The officers do not see someone who rides further from the middle of the road, in metres.
pub const OUT_OF_THE_WAY: f32 = 20.0;
/// A colleague of the driver waits this far before the line and warns them, in metres.
pub const WARNED: f32 = WATCHED + 50.0;
/// A driver who stops this close to the line answers, in metres.
pub(crate) const REACH: f32 = 14.0;
/// This far behind the line, the driver fled, in metres.
const PAST: f32 = 4.0;
/// A driver who stops this far from the middle of the road, on the side of the officer, pulled
/// over to talk, in metres.
pub const PULLED_OVER: f32 = 4.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.5;
/// How long a stop lasts before it is an answer, in seconds.
const ANSWER: f32 = 1.0;
/// Someone who turned around and is this far from the line is forgotten, in metres.
const FORGOTTEN: f32 = 60.0;

/// Chance that a ride over a road of this quality meets a check, from 0 for a bad road to 1 for a
/// good one. Good roads are where the police wait.
#[must_use]
pub fn chance_on(road: f32) -> f32 {
    USUAL_CHANCE * (0.25 + 1.5 * road.clamp(0.0, 1.0))
}

/// Whether the papers are valid today, for a `roll` between 0 and 1.
#[must_use]
pub fn papers_are_valid(roll: f32) -> bool {
    roll < PAPERS_VALID_CHANCE
}

/// How much more often the police stop a driver without a light in the rain.
const SEEN_WITHOUT_LIGHT: f32 = 1.2;

/// Whether this driver rides without a light although the rain asks for one. The driver has a
/// light when the headlamp is on and not broken.
#[must_use]
pub fn lacks_light(weather: Weather, has_light: bool) -> bool {
    weather == Weather::Rain && !has_light
}

/// Chance of a check, from the usual one, for a driver who lacks a light or not.
#[must_use]
pub fn chance_for(usual: f32, lacks_light: bool) -> f32 {
    if lacks_light { (usual * SEEN_WITHOUT_LIGHT).min(1.0) } else { usual }
}

/// What an honest officer finds wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// The driver smells of alcohol.
    Drunk,
    /// The papers are not valid.
    Papers,
    /// More than one client sits on the bike: this many too many.
    Crowd(usize),
    /// The driver rides in the rain without a light.
    Light,
}

impl Fault {
    /// The worst fault, if there is any. The driver pays for that one only.
    #[must_use]
    pub fn found(
        papers_valid: bool,
        clients: usize,
        lacks_light: bool,
        drunk: Drunk,
    ) -> Option<Self> {
        if drunk.smells() {
            Some(Self::Drunk)
        } else if !papers_valid {
            Some(Self::Papers)
        } else if clients > 1 {
            Some(Self::Crowd(clients - 1))
        } else {
            lacks_light.then_some(Self::Light)
        }
    }
}

/// Whether someone who flees a corrupt officer gets away, for a `roll` between 0 and 1. A drunk
/// driver gets away less often.
#[must_use]
pub fn gets_away(roll: f32, drunk: Drunk) -> bool {
    roll < drunk.escape_chance(ESCAPE_CHANCE)
}

/// Whether a second officer waits on the way around a check, for a `roll` between 0 and 1.
#[must_use]
pub fn second_waits(roll: f32) -> bool {
    roll < SECOND_CHANCE
}

/// Who is really standing at the checkpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Officer {
    /// Checks papers and lets the rider go.
    Honest,
    /// Always finds a fault, until paid.
    Corrupt,
    /// A thief in uniform.
    Impostor,
}

impl Officer {
    /// Who stands there, for a `roll` between 0 and 1.
    #[must_use]
    pub fn picked(roll: f32) -> Self {
        match roll {
            ..0.4 => Self::Honest,
            ..0.7 => Self::Corrupt,
            _ => Self::Impostor,
        }
    }

    /// The same for a check on this map. The town on the lake is out of the way, so almost everybody in
    /// uniform there is a thief. A few honest officers stay: who always flees pays for it.
    #[must_use]
    pub fn picked_in(region: Region, roll: f32) -> Self {
        match (region, roll) {
            (Region::LakeTown, ..0.1) => Self::Honest,
            (Region::LakeTown, ..0.15) => Self::Corrupt,
            (Region::LakeTown, _) => Self::Impostor,
            _ => Self::picked(roll),
        }
    }
}

/// What the rider does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response {
    /// Stop and show the papers.
    Stop,
    /// Stop and bargain.
    Negotiate,
    /// Accelerate.
    Flee,
}

/// A driver who rides up to a check.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Approach {
    watched: bool,
    /// How long the bike has stopped, in seconds.
    still: f32,
}

impl Approach {
    /// Whether the officers watch the driver.
    #[must_use]
    pub fn is_watched(&self) -> bool {
        self.watched
    }

    /// The driver rides on for some seconds, `before` metres before the line and `aside` metres
    /// from the middle of the road towards the officer. Returns their answer once it is clear.
    pub fn ride(&mut self, before: f32, aside: f32, speed: f32, seconds: f32) -> Option<Response> {
        if before > FORGOTTEN {
            *self = Self::default();
        }
        self.watched |= (0.0..=WATCHED).contains(&before) && aside.abs() <= OUT_OF_THE_WAY;
        if !self.watched {
            return None;
        }
        if before < -PAST {
            return Some(Response::Flee);
        }
        if speed.abs() > STOPPED || before > REACH {
            self.still = 0.0;
            return None;
        }
        self.still += seconds;
        let answer = if aside >= PULLED_OVER { Response::Negotiate } else { Response::Stop };
        (self.still >= ANSWER).then_some(answer)
    }
}

/// Resolves a checkpoint. For a corrupt officer, `fault` only matters when the driver is drunk: his
/// silence then costs twice as much. An impostor only wants the cash.
/// `escaped` only matters when fleeing a corrupt officer.
#[must_use]
pub fn resolve(
    officer: Officer,
    response: Response,
    fault: Option<Fault>,
    escaped: bool,
    tariffs: &CheckpointTariffs,
) -> Outcome {
    let cost = |paid, delay| Outcome { paid, delay, ..Outcome::default() };
    let is_drunk = fault == Some(Fault::Drunk);
    let fine = if is_drunk { tariffs.drunk_fine } else { tariffs.fine };
    let gombo = if is_drunk { tariffs.gombo * 2 } else { tariffs.gombo };
    match (officer, response) {
        (Officer::Honest, Response::Stop) => match fault {
            None => cost(0, 5),
            Some(Fault::Crowd(too_many)) => cost(tariffs.crowd_fine * too_many as i64, 20),
            Some(Fault::Light) => cost(tariffs.light_fine, 20),
            Some(Fault::Papers) => cost(fine, 20),
            // He waits until he can stand straight.
            Some(Fault::Drunk) => cost(fine, 90),
        },
        (Officer::Honest, Response::Negotiate) => cost(fine * 2, 30),
        (Officer::Honest, Response::Flee) => cost(fine * 3, 40),
        (Officer::Corrupt, Response::Stop) => cost(gombo, 150),
        (Officer::Corrupt, Response::Negotiate) => cost(gombo, 10),
        (Officer::Corrupt, Response::Flee) if escaped => Outcome::default(),
        (Officer::Corrupt, Response::Flee) => cost(gombo * 3, 40),
        (Officer::Impostor, Response::Flee) => Outcome::default(),
        (Officer::Impostor, Response::Stop | Response::Negotiate) => {
            Outcome { delay: 15, robbed: true, ..Outcome::default() }
        }
    }
}

/// What it costs to turn off before the check and go around it: nothing but time, and a bad road.
#[must_use]
pub fn go_around(tariffs: &Durations) -> Outcome {
    Outcome { delay: tariffs.detour, ..Outcome::default() }
}

#[cfg(test)]
mod tests;
