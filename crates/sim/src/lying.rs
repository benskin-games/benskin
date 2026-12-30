//! How long people and animals lie on the ground after a bike hit them.
//!
//! Nobody jumps up at once, and nobody is hurt. The driver and the other riders are the exception:
//! [`shock`](crate::shock) gets them back on their bikes sooner, or the ride would stop.

use crate::shock::Moment;

/// How long a person lies there after the slide, in seconds: at least, and how much longer at most.
const PERSON: (f32, f32) = (6.0, 4.0);
/// The same for an animal.
const ANIMAL: (f32, f32) = (4.0, 3.0);
/// How long they slide, in seconds.
const SLIDES: f32 = 1.1;

/// Someone who lies on the ground for a while.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lying {
    /// How long, after the slide, in seconds.
    stays: f32,
    is_animal: bool,
}

impl Lying {
    /// A person. A larger `chance`, from 0 to 1, keeps them on the ground longer.
    #[must_use]
    pub fn person(chance: f32) -> Self {
        Self { stays: PERSON.0 + PERSON.1 * chance.clamp(0.0, 1.0), is_animal: false }
    }

    /// The driver on foot. He gets up as soon as he can: the player waits for him.
    #[must_use]
    pub fn driver() -> Self {
        Self { stays: 0.0, is_animal: false }
    }

    /// An animal. A larger `chance`, from 0 to 1, keeps it on the ground longer.
    #[must_use]
    pub fn animal(chance: f32) -> Self {
        Self { stays: ANIMAL.0 + ANIMAL.1 * chance.clamp(0.0, 1.0), is_animal: true }
    }

    /// Share of the first speed with which they still slide, some `seconds` after the hit.
    #[must_use]
    pub fn slides(seconds: f32) -> f32 {
        (1.0 - seconds / SLIDES).clamp(0.0, 1.0)
    }

    /// The second of a fall without a pause that looks like this one: it stands still while they
    /// lie there. [`Moment`] knows what happens then.
    #[must_use]
    pub fn second(self, seconds: f32) -> f32 {
        let lands = Moment::Slides.ends();
        seconds.min(lands).max(seconds - self.stays)
    }

    /// Whether they lie still, and do not get up yet.
    #[must_use]
    pub fn is_still(self, seconds: f32) -> bool {
        (Moment::Slides.ends()..=Moment::Slides.ends() + self.stays).contains(&seconds)
    }

    /// How much an animal has got up again, from 0 to 1.
    #[must_use]
    pub fn gets_up(self, seconds: f32) -> f32 {
        Moment::Rises.share(self.second(seconds))
    }

    /// Whether they are on their feet again. A person also complains before that.
    #[must_use]
    pub fn is_over(self, seconds: f32) -> bool {
        let up = if self.is_animal { Moment::Rises.ends() } else { Moment::back_on_the_feet() };
        self.second(seconds) >= up
    }

    /// Gets up now, when something comes. Returns the new number of seconds since the hit.
    #[must_use]
    pub fn hurries(self, seconds: f32) -> f32 {
        if self.is_still(seconds) { Moment::Slides.ends() + self.stays } else { seconds }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_gets_up_at_once_and_everybody_gets_up() {
        for chance in [0.0, 0.5, 1.0] {
            for lying in [Lying::person(chance), Lying::animal(chance)] {
                assert!(!lying.is_over(5.0) && lying.is_still(4.0), "{lying:?}");
                assert!(lying.is_over(15.0), "{lying:?}");
            }
        }
    }

    #[test]
    fn the_fall_goes_on_where_it_stopped() {
        let lying = Lying::person(0.0);
        let mut before = 0.0;
        for step in 0..1_000 {
            let second = lying.second(step as f32 * 0.01);
            assert!((0.0..0.011).contains(&(second - before)), "{before} to {second}");
            before = second;
        }
    }

    #[test]
    fn whoever_hurries_gets_up_like_the_others() {
        let lying = Lying::animal(1.0);
        let now = lying.hurries(3.0);
        assert!(lying.gets_up(now) < 0.01 && !lying.is_over(now) && lying.is_over(now + 1.0));
        assert_eq!(lying.hurries(0.5), 0.5);
    }
}
