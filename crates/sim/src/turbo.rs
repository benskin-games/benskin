//! The turbo of the player's bike: a short burst above the usual top speed, then a wait.
//!
//! It costs no money. The price is the ride itself: a faster bike turns wider, brakes longer, hits
//! harder and shakes the client more.

use crate::riding;

/// How fast the bike goes with its turbo, in metres per second: 68 km/h, not 50.
pub const TOP_SPEED: f32 = 1.35 * riding::TOP_SPEED;
/// How much faster the bike gains speed with it, in metres per second squared. The ground rubs away
/// most of the usual push, so without this nobody would feel the turbo.
pub const PUSH: f32 = 4.0;
/// How long a full turbo lasts, in seconds.
pub const LASTS: f32 = 3.0;
/// How long an empty one takes to be full again, in seconds.
pub const FILLS: f32 = 9.0;
/// It starts again only from this charge, so that nobody rides on a turbo that stutters.
pub const STARTS_FROM: f32 = 1.0 / 3.0;

/// How much turbo is left, and whether it pushes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turbo {
    charge: f32,
    is_on: bool,
    /// It ran out, and the player still holds the button.
    ran_out: bool,
}

impl Default for Turbo {
    fn default() -> Self {
        Self { charge: 1.0, is_on: false, ran_out: false }
    }
}

impl Turbo {
    /// What is left, from 0 to 1.
    #[must_use]
    pub fn charge(self) -> f32 {
        self.charge
    }

    /// Whether it pushes the bike now.
    #[must_use]
    pub fn is_on(self) -> bool {
        self.is_on
    }

    /// Whether it would start if the player asked for it now.
    #[must_use]
    pub fn is_ready(self) -> bool {
        self.is_on || self.charge >= STARTS_FROM
    }

    /// The turbo a moment later. A player who empties it must let go before it starts again.
    #[must_use]
    pub fn later(self, asked: bool, seconds: f32) -> Self {
        let ran_out = self.ran_out && asked;
        if asked && !ran_out && self.is_ready() {
            let charge = (self.charge - seconds / LASTS).max(0.0);
            let empty = charge == 0.0;
            Self { charge, is_on: !empty, ran_out: empty }
        } else {
            let charge = (self.charge + seconds / FILLS).min(1.0);
            Self { charge, is_on: false, ran_out }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::riding::Handling;

    const STEP: f32 = 1.0 / 64.0;

    fn after(turbo: Turbo, asked: bool, seconds: f32) -> Turbo {
        (0..(seconds / STEP).round() as u32).fold(turbo, |turbo, _| turbo.later(asked, STEP))
    }

    #[test]
    fn a_full_turbo_pushes_for_three_seconds() {
        assert!(after(Turbo::default(), true, LASTS - 0.1).is_on());
        assert!(!after(Turbo::default(), true, LASTS + 0.1).is_on());
    }

    #[test]
    fn it_never_starts_again_while_the_player_holds_the_button() {
        let held = after(Turbo::default(), true, LASTS + 2.0 * FILLS);
        assert!(!held.is_on() && held.charge() == 1.0);
        assert!(held.later(false, STEP).later(true, STEP).is_on());
    }

    #[test]
    fn an_empty_turbo_waits_for_a_third_of_its_charge() {
        let empty = after(Turbo::default(), true, LASTS + 0.1);
        let tried = |waited| after(empty, false, waited).later(true, STEP).is_on();
        assert!(!tried(FILLS * STARTS_FROM - 0.3));
        assert!(tried(FILLS * STARTS_FROM + 0.1));
    }

    #[test]
    fn a_short_push_keeps_the_rest() {
        let used = after(Turbo::default(), true, LASTS / 2.0).later(false, STEP);
        assert!(!used.is_on() && (0.4..0.6).contains(&used.charge()), "{used:?}");
    }

    #[test]
    fn the_bike_goes_faster_with_it_and_glides_back_without_it() {
        let ride = |handling: Handling, from| {
            (0..64).fold(from, |speed, _| handling.next_speed(speed, 1.0, STEP))
        };
        let usual = Handling::PLAYER;
        assert!(ride(usual.with_turbo(), riding::TOP_SPEED) > 1.3 * riding::TOP_SPEED);
        let next = usual.next_speed(TOP_SPEED, 1.0, STEP);
        assert!(next < TOP_SPEED && next > TOP_SPEED - 0.1, "{next}");
    }

    #[test]
    fn it_never_makes_the_reverse_faster() {
        let back = |handling: Handling| handling.next_speed(-riding::TOP_SPEED, -1.0, 10.0);
        assert_eq!(back(Handling::PLAYER), back(Handling::PLAYER.with_turbo()));
    }
}
