//! The gears of the player's bike. It shifts by itself and the engine is heard doing it, unless the
//! player wants to shift: then each [`Gear`] has an end, and pulls badly when the bike is too slow for
//! it. There is no clutch, and the engine never stops.

use crate::{
    riding::{Handling, TOP_SPEED},
    turbo,
};

/// The speed at which each gear ends, in metres per second. The first one is the pace of a town, where
/// nobody hears a shift: the bike hardly stays there.
const ENDS: [f32; 4] = [TOP_SPEED, 21.0, 30.0, turbo::TOP_SPEED];
/// How fast the engine still turns just after a shift, as a share of its turns before it.
const AFTER_A_SHIFT: f32 = 0.78;
/// How much faster it turns at the very end of the last gear.
const LAST_PUSH: f32 = 0.2;

/// The speed at which each gear of a player who shifts ends, in metres per second: 25, 47, 72 and
/// 104 km/h. Only the engine and the air end the last one.
const CHOSEN_ENDS: [f32; 5] = [7.0, 13.0, 20.0, 29.0, turbo::TOP_SPEED];
/// A gear pulls well from this share of the end of the gear below it.
const PULLS_FROM: f32 = 0.6;
/// Share of its usual pull that the engine has in a gear far too high for the speed.
const TOO_HIGH: f32 = 0.25;
/// The same in a gear that fits: who shifts well gains speed faster than the bike does by itself.
const FITS: f32 = 1.2;
/// The engine calls for the next gear from these turns on.
const CALLS: f32 = 0.9;
/// A bike this slow stands still, in metres per second.
const STANDS: f32 = 0.5;

/// The gear of a player who shifts, from the first one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gear(usize);

impl Gear {
    const LAST: usize = CHOSEN_ENDS.len() - 1;

    /// Its number, from 1.
    #[must_use]
    pub fn number(self) -> usize {
        self.0 + 1
    }

    /// The next one, if there is one.
    #[must_use]
    pub fn up(self) -> Self {
        Self((self.0 + 1).min(Self::LAST))
    }

    /// The one before, if there is one.
    #[must_use]
    pub fn down(self) -> Self {
        Self(self.0.saturating_sub(1))
    }

    /// The gear a moment later: a bike that stops goes back to the first one by itself.
    #[must_use]
    pub fn later(self, speed: f32, throttle: f32) -> Self {
        if speed.abs() < STANDS && throttle <= 0.0 { Self::default() } else { self }
    }

    /// How fast the engine turns in this gear: 0 at rest, and 1 where the gear ends.
    #[must_use]
    pub fn turns(self, speed: f32) -> f32 {
        (speed.abs() / CHOSEN_ENDS[self.0]).min(1.0 + LAST_PUSH)
    }

    /// Whether the player gains speed by shifting up now.
    #[must_use]
    pub fn calls_for_the_next(self, speed: f32) -> bool {
        self.0 < Self::LAST && self.turns(speed) >= CALLS
    }

    /// Share of its usual pull that the engine has in this gear.
    fn pull(self, speed: f32) -> f32 {
        // The last gear pulls no harder than usual, so nobody gets a faster bike by shifting.
        let best = if self.0 == Self::LAST { 1.0 } else { FITS };
        let Some(below) = self.0.checked_sub(1) else { return best };
        let enough = (speed.abs() / (PULLS_FROM * CHOSEN_ENDS[below])).min(1.0);
        TOO_HIGH + (best - TOO_HIGH) * enough
    }
}

impl Handling {
    /// The same bike at this speed, in the gear that the player chose. A bike that is too fast for it
    /// slows down on its engine. Comes before [`Handling::uphill`], like every change of the engine.
    #[must_use]
    pub fn in_gear(self, gear: Gear, speed: f32) -> Self {
        Self { gear_ends: CHOSEN_ENDS[gear.0], ..self.with_pickup(gear.pull(speed)) }
    }
}

/// How fast the engine turns at this speed: 0 at rest, and 1 where a gear ends. Only a turbo turns it
/// faster.
#[must_use]
pub fn turns(speed: f32) -> f32 {
    let speed = speed.abs();
    let gear = ENDS.iter().position(|&end| speed <= end).unwrap_or(ENDS.len() - 1);
    if gear == 0 {
        return speed / ENDS[0];
    }
    let through = (speed - ENDS[gear - 1]) / (ENDS[gear] - ENDS[gear - 1]);
    let end = if gear == ENDS.len() - 1 { 1.0 + LAST_PUSH } else { 1.0 };
    AFTER_A_SHIFT + (end - AFTER_A_SHIFT) * through.min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::riding::RUBS;

    #[test]
    fn the_engine_turns_slower_after_each_shift_and_faster_within_a_gear() {
        for end in &ENDS[..ENDS.len() - 1] {
            assert!(turns(end + 0.1) < 0.85 * turns(*end), "no shift at {end} m/s");
            assert!(turns(end + 3.0) > turns(end + 0.1), "at {end} m/s");
        }
    }

    #[test]
    fn it_never_turns_much_faster_than_a_gear_allows() {
        let most = (0..600).map(|tenths| turns(f32::from(tenths as u16) / 10.0));
        assert!(most.fold(0.0, f32::max) <= 1.0 + LAST_PUSH);
    }

    const STEP: f32 = 1.0 / 64.0;

    /// The speed after this many seconds of open throttle, when `shift` picks each gear.
    fn ride(seconds: u16, shift: impl Fn(Gear, f32) -> Gear) -> f32 {
        let steps = 0..seconds * 64;
        let (speed, _) = steps.fold((0.0, Gear::default()), |(speed, gear), _| {
            let gear = shift(gear, speed);
            (on_a_road(Handling::PLAYER.in_gear(gear, speed), speed), gear)
        });
        speed
    }

    /// The next speed with an open throttle, on a road that rubs as the physics does.
    fn on_a_road(bike: Handling, speed: f32) -> f32 {
        (bike.next_speed(speed, 1.0, STEP) - RUBS * 9.81 * STEP).max(0.0)
    }

    fn in_time(gear: Gear, speed: f32) -> Gear {
        if gear.calls_for_the_next(speed) { gear.up() } else { gear }
    }

    fn by_itself(seconds: u16) -> f32 {
        (0..seconds * 64).fold(0.0, |speed, _| on_a_road(Handling::PLAYER, speed))
    }

    #[test]
    fn who_shifts_in_time_gains_speed_faster_than_a_bike_that_shifts_by_itself() {
        assert!(ride(8, in_time) > 1.05 * by_itself(8), "{} {}", ride(8, in_time), by_itself(8));
    }

    #[test]
    fn nobody_ends_up_faster_by_shifting() {
        assert!((ride(180, in_time) - by_itself(180)).abs() < 0.5);
    }

    #[test]
    fn who_never_shifts_stays_at_the_end_of_the_first_gear() {
        assert!((ride(20, |gear, _| gear) - CHOSEN_ENDS[0]).abs() < 0.2);
    }

    #[test]
    fn a_bike_starts_badly_in_a_high_gear_but_it_starts() {
        let last = Gear(Gear::LAST);
        let slow = ride(3, |_, _| last);
        assert!(slow > 0.5 && slow < 0.5 * ride(3, in_time), "{slow}");
    }

    #[test]
    fn a_lower_gear_slows_a_fast_bike_more_gently_than_the_brakes() {
        let bike = Handling::PLAYER.in_gear(Gear(1), 25.0);
        let next = bike.next_speed(25.0, 1.0, STEP);
        assert!(next < 25.0 && next > bike.next_speed(25.0, -1.0, STEP));
    }

    #[test]
    fn a_little_throttle_asks_for_the_same_speed_in_any_gear() {
        let slowly = |gear| {
            let bike = |speed| Handling::PLAYER.in_gear(gear, speed);
            (0..1_280).fold(0.0, |speed, _| bike(speed).next_speed(speed, 0.36, STEP))
        };
        assert!((slowly(Gear(0)) - slowly(Gear(2))).abs() < 0.1);
    }

    #[test]
    fn a_bike_that_stops_goes_back_to_the_first_gear() {
        assert_eq!(Gear(3).later(0.0, 0.0), Gear::default());
        assert_eq!(Gear(3).later(0.0, 1.0), Gear(3), "it starts in the gear that the player holds");
        assert_eq!(Gear(3).later(9.0, 0.0), Gear(3));
    }

    #[test]
    fn there_is_nothing_below_the_first_gear_and_above_the_last_one() {
        assert_eq!(Gear::default().down().number(), 1);
        assert_eq!((0..9).fold(Gear::default(), |gear, _| gear.up()).number(), CHOSEN_ENDS.len());
    }
}
