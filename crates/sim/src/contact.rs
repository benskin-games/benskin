//! What a touch between two bikes does to each of them. Nobody is ever hurt.

use crate::riding::TOP_SPEED;

/// Share of the speed between two bikes that each one loses in a touch.
const TOUCH_SHOCK: f32 = 0.15;
/// Strongest turn of the handlebars in a wobble, between 0 and 1.
const WOBBLE: f32 = 0.6;
/// How fast a wobble swings, in radians per second: a little over one swing each second.
const SWING: f32 = 8.0;
/// How fast a wobble dies away, per second.
const CALM: f32 = 2.5;
/// A wobble smaller than this is over.
const OVER: f32 = 0.01;

/// Forward speed that a bike loses in a touch, in metres per second, with the same sign as
/// `speed`. `closing` is the speed between the two bikes. The touch never throws a bike backwards.
#[must_use]
pub fn touch_shock(speed: f32, closing: f32) -> f32 {
    (TOUCH_SHOCK * closing.abs()).min(speed.abs()).copysign(speed)
}

/// Handlebars that swing from side to side after a touch, until the rider is steady again.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Wobble {
    turn: f32,
    rate: f32,
}

impl Wobble {
    /// A touch at the speed `closing` between two bikes. It first turns the handlebars to the
    /// left when `to_the_left` is true.
    #[must_use]
    pub fn after_a_touch(closing: f32, to_the_left: bool) -> Self {
        let strength = (closing.abs() / TOP_SPEED).clamp(0.2, 1.0);
        let side = if to_the_left { 1.0 } else { -1.0 };
        Self { turn: 0.0, rate: side * strength * WOBBLE * SWING }
    }

    /// How far the wobble turns the handlebars, with left positive.
    #[must_use]
    pub fn turn(&self) -> f32 {
        self.turn
    }

    /// Whether the rider holds the bike steady.
    #[must_use]
    pub fn is_over(&self) -> bool {
        *self == Self::default()
    }

    /// The same wobble a moment later.
    #[must_use]
    pub fn later(self, seconds: f32) -> Self {
        let rate = self.rate - (SWING * SWING * self.turn + 2.0 * CALM * self.rate) * seconds;
        let turn = self.turn + rate * seconds;
        if turn.abs() < OVER && rate.abs() < OVER * SWING {
            return Self::default();
        }
        Self { turn, rate }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::comfort::{Comfort, Mood};

    const STEP: f32 = 1.0 / 64.0;
    /// The speed of an ordinary rider from the front.
    const OTHER: f32 = 9.1;
    const CAREFUL: f32 = 4.2;

    fn mood_after(touches: u8, speed: f32) -> Mood {
        let mut client = Comfort::default();
        (0..touches).for_each(|_| client.jolt(touch_shock(speed, speed + OTHER)));
        client.mood()
    }

    fn swings(closing: f32, to_the_left: bool) -> Vec<f32> {
        let mut wobble = Wobble::after_a_touch(closing, to_the_left);
        let mut turns = Vec::new();
        while !wobble.is_over() && turns.len() < 1_000 {
            wobble = wobble.later(STEP);
            turns.push(wobble.turn());
        }
        turns
    }

    #[test]
    fn a_touch_at_full_speed_worries_the_client() {
        assert_eq!(mood_after(1, TOP_SPEED), Mood::Worried);
    }

    #[test]
    fn two_touches_at_full_speed_lose_the_client() {
        assert_eq!(mood_after(2, TOP_SPEED), Mood::WantsOff);
    }

    #[test]
    fn a_touch_taken_carefully_leaves_the_client_calm() {
        assert_eq!(mood_after(1, CAREFUL), Mood::Calm);
    }

    #[test]
    fn a_touch_never_throws_a_bike_backwards() {
        for speed in [0.0, 0.5, -0.5, 14.0, -4.0] {
            let left = speed - touch_shock(speed, 28.0);
            assert!(left * speed >= 0.0 && left.abs() <= speed.abs(), "{speed} becomes {left}");
        }
    }

    #[test]
    fn a_wobble_goes_to_both_sides_then_ends_within_three_seconds() {
        let turns = swings(TOP_SPEED, true);
        assert!(turns.iter().any(|&turn| turn > 0.1) && turns.iter().any(|&turn| turn < -0.1));
        assert!(turns.len() as f32 * STEP < 3.0, "{} s", turns.len() as f32 * STEP);
    }

    #[test]
    fn a_wobble_starts_on_the_side_it_is_pushed_to() {
        assert!(swings(5.0, true)[0] > 0.0 && swings(5.0, false)[0] < 0.0);
    }

    #[test]
    fn a_harder_touch_wobbles_more_but_never_past_full_lock() {
        let widest = |closing| swings(closing, true).into_iter().fold(0.0, f32::max);
        assert!(widest(3.0) < widest(10.0));
        assert!(widest(28.0) < 1.0);
    }

    #[test]
    fn a_steady_bike_stays_steady() {
        assert!(Wobble::default().later(STEP).is_over());
    }
}
