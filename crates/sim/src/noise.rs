//! How loud a noise is, and who hears it. Free of any engine.
//!
//! Loudness is in decibels, one metre away. Twice as far, a noise is 6 decibels weaker. What someone
//! then does is in [`answers`]. The numbers and their sources are in `docs/reference/noise.md`.

use crate::{crash::Obstacle, shock};

mod answers;
mod ears;
mod who;

pub use answers::{Hearer, Reaction};
pub use ears::{Alert, Ears};

/// Nobody further away than this reacts to any noise, in metres.
pub const FARTHEST: f32 = 90.0;
/// How far a noise goes in a second, in metres.
const SOUND: f32 = 340.0;

/// Loudness of a crash of one kilogram that stops at one metre per second.
const FAINTEST: f32 = 65.0;
/// How much louder ten times the weight is, and ten times the speed.
const BY_WEIGHT: f32 = 10.0;
const BY_SPEED: f32 = 30.0;
/// A slower touch makes no noise that counts, in metres per second.
const SILENT_TOUCH: f32 = 0.5;

/// How loud a street is by itself: by day, at night, and in the rain.
const DAY: f32 = 62.0;
const NIGHT: f32 = 45.0;
const RAIN: f32 = 66.0;

/// What makes a noise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Someone presses a horn.
    Horn,
    /// Two things hit each other.
    Crash,
    /// Tyres slide on the road.
    Skid,
    /// A dog barks.
    Bark,
    /// Someone shouts with fright.
    Shout,
    /// Someone calls for help against a thief.
    Robbery,
    /// Someone calls a moto-taxi.
    Call,
    /// An engine roars out of nowhere.
    Engine,
    /// Glass or a part of a bike breaks.
    Breaks,
    /// A wheel goes fast through a puddle.
    Splash,
}

/// A quick press on a horn, and a long one.
pub const HORN: (f32, f32) = (104.0, 110.0);
/// A dog.
pub const BARK: f32 = 100.0;
/// Someone who shouts with fright.
pub const SHOUT: f32 = 94.0;
/// Someone who calls for help against a thief.
pub const ROBBERY: f32 = 100.0;
/// Someone who calls a moto-taxi.
pub const CALL: f32 = 88.0;
/// An engine that roars from idle to full.
pub const ENGINE: f32 = 92.0;
/// Glass or a part of a bike that breaks.
pub const BREAKS: f32 = 95.0;

/// Loudness of tyres that start to slide at this speed.
#[must_use]
pub fn skid(speed: f32) -> f32 {
    74.0 + 20.0 * speed.abs().max(1.0).log10()
}

/// Loudness of a wheel that goes through a puddle at this speed.
#[must_use]
pub fn splash(speed: f32) -> f32 {
    62.0 + 20.0 * speed.abs().max(1.0).log10()
}

/// Two things that hit each other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crash {
    /// What they are.
    pub things: [Obstacle; 2],
    /// How fast they came together, in metres per second. It holds the speed of both.
    pub closing: f32,
}

/// What a crash sounds like, from the weakest to the hardest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Blow {
    /// Paint against paint.
    Scrape,
    /// Something bends.
    Knock,
    /// Metal folds.
    Crunch,
    /// Everything breaks at once.
    Smash,
}

impl Crash {
    /// Loudness one metre away. The lighter of the two decides how much weight stops, and the speed
    /// counts three times as much as the weight.
    #[must_use]
    pub fn loudness(&self) -> f32 {
        let speed = self.closing.abs();
        if speed < SILENT_TOUCH {
            return 0.0;
        }
        let rings = self.things.map(rings).into_iter().sum::<f32>();
        FAINTEST + BY_WEIGHT * self.stops().log10() + BY_SPEED * speed.log10() + rings
    }

    /// What it sounds like.
    #[must_use]
    pub fn blow(&self) -> Blow {
        match self.loudness() {
            loud if loud < 98.0 => Blow::Scrape,
            loud if loud < 108.0 => Blow::Knock,
            loud if loud < 116.0 => Blow::Crunch,
            _ => Blow::Smash,
        }
    }

    /// How deep it sounds: 1 for a bike against a wall, less for something heavier, and more for
    /// something light.
    #[must_use]
    pub fn pitch(&self) -> f32 {
        let bike = shock::weight(Obstacle::Bike);
        (bike / self.stops()).powf(0.12).clamp(0.75, 1.3)
    }

    /// The weight that the crash stops, in kilograms.
    fn stops(&self) -> f32 {
        let [one, other] = self.things.map(|thing| 1.0 / shock::weight(thing));
        1.0 / (one + other).max(1e-4)
    }
}

/// How much louder or softer this thing makes a crash.
fn rings(thing: Obstacle) -> f32 {
    match thing {
        // A body of thin steel is a drum.
        Obstacle::Vehicle => 4.0,
        Obstacle::Bike | Obstacle::Wall => 0.0,
        // Its load rattles, but it is wood.
        Obstacle::Cart => -2.0,
        // Light, but the goods and the planks fly around.
        Obstacle::Wood => 4.0,
        Obstacle::Animal | Obstacle::Person | Obstacle::Cattle => -14.0,
        // Tyres.
        Obstacle::Road => -20.0,
    }
}

/// How loud the street is by itself. A noise that is weaker than this goes unheard.
#[must_use]
pub fn background(is_night: bool, rains: bool) -> f32 {
    let street = if is_night { NIGHT } else { DAY };
    if rains { street.max(RAIN) } else { street }
}

/// How loud a noise still is this far away, in metres.
#[must_use]
pub fn heard(loudness: f32, distance: f32) -> f32 {
    loudness - 20.0 * distance.max(1.0).log10()
}

#[cfg(test)]
mod tests;
