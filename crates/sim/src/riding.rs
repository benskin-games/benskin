//! How a moto-taxi rides. The player and the other riders share it, so nobody cheats.
//!
//! Speeds are in metres per second.

/// The fastest any bike goes.
pub const TOP_SPEED: f32 = 14.0;
/// How fast a bike gains speed, or loses it under the brakes, in metres per second squared.
pub const ACCELERATION: f32 = 10.0;
/// How fast a bike slows down when the rider lets go of the throttle.
pub const COASTING: f32 = 4.0;
/// Share of the top speed that a bike reaches in reverse.
const REVERSE: f32 = 0.3;
/// The sharpest turn, in radians per second.
const TURN_RATE: f32 = 1.9;

/// Next forward speed of a bike whose rider holds the throttle between -1 and 1.
#[must_use]
pub fn next_speed(current: f32, throttle: f32, seconds: f32) -> f32 {
    speed_towards(current, throttle * TOP_SPEED, throttle != 0.0, seconds)
}

/// Next forward speed of a bike whose rider wants to go at `target`. Without the brakes, the bike
/// only coasts down to it.
#[must_use]
pub fn speed_towards(current: f32, target: f32, brakes: bool, seconds: f32) -> f32 {
    let target = target.clamp(-REVERSE * TOP_SPEED, TOP_SPEED);
    let slows_down = (target - current) * current < 0.0;
    let coasts = slows_down && !brakes;
    let rate = if coasts { COASTING } else { ACCELERATION };
    current + (target - current).clamp(-rate * seconds, rate * seconds)
}

/// How fast the bike turns, in radians per second. Left is positive, as for `steer`, which is
/// between -1 and 1. A bike that stands still does not turn.
#[must_use]
pub fn turn_rate(speed: f32, steer: f32) -> f32 {
    steer * TURN_RATE * (speed / TOP_SPEED * 3.0).clamp(-1.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rider_who_wants_more_than_the_top_speed_does_not_get_it() {
        let speed = (0..1_000).fold(0.0, |speed, _| speed_towards(speed, 99.0, true, 0.1));
        assert_eq!(speed, TOP_SPEED);
    }

    #[test]
    fn a_bike_slows_down_more_gently_without_the_brakes() {
        assert!(next_speed(10.0, 0.0, 0.1) > speed_towards(10.0, 0.0, true, 0.1));
    }

    #[test]
    fn a_bike_that_stands_still_does_not_turn() {
        assert_eq!(turn_rate(0.0, 1.0), 0.0);
    }

    #[test]
    fn a_bike_in_reverse_turns_the_other_way() {
        assert!(turn_rate(5.0, 1.0) > 0.0 && turn_rate(-4.0, 1.0) < 0.0);
    }

    #[test]
    fn a_bike_in_reverse_also_stops_gently_without_the_brakes() {
        assert_eq!(next_speed(-4.0, 0.0, 0.1), -4.0 + COASTING * 0.1);
    }
}
