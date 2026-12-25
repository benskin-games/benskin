//! How tired the driver is, and what a night gives back to him.
//!
//! He may work for more than a day and a night. Nothing stops him, but his hands follow later and
//! later. Someone who has been awake for 17 hours reacts like someone who has drunk two beers, and
//! after 24 hours it is worse than the limit of any country: Williamson and Feyer, 2000.
//!
//! Only one number is kept: for how long he had been awake at 7:00 this morning.

use crate::{night::Bed, reaction::Reaction};

/// Until then, nobody feels anything: a whole day of work, from 7:00 to 22:00. In hours awake.
const FEELS_IT: f32 = 15.0;
/// He is exhausted from then on: he started work at 7:00, and it is 5:00 again.
const EXHAUSTED: f32 = 22.0;
/// From here on it gets no worse, so that a bike can always be ridden.
const WORST: f32 = 36.0;
/// How late his hands are at the worst, in seconds, and what is left of their speed.
const LATEST: f32 = 0.35;
const SLOWEST: f32 = 0.55;
/// So many hours of sleep are a whole night.
const WHOLE_NIGHT: f32 = 7.0;
/// Nobody is kept awake longer than this in a saved game, in minutes: a week.
const LONGEST: u32 = 7 * 24 * 60;

/// How long the driver has been awake.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fatigue {
    /// In minutes. Bad sleep takes only a part of them away.
    minutes: u32,
}

/// How the driver feels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Feels {
    /// His hands follow at once.
    Fresh,
    /// His hands follow a little late.
    Tired,
    /// His eyes close by themselves.
    Exhausted,
}

impl Fatigue {
    /// The fatigue of someone who has been awake for so many minutes.
    #[must_use]
    pub fn of_minutes(minutes: u32) -> Self {
        Self { minutes: minutes.min(LONGEST) }
    }

    /// In minutes awake.
    #[must_use]
    pub fn minutes(self) -> u32 {
        self.minutes
    }

    fn hours(self) -> f32 {
        self.minutes as f32 / 60.0
    }

    /// The same driver, so many hours later, without any sleep.
    #[must_use]
    pub fn after(self, hours: f32) -> Self {
        Self::of_minutes(self.minutes.saturating_add((hours.max(0.0) * 60.0).round() as u32))
    }

    /// The same driver after so many hours of sleep in this bed.
    #[must_use]
    pub fn slept(self, bed: Bed, hours: f32) -> Self {
        let share = (hours / WHOLE_NIGHT).clamp(0.0, 1.0) * bed.rests();
        Self { minutes: (self.minutes as f32 * (1.0 - share)).round() as u32 }
    }

    /// How much of a whole day of work he has behind him, from 0 to 1. Nobody feels that yet.
    #[must_use]
    pub fn of_a_day(self) -> f32 {
        (self.hours() / FEELS_IT).min(1.0)
    }

    /// From 0 for a rested driver to 1 at the worst.
    #[must_use]
    pub fn share(self) -> f32 {
        ((self.hours() - FEELS_IT) / (WORST - FEELS_IT)).clamp(0.0, 1.0)
    }

    /// The same in one word.
    #[must_use]
    pub fn feels(self) -> Feels {
        match self.hours() {
            ..=FEELS_IT => Feels::Fresh,
            ..EXHAUSTED => Feels::Tired,
            _ => Feels::Exhausted,
        }
    }

    /// How his hands follow what he wants.
    #[must_use]
    pub fn reaction(self) -> Reaction {
        let share = self.share();
        Reaction::new(LATEST * share, 1.0 - (1.0 - SLOWEST) * share)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theft::{Company, Spot};

    /// From 7:00 to 22:00, and the night after it.
    const DAY: f32 = 15.0;
    const NIGHT: f32 = 9.0;
    const STREET: Bed = Bed::Street(Spot { lit: true, company: Company::Trader });

    /// How he feels in the evenings of so many days, with the same bed every night.
    fn evenings(bed: Bed, days: usize) -> Vec<Fatigue> {
        let mut morning = Fatigue::default();
        let mut day = || {
            let evening = morning.after(DAY);
            morning = evening.slept(bed, NIGHT);
            evening
        };
        (0..days).map(|_| day()).collect()
    }

    #[test]
    fn who_sleeps_in_a_safe_place_is_as_fresh_as_on_the_first_day() {
        for bed in [Bed::Home, Bed::Room] {
            for evening in evenings(bed, 10) {
                assert_eq!((evening.feels(), evening.reaction()), (Feels::Fresh, Reaction::SHARP));
            }
        }
    }

    #[test]
    fn who_sleeps_beside_the_bike_is_tired_the_next_evening() {
        for bed in [Bed::Guarded, STREET] {
            let evenings = evenings(bed, 10);
            assert_eq!(evenings[0].feels(), Feels::Fresh);
            assert!(evenings[1..].iter().all(|it| it.feels() > Feels::Fresh), "{bed:?}");
        }
        let last = |bed| evenings(bed, 10)[9];
        // With a guard he dares to close both eyes.
        assert!(last(Bed::Guarded) < last(STREET));
        assert_eq!(last(Bed::Guarded).feels(), Feels::Tired);
        assert_eq!(last(STREET).feels(), Feels::Exhausted);
    }

    #[test]
    fn the_longer_he_works_the_slower_his_hands_follow_and_the_bike_stays_rideable() {
        let after = |hours| Fatigue::default().after(hours).reaction();
        for hour in 15..60u8 {
            let (now, next) = (after(f32::from(hour)), after(f32::from(hour) + 1.0));
            assert!(next.late() >= now.late() && next.hands() <= now.hands());
            assert!(next.late() <= LATEST && next.hands() >= SLOWEST);
        }
        assert!(after(24.0).late() > 0.1, "a day and a night must be felt");
        assert_eq!(after(48.0), after(72.0));
    }

    #[test]
    fn a_short_night_gives_only_a_part_back() {
        let late = Fatigue::default().after(22.0);
        let [two, seven] = [2.0, 7.0].map(|hours| late.slept(Bed::Home, hours));
        assert!(Fatigue::default() < two && two < late);
        assert_eq!(seven, Fatigue::default());
    }

    #[test]
    fn no_saved_number_is_too_large() {
        let most = Fatigue::of_minutes(u32::MAX);
        assert_eq!(most.after(1_000.0), most);
        assert_eq!(most.share(), 1.0);
    }
}
