//! How much of his attention the driver still has. One bar shows it.
//!
//! The hours awake, alcohol and a long calm take it away. Each shock gives a part back at once: a bite,
//! a crash, tyres that slide, a shout. But the fright wears off, and it has cost strength. Only sleep
//! gives his attention back for nothing.
//!
//! The first part of the bar goes without a price, so that the player sees it coming.

use crate::{
    fatigue::Fatigue,
    noise::{Source, heard},
    reaction::Reaction,
};

/// What a whole day of work takes, from a rested morning to 22:00. Only after it his hands follow late.
const A_DAY: f32 = 0.4;
/// What the hardest shock gives back.
const FRIGHT_GIVES: f32 = 0.35;
/// How much of the delay of a tired driver it takes away. Fear makes nobody sober.
const FRIGHT_EASES: f32 = 0.5;
/// How long the hardest shock lasts, in seconds. It wears off evenly.
const FRIGHT_LASTS: f32 = 90.0;
/// The hardest shock tires him as much as so many hours awake.
const FRIGHT_COSTS: f32 = 0.67;
/// After so many seconds in a row without a shock, he is as dull as calm makes him.
const DULL_AFTER: f32 = 240.0;
/// Calm then makes him as tired as so many more hours awake, until something happens.
const CALM_COSTS: f32 = 2.0;
/// A noise shocks him from the first loudness on, where he is, and most at the second. In decibels.
const LOUD: (f32, f32) = (78.0, 118.0);
/// An animal that bites.
pub const BITE: f32 = 1.0;

/// How hard a noise shocks someone who hears it from `distance` metres, from 0 to 1. He knows his own
/// horn and engine, and splashes and calls are a part of the street.
#[must_use]
pub fn shock_of(source: Source, loudness: f32, distance: f32) -> f32 {
    let share = match source {
        Source::Horn | Source::Engine | Source::Splash | Source::Call => 0.0,
        // Most of them are his own.
        Source::Skid => 0.5,
        _ => 1.0,
    };
    share * ((heard(loudness, distance) - LOUD.0) / (LOUD.1 - LOUD.0)).clamp(0.0, 1.0)
}

/// What the last minutes did to him.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mood {
    /// What is left of a shock, from 0 to 1.
    fright: f32,
    /// How dull the calm has made him, from 0 to 1.
    dull: f32,
}

impl Mood {
    /// Something shocks him this hard, from 0 to 1. Returns for how many hours it tires him. Another
    /// shock counts only as far as it is harder than what is left of the last one.
    pub fn shock(&mut self, hard: f32) -> f32 {
        let hard = hard.clamp(0.0, 1.0);
        let more = (hard - self.fright).max(0.0);
        self.fright += more;
        self.dull *= 1.0 - hard;
        FRIGHT_COSTS * more
    }

    /// Some seconds pass, and nothing happens.
    pub fn pass(&mut self, seconds: f32) {
        if self.fright > 0.0 {
            self.fright = (self.fright - seconds / FRIGHT_LASTS).max(0.0);
        } else {
            self.dull = (self.dull + seconds / DULL_AFTER).min(1.0);
        }
    }

    /// Whether a shock keeps his eyes open.
    #[must_use]
    pub fn is_frightened(self) -> bool {
        self.fright > 0.0
    }

    /// How tired he feels.
    #[must_use]
    pub fn feels(self, fatigue: Fatigue) -> Fatigue {
        fatigue.after(CALM_COSTS * self.dull)
    }

    /// How a driver reacts who is this tired.
    #[must_use]
    pub fn reaction(self, fatigue: Fatigue) -> Reaction {
        let tired = self.feels(fatigue).reaction();
        let left = 1.0 - FRIGHT_EASES * self.fright;
        Reaction::new(tired.late() * left, 1.0 - (1.0 - tired.hands()) * left)
    }

    /// What is left of his attention, from 0 to 1.
    #[must_use]
    pub fn focus(self, fatigue: Fatigue, drunk: Reaction) -> f32 {
        let fatigue = self.feels(fatigue);
        let awake = A_DAY * fatigue.of_a_day() + (1.0 - A_DAY) * fatigue.share();
        (1.0 - awake - drunk.loss() + FRIGHT_GIVES * self.fright).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        night::Bed,
        noise::{BARK, HORN, SHOUT},
    };

    const SOBER: Reaction = Reaction::SHARP;

    fn awake(hours: f32) -> Fatigue {
        Fatigue::default().after(hours)
    }

    fn calm(hours: f32) -> f32 {
        Mood::default().focus(awake(hours), SOBER)
    }

    #[test]
    fn it_falls_every_hour_and_sleep_fills_it_again() {
        assert_eq!(calm(0.0), 1.0);
        for hour in 0..36u8 {
            assert!(calm(f32::from(hour) + 1.0) < calm(f32::from(hour)), "after {hour} hours");
        }
        assert!(calm(36.0) < 0.01);
        let night = awake(20.0).slept(Bed::Room, 9.0);
        assert_eq!(Mood::default().focus(night, SOBER), 1.0);
    }

    #[test]
    fn a_drink_lowers_it_at_any_hour() {
        let beer = Reaction::new(0.1, 0.9);
        for hours in [0.0, 8.0, 20.0] {
            assert!(Mood::default().focus(awake(hours), beer) < calm(hours));
        }
    }

    #[test]
    fn a_shock_raises_it_at_once_and_costs_strength_afterwards() {
        let (mut mood, tired) = (Mood::default(), awake(24.0));
        let after = tired.after(mood.shock(BITE));
        assert!(mood.focus(after, SOBER) > calm(24.0) + 0.25);
        assert!(mood.reaction(after).late() < tired.reaction().late());
        assert!(mood.reaction(after).late() > 0.0, "he is still tired");
        mood.pass(FRIGHT_LASTS);
        assert!(!mood.is_frightened());
        assert!(mood.focus(after, SOBER) < calm(24.0));
    }

    #[test]
    fn shocks_in_a_row_do_not_add_up_and_never_go_over_the_top() {
        let mut mood = Mood::default();
        assert!(mood.shock(0.5) > 0.0);
        assert_eq!((mood.shock(0.5), mood.shock(0.2)), (0.0, 0.0));
        assert!(mood.shock(1.0) > 0.0);
        assert_eq!(mood.focus(Fatigue::default(), SOBER), 1.0);
        assert_eq!(mood.reaction(Fatigue::default()), Reaction::SHARP);
    }

    #[test]
    fn calm_lowers_it_slowly_until_something_happens() {
        let mut mood = Mood::default();
        mood.pass(DULL_AFTER / 2.0);
        let half = mood.focus(awake(10.0), SOBER);
        mood.pass(DULL_AFTER * 5.0);
        let dull = mood.focus(awake(10.0), SOBER);
        assert!(calm(10.0) > half && half > dull && dull > calm(13.0));
        mood.shock(BITE);
        assert!(mood.focus(awake(10.0), SOBER) > calm(10.0));
    }

    #[test]
    fn a_noise_shocks_only_when_it_is_near_and_means_something() {
        assert!(shock_of(Source::Shout, SHOUT, 1.0) > 0.3);
        assert!(shock_of(Source::Bark, BARK, 1.0) > shock_of(Source::Bark, BARK, 5.0));
        assert_eq!(shock_of(Source::Bark, BARK, 40.0), 0.0);
        assert_eq!(shock_of(Source::Horn, HORN.1, 1.0), 0.0);
        assert_eq!(shock_of(Source::Crash, 125.0, 1.0), 1.0);
    }
}
