//! The ears of someone, and how long a noise stays on their mind.
//!
//! The louder a noise is where they are, the longer they react. Animals get used to horns and
//! engines, and everyone to dogs that bark far away. Nobody gets used to a crash.

use super::{FARTHEST, Hearer, Reaction, SOUND, Source, heard};
use crate::chase::Place;

/// How long they look, grumble, start, want to see and flee, at least, in seconds.
const LASTS: [f32; 5] = [1.6, 2.2, 2.6, 10.0, 5.0];
/// How much longer for each decibel over the least that makes them do so, and at most, in seconds.
const LONGER: f32 = 0.12;
const LONGEST: f32 = 3.0;
/// A voice from nearer than this is their own, in metres.
const OWN_VOICE: f32 = 0.5;
/// How long someone who walks stands still when they start, in seconds.
const FREEZES: f32 = 0.7;
/// How much faster than they walk someone runs from a noise.
const RUNS: f32 = 2.2;
/// Share of their pace at which they go on while they want to see what happened.
const LINGERS: f32 = 0.3;
/// How long anyone needs to react, at least and at most, in seconds.
const REACTS: (f32, f32) = (0.12, 0.38);
/// How much weaker the next horn seems, how much they all may, and how fast this goes away each
/// second.
const USED_TO: f32 = 4.0;
const MOST_USED_TO: f32 = 16.0;
const FORGETS: f32 = 0.5;

/// A noise that someone reacts to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Alert {
    /// What they do.
    pub reaction: Reaction,
    /// What they heard.
    pub source: Source,
    /// Where it was.
    pub at: Place,
    /// How long they still do it, in seconds.
    pub left: f32,
    /// How long they have done it. Negative until they react.
    pub since: f32,
}

/// The ears of someone, and what they heard last.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ears {
    hearer: Hearer,
    /// From 0 to 1: how slowly they react. Two people never turn at the same moment.
    pub(super) slow: f32,
    pub(super) alert: Option<Alert>,
    used_to: f32,
}

impl Ears {
    /// Whoever has another `number` reacts at another moment.
    #[must_use]
    pub fn new(hearer: Hearer, number: u64) -> Self {
        Self { hearer, slow: fastrand::Rng::with_seed(number).f32(), alert: None, used_to: 0.0 }
    }

    /// Whose ears they are.
    #[must_use]
    pub fn hearer(&self) -> Hearer {
        self.hearer
    }

    /// What they react to now.
    #[must_use]
    pub fn alert(&self) -> Option<Alert> {
        self.alert.filter(|alert| alert.since >= 0.0)
    }

    /// What they start to react to in this step, of so many `seconds`.
    #[must_use]
    pub fn begins(&self, seconds: f32) -> Option<Alert> {
        self.alert().filter(|alert| alert.since < seconds)
    }

    /// How fast someone who walks goes on, as a share of their pace: they stand still when they
    /// start, run when they flee, and linger when they want to see.
    #[must_use]
    pub fn pace(&self) -> f32 {
        match self.alert() {
            Some(Alert { reaction: Reaction::Flees, .. }) => RUNS,
            Some(Alert { reaction: Reaction::Starts | Reaction::Comes, since, .. })
                if since < FREEZES =>
            {
                0.0
            }
            Some(Alert { reaction: Reaction::Comes, .. }) => LINGERS,
            _ => 1.0,
        }
    }

    /// Hears a noise of this loudness from `distance` metres. A weaker one never takes their mind
    /// off a stronger one.
    pub fn hear(&mut self, noise: (Source, f32), at: Place, distance: f32, background: f32) {
        let (source, loudness) = noise;
        // Nobody starts at their own voice.
        let is_own = matches!(source, Source::Bark | Source::Call) && distance < OWN_VOICE;
        if distance > FARTHEST || is_own {
            return;
        }
        let is_habit = self.hearer.gets_used_to(source);
        let habit = if is_habit { self.used_to } else { 0.0 };
        let loud = heard(loudness, distance) - habit;
        let Some((reaction, over)) = self.hearer.reacts(source, loud, background) else { return };
        if is_habit {
            self.used_to = (self.used_to + USED_TO).min(MOST_USED_TO);
        }
        if self.alert.is_some_and(|now| now.reaction > reaction) {
            return;
        }
        let left = LASTS[reaction as usize] + (LONGER * over).min(LONGEST);
        let waits = distance / SOUND + REACTS.0 + (REACTS.1 - REACTS.0) * self.slow;
        // Someone who already starts does not start again: they only go on for longer.
        let since = match self.alert {
            Some(now) if now.reaction == reaction && now.since >= 0.0 => now.since,
            _ => -waits,
        };
        self.alert = Some(Alert { reaction, source, at, left, since });
    }

    /// A blow from here takes everything else off their mind: they run away for so many `seconds`,
    /// from the next step on.
    pub fn is_struck(&mut self, at: Place, seconds: f32) {
        self.alert = Some(Alert {
            reaction: Reaction::Flees,
            source: Source::Crash,
            at,
            left: seconds,
            since: -f32::EPSILON,
        });
    }

    /// Lets some time pass.
    pub fn step(&mut self, seconds: f32) {
        self.used_to = (self.used_to - FORGETS * seconds).max(0.0);
        let Some(alert) = &mut self.alert else { return };
        if alert.since < 0.0 {
            // The first step of a reaction starts at 0, so that nobody misses it.
            alert.since = if alert.since + seconds >= 0.0 { 0.0 } else { alert.since + seconds };
            return;
        }
        alert.since += seconds;
        alert.left -= seconds;
        if alert.left <= 0.0 {
            self.alert = None;
        }
    }
}
