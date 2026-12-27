//! A bike in the air, and a driver who stands on the footrests. The wheels hold nothing there, so
//! neither the engine nor the brakes nor the handlebar do anything. A driver who sits falls as he left the
//! ground. One who stands moves his weight: he lays the bike along the ground below, turns it a little,
//! and lands on his legs.
//!
//! Standing costs speed, so nobody rides like that all day.

use crate::{
    riding::{Handling, TOP_SPEED, WIDE_OPEN},
    suspension::Springs,
};

const GRAVITY: f32 = 9.81;
/// A slower driver sits down, in metres per second: his foot will soon be on the ground.
pub const SITS_BELOW: f32 = 2.0;
/// How long he takes to stand up or to sit down, in seconds.
pub const RISES: f32 = 0.22;
/// How much harder the air holds him back.
const IN_THE_WIND: f32 = 1.3;
/// Share of his braking: he must not fly over the handlebar.
const BRAKES: f32 = 0.9;
/// How fast he turns the bike in the air, in radians per second.
const TURNS: f32 = 0.55;
/// How fast the bike takes the slope of the ground below while it flies, per second.
const LEVELS: (f32, f32) = (1.0, 7.0);
/// What his legs take of a landing, in metres per second.
const LEGS: f32 = 3.0;
/// The most of a small fall that they take, as a share of it.
const SOFTENS: f32 = 0.8;
/// How much harder a landing is for each radian between the bike and the ground, in metres per second.
const ASKEW: f32 = 9.0;
/// Share of its speed that the bike loses for each metre per second too hard, and at most.
const LOSES: (f32, f32) = (0.06, 0.4);
/// The most that his legs add as the bike leaves the ground, in metres per second. A client does not mind
/// a jolt this small.
const LEAPS: f32 = 1.1;
/// A landing this hard ends a jump, in metres per second. A hole never throws a bike that high.
const JUMPS: f32 = 3.6;
/// Below this climb there is nothing to jump from, in metres per second.
const CLIMBS: f32 = 0.4;

/// How a bike comes back to the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Landing {
    /// How fast it comes at the ground, straight into it, in metres per second.
    pub impact: f32,
    /// The angle between the bike and the ground along its way, in radians.
    pub askew: f32,
}

impl Landing {
    /// The landing of a bike that goes `ahead` and `up` at these speeds, in metres per second, at this
    /// `pitch`, on ground of this `slope`, both in radians.
    #[must_use]
    pub fn new((ahead, up): (f32, f32), pitch: f32, slope: f32) -> Self {
        let (sin, cos) = slope.sin_cos();
        Self { impact: (ahead * sin - up * cos).max(0.0), askew: (pitch - slope).abs() }
    }

    /// How much too hard it is for these springs, in metres per second. 0 costs nothing.
    #[must_use]
    pub fn too_hard(&self, springs: &Springs, stands: bool) -> f32 {
        let legs = if stands { LEGS } else { 0.0 };
        let askew = if self.impact > 0.0 { ASKEW * self.askew } else { 0.0 };
        (self.impact + askew - springs.absorbs - legs).max(0.0)
    }
}

/// Whether a bike in the air is in for a hard landing, so that a driver who watches the road stands up by
/// himself. It goes `ahead` and `up` at these speeds, in metres per second, this far `above` ground of this
/// `slope`, in metres and in radians.
#[must_use]
pub fn is_a_jump((ahead, up): (f32, f32), above: f32, slope: f32) -> bool {
    let falls = (up * up + 2.0 * GRAVITY * above.max(0.0)).sqrt();
    Landing::new((ahead, -falls), slope, slope).impact > JUMPS
}

/// How much slower the legs of a driver who stands make a fall at this speed, in metres per second.
#[must_use]
pub fn softens(fall: f32) -> f32 {
    (SOFTENS * fall).clamp(0.0, LEGS)
}

/// Share of its speed that is left after a landing this much too hard.
#[must_use]
pub fn keeps(too_hard: f32) -> f32 {
    1.0 - (LOSES.0 * too_hard).min(LOSES.1)
}

/// What the legs of a driver who stands add to the climb of a bike that leaves the ground, in metres per
/// second. It takes speed: below the pace of a town, nothing happens.
#[must_use]
pub fn leap(speed: f32, climb: f32) -> f32 {
    if climb < CLIMBS {
        return 0.0;
    }
    LEAPS * ((speed - TOP_SPEED) / (WIDE_OPEN - TOP_SPEED)).clamp(0.0, 1.0).sqrt()
}

/// How fast the bike takes the slope of the ground below while it flies, per second.
#[must_use]
pub fn levels(stands: bool) -> f32 {
    if stands { LEVELS.1 } else { LEVELS.0 }
}

impl Handling {
    /// The same bike with a driver who stands.
    #[must_use]
    pub fn standing(self) -> Self {
        Self { air: self.air * IN_THE_WIND, braking: self.braking * BRAKES, ..self }
    }

    /// The same bike in the air: it keeps its speed, and only a driver who stands turns it.
    #[must_use]
    pub fn in_the_air(self, stands: bool) -> Self {
        Self {
            acceleration: 0.0,
            last_acceleration: 0.0,
            rubs: 0.0,
            braking: 0.0,
            coasting: 0.0,
            turn_rate: if stands { TURNS } else { 0.0 },
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{comfort, hazard::pothole_kick, riding::RUBS};

    const TAXI: Springs = Springs::TAXI;

    fn falls(metres: f32) -> Landing {
        Landing::new((20.0, -(2.0 * 9.81 * metres).sqrt()), 0.0, 0.0)
    }

    #[test]
    fn a_hop_over_a_hole_costs_nothing() {
        let up = TAXI.split(pothole_kick(WIDE_OPEN)).0;
        assert_eq!(Landing::new((WIDE_OPEN, -up), 0.0, 0.0).too_hard(&TAXI, false), 0.0);
    }

    #[test]
    fn no_hole_makes_a_driver_stand_up_by_himself() {
        for springs in [TAXI, Springs::OFF_ROAD] {
            for speed in [TOP_SPEED, WIDE_OPEN, 1.25 * WIDE_OPEN] {
                let up = springs.split(pothole_kick(speed)).0;
                assert!(!is_a_jump((speed, up), 0.0, 0.0), "{up} m/s at {speed} m/s");
            }
        }
    }

    #[test]
    fn he_stands_up_for_a_jump_and_for_a_drop_but_not_along_a_slope() {
        assert!(is_a_jump((20.0, 5.0), 0.1, 0.0) && is_a_jump((20.0, 0.0), 1.0, 0.0));
        let down = -0.3_f32;
        let along = (20.0 * down.cos(), 20.0 * down.sin());
        assert!(!is_a_jump(along, 0.1, down));
    }

    #[test]
    fn a_driver_who_stands_lands_a_jump_that_one_who_sits_does_not() {
        let jump = falls(2.0);
        assert!(jump.too_hard(&TAXI, false) > 1.0);
        assert_eq!(jump.too_hard(&TAXI, true), 0.0);
        assert!(falls(5.0).too_hard(&TAXI, true) > 0.0, "legs do not take everything");
        assert!(falls(5.0).too_hard(&Springs::OFF_ROAD, true) < falls(5.0).too_hard(&TAXI, true));
    }

    #[test]
    fn a_slope_along_the_way_takes_the_fall() {
        let down = -0.3_f32;
        let way = (20.0 * down.cos(), 20.0 * down.sin());
        let along = Landing::new(way, down, down);
        assert!(along.impact < 1e-4, "{along:?}");
        let askew = Landing::new((way.0, way.1 - 3.0), 0.3, down);
        let level = Landing::new((way.0, way.1 - 3.0), down, down);
        assert!(askew.too_hard(&TAXI, false) > level.too_hard(&TAXI, false));
    }

    #[test]
    fn no_landing_takes_all_of_the_speed() {
        assert_eq!(keeps(0.0), 1.0);
        assert!(keeps(2.0) > 0.8 && keeps(100.0) >= 0.6);
    }

    #[test]
    fn a_leap_needs_speed_and_a_way_up_and_no_client_minds_it() {
        assert_eq!((leap(TOP_SPEED, 3.0), leap(WIDE_OPEN, 0.0)), (0.0, 0.0));
        assert!(leap(25.0, 1.0) > 0.4 && leap(WIDE_OPEN, 1.0) > leap(25.0, 1.0));
        assert!(!comfort::is_felt(leap(100.0, 5.0)));
    }

    #[test]
    fn nothing_but_a_driver_who_stands_moves_a_bike_in_the_air() {
        for dry in [Handling::PLAYER, Handling::PLAYER.with_turbo(), Handling::OTHERS] {
            for throttle in [-1.0, 0.0, 1.0] {
                let next = dry.in_the_air(false).next_speed(20.0, throttle, 0.1);
                assert_eq!(next, 20.0, "throttle {throttle}");
            }
            assert_eq!(dry.in_the_air(false).turn_rate(20.0, 1.0), 0.0);
            let turns = dry.in_the_air(true).turn_rate(20.0, 1.0);
            assert!(turns > 0.2 && turns < dry.turn_rate(20.0, 1.0), "{turns}");
        }
    }

    #[test]
    fn standing_costs_top_speed_and_a_little_braking() {
        let fastest = |ride: Handling| {
            // The physics rubs away what the pull has to beat.
            let rubs = RUBS * 9.81 / 64.0;
            (0..10_000).fold(0.0, |speed, _| ride.next_speed(speed, 1.0, 1.0 / 64.0) - rubs)
        };
        let (sits, stands) = (fastest(Handling::PLAYER), fastest(Handling::PLAYER.standing()));
        assert!(stands < 0.98 * sits && stands > 0.85 * sits, "{stands} and {sits} m/s");
        assert!(Handling::PLAYER.standing().braking < Handling::PLAYER.braking);
    }
}
