//! What someone does when they hear a noise.
//!
//! The louder it is where they are, the stronger the reaction and the longer it lasts. Everyone gets
//! used to horns and to dogs, and nobody to a crash.

use super::{FARTHEST, SOUND, Source, heard};
use crate::chase::Place;

/// A noise must be this much louder than the street before anyone looks.
const OVER_THE_STREET: f32 = 8.0;
/// Nobody turns their head for less than this.
const LEAST: f32 = 58.0;
/// How long they look, start and flee, at least, in seconds.
const LASTS: [f32; 3] = [1.6, 2.6, 5.0];
/// How much longer for each decibel over the least that makes them do so, and at most, in seconds.
const LONGER: f32 = 0.12;
const LONGEST: f32 = 3.0;
/// A bark from nearer than this is that of the dog itself, in metres.
const OWN_VOICE: f32 = 0.5;
/// How long someone who walks stands still when they start, in seconds.
const FREEZES: f32 = 0.7;
/// How much faster than they walk someone runs from a noise.
const RUNS: f32 = 2.2;
/// How long anyone needs to react, at least and at most, in seconds.
const REACTS: (f32, f32) = (0.12, 0.38);
/// How much weaker the next horn seems, how much they all may, and how fast this goes away each
/// second.
const USED_TO: f32 = 4.0;
const MOST_USED_TO: f32 = 16.0;
const FORGETS: f32 = 0.5;

/// Someone who hears.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hearer {
    /// Someone on foot.
    Person,
    /// A child or a pupil.
    Child,
    /// Someone who rides or drives.
    Driver,
    /// A dog.
    Dog,
    /// A goat.
    Goat,
    /// A zebu.
    Zebu,
    /// A hen, a chick or a duck.
    Fowl,
    /// A cat.
    Cat,
    /// A white egret: the shyest of all.
    Egret,
    /// A donkey.
    Donkey,
    /// A camel.
    Camel,
    /// A pig.
    Pig,
}

/// What someone does, from the weakest to the strongest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reaction {
    /// They look where it comes from.
    Looks,
    /// They start, and stop what they do.
    Starts,
    /// They get away from it.
    Flees,
}

impl Hearer {
    /// Everyone.
    pub const ALL: [Self; 12] = [
        Self::Person,
        Self::Child,
        Self::Driver,
        Self::Dog,
        Self::Goat,
        Self::Zebu,
        Self::Fowl,
        Self::Cat,
        Self::Egret,
        Self::Donkey,
        Self::Camel,
        Self::Pig,
    ];

    /// How loud a noise must be to make them start, and to make them flee.
    fn bears(self) -> (f32, f32) {
        match self {
            Self::Person => (84.0, 104.0),
            Self::Child => (82.0, 98.0),
            Self::Driver => (90.0, 106.0),
            Self::Dog => (84.0, 100.0),
            Self::Goat => (80.0, 92.0),
            Self::Zebu => (86.0, 98.0),
            Self::Fowl => (76.0, 86.0),
            Self::Cat => (76.0, 84.0),
            Self::Egret => (72.0, 80.0),
            Self::Donkey => (84.0, 96.0),
            Self::Camel => (88.0, 102.0),
            Self::Pig => (82.0, 92.0),
        }
    }

    fn is_animal(self) -> bool {
        !matches!(self, Self::Person | Self::Child | Self::Driver)
    }

    /// How much weaker a noise seems to those who hear it all day.
    fn shrugs_off(self, source: Source) -> f32 {
        match source {
            // Riders answer a horn in their own way: `traffic` tells how.
            Source::Horn if self == Self::Driver => f32::INFINITY,
            Source::Horn if self.is_animal() => 4.0,
            Source::Horn => 10.0,
            // The dogs of a street talk to each other all night.
            Source::Bark if self == Self::Dog => 6.0,
            Source::Bark => 14.0,
            Source::Shout if self.is_animal() => 6.0,
            Source::Crash | Source::Skid | Source::Shout => 0.0,
        }
    }

    /// What they do about a noise that is this loud where they are.
    fn reacts(self, loud: f32, background: f32) -> Option<(Reaction, f32)> {
        let looks = (background + OVER_THE_STREET).max(LEAST);
        let (starts, flees) = self.bears();
        [(Reaction::Flees, flees), (Reaction::Starts, starts), (Reaction::Looks, looks)]
            .into_iter()
            .find(|&(_, least)| loud >= least)
            .map(|(reaction, least)| (reaction, loud - least))
    }
}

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
    /// start, and run when they flee.
    #[must_use]
    pub fn pace(&self) -> f32 {
        match self.alert() {
            Some(Alert { reaction: Reaction::Flees, .. }) => RUNS,
            Some(Alert { reaction: Reaction::Starts, since, .. }) if since < FREEZES => 0.0,
            _ => 1.0,
        }
    }

    /// Hears a noise of this loudness from `distance` metres. A weaker one never takes their mind
    /// off a stronger one.
    pub fn hear(&mut self, noise: (Source, f32), at: Place, distance: f32, background: f32) {
        let (source, loudness) = noise;
        // A dog does not start at its own voice.
        let is_own = source == Source::Bark && distance < OWN_VOICE;
        if distance > FARTHEST || is_own {
            return;
        }
        let is_habit = matches!(source, Source::Horn | Source::Bark);
        let habit = if is_habit { self.used_to } else { 0.0 };
        let loud = heard(loudness, distance) - self.hearer.shrugs_off(source) - habit;
        let Some((reaction, over)) = self.hearer.reacts(loud, background) else { return };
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
