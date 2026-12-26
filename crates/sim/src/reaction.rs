//! How quickly the driver answers what he sees. A tired or a drunk driver answers late, and his
//! hands are slow. Nothing makes him faster than [`Reaction::SHARP`].

use std::collections::VecDeque;

/// The bike never answers later than this, in seconds: the player must still be able to ride.
pub const LATEST: f32 = 0.5;
/// His hands always keep this share of their speed.
pub const SLOWEST: f32 = 0.35;

/// How a driver reacts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reaction {
    /// How long after the player the bike answers, in seconds: the handlebar, the throttle and the
    /// brake alike.
    late: f32,
    /// Share of the usual speed of his hands on the handlebar.
    hands: f32,
}

impl Default for Reaction {
    fn default() -> Self {
        Self::SHARP
    }
}

impl Reaction {
    /// A rested and sober driver.
    pub const SHARP: Self = Self { late: 0.0, hands: 1.0 };

    /// A driver who answers this many seconds late, with this share of the speed of his hands. The
    /// limits hold here, so no cause can make him faster than a sharp driver.
    #[must_use]
    pub fn new(late: f32, hands: f32) -> Self {
        Self { late: late.clamp(0.0, LATEST), hands: hands.clamp(SLOWEST, 1.0) }
    }

    /// Both at once: the delays add up, and the slower hands get slower still.
    #[must_use]
    pub fn and(self, other: Self) -> Self {
        Self::new(self.late + other.late, self.hands * other.hands)
    }

    /// How far it is from [`Self::SHARP`] to the worst: 0 is sharp, and 1 the worst.
    #[must_use]
    pub fn loss(self) -> f32 {
        (self.late / LATEST).max((1.0 - self.hands) / (1.0 - SLOWEST))
    }

    /// How long after the player the bike answers, in seconds.
    #[must_use]
    pub fn late(self) -> f32 {
        self.late
    }

    /// Share of the usual speed of his hands on the handlebar.
    #[must_use]
    pub fn hands(self) -> f32 {
        self.hands
    }
}

/// What the player asked, on its way to the bike.
#[derive(Debug, Clone, Default)]
pub struct Delay<T> {
    /// Each one with its age, in seconds. The oldest is in front.
    waiting: VecDeque<(f32, T)>,
    /// What the bike answers now.
    now: T,
}

impl<T: Copy> Delay<T> {
    /// The player asks this for some seconds. Returns what a driver who is this late does meanwhile.
    pub fn pass(&mut self, asked: T, late: f32, seconds: f32) -> T {
        for (age, _) in &mut self.waiting {
            *age += seconds;
        }
        self.waiting.push_back((0.0, asked));
        while let Some((_, asked)) = self.waiting.pop_front_if(|(age, _)| *age >= late) {
            self.now = asked;
        }
        self.now
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 64.0;

    /// How many steps a driver who is this late needs to answer.
    fn steps(late: f32) -> usize {
        let mut delay = Delay::default();
        delay.pass(false, late, STEP);
        (0..100).position(|_| delay.pass(true, late, STEP)).unwrap()
    }

    #[test]
    fn a_sharp_driver_answers_at_once() {
        assert_eq!(steps(Reaction::SHARP.late()), 0);
    }

    #[test]
    fn a_late_driver_answers_after_his_delay() {
        assert_eq!(steps(0.25), 16);
    }

    #[test]
    fn a_short_press_comes_late_and_is_as_short() {
        let mut delay = Delay::default();
        let answers = (0..40).filter(|step| delay.pass(*step < 5, 0.25, STEP)).count();
        assert_eq!(answers, 5);
    }

    #[test]
    fn a_driver_who_gets_sharp_again_answers_the_last_wish() {
        let mut delay = Delay::default();
        for step in 0..10 {
            delay.pass(step, 0.25, STEP);
        }
        assert_eq!(delay.pass(10, 0.0, STEP), 10);
    }

    #[test]
    fn two_causes_are_worse_than_one() {
        let (one, other) = (Reaction::new(0.1, 0.8), Reaction::new(0.2, 0.9));
        let both = one.and(other);
        assert!(both.late() > other.late() && both.hands() < one.hands());
        assert_eq!(one.and(Reaction::SHARP), one);
    }

    #[test]
    fn the_player_can_always_ride_and_nothing_helps() {
        let worst = Reaction::new(9.0, 0.0);
        assert_eq!(worst.and(worst), Reaction::new(LATEST, SLOWEST));
        assert_eq!(Reaction::new(-1.0, 2.0), Reaction::SHARP);
    }
}
