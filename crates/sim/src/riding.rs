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
/// Hands this fast turn the handlebar at once.
const AT_ONCE: f32 = 1_000.0;

/// How a bike answers its rider. No handling changes the top speed, so nobody cheats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handling {
    /// What people call it.
    pub name: &'static str,
    /// How fast the bike gains speed, in metres per second squared, before the ground rubs.
    pub acceleration: f32,
    /// How fast it loses speed under the brakes, in metres per second squared.
    pub braking: f32,
    /// How fast it slows down when the rider lets go of the throttle.
    pub coasting: f32,
    /// The sharpest turn, in radians per second: the grip.
    pub turn_rate: f32,
    /// How fast the handlebar follows the player, in full turns to one side per second.
    pub hands: f32,
    /// How many times heavier the bike is in the air: a heavier bike jumps less far.
    pub weight: f32,
}

impl Handling {
    /// How every other rider rides, and the player until a person keeps another handling.
    pub const TODAY: Self = Self {
        name: "Today",
        acceleration: ACCELERATION,
        braking: ACCELERATION,
        coasting: COASTING,
        turn_rate: TURN_RATE,
        hands: AT_ONCE,
        weight: 1.0,
    };

    /// Today's handling, then five changes of it for a person to compare.
    pub const TO_COMPARE: [Self; 6] = [
        Self::TODAY,
        Self { name: "Soft hands", hands: 5.0, ..Self::TODAY },
        Self { name: "Strong brakes", braking: 16.0, hands: 8.0, ..Self::TODAY },
        Self {
            name: "Heavy",
            acceleration: 9.5,
            braking: 8.0,
            coasting: 3.0,
            turn_rate: 1.5,
            hands: 4.0,
            weight: 1.4,
        },
        Self {
            name: "Nimble",
            acceleration: 13.0,
            braking: 14.0,
            coasting: 5.0,
            turn_rate: 2.4,
            hands: 10.0,
            weight: 1.2,
        },
        Self { name: "Planted", braking: 12.0, hands: 6.0, weight: 1.8, ..Self::TODAY },
    ];

    /// Next forward speed of a bike whose rider holds the throttle between -1 and 1.
    #[must_use]
    pub fn next_speed(&self, current: f32, throttle: f32, seconds: f32) -> f32 {
        self.speed_towards(current, throttle * TOP_SPEED, throttle != 0.0, seconds)
    }

    /// Next forward speed of a bike whose rider wants to go at `target`. Without the brakes, the
    /// bike only coasts down to it.
    #[must_use]
    pub fn speed_towards(&self, current: f32, target: f32, brakes: bool, seconds: f32) -> f32 {
        let target = target.clamp(-REVERSE * TOP_SPEED, TOP_SPEED);
        let slows_down = (target - current) * current < 0.0;
        let rate = match (slows_down, brakes) {
            (false, _) => self.acceleration,
            (true, true) => self.braking,
            (true, false) => self.coasting,
        };
        current + (target - current).clamp(-rate * seconds, rate * seconds)
    }

    /// How fast the bike turns, in radians per second. Left is positive, as for `steer`, which is
    /// between -1 and 1. A bike that stands still does not turn.
    #[must_use]
    pub fn turn_rate(&self, speed: f32, steer: f32) -> f32 {
        steer * self.turn_rate * (speed / TOP_SPEED * 3.0).clamp(-1.0, 1.0)
    }

    /// Where the hands of the player are a moment later, on their way to `asked`.
    #[must_use]
    pub fn next_steer(&self, current: f32, asked: f32, seconds: f32) -> f32 {
        let reach = self.hands * seconds;
        // Not a sum, which would round: hands that get there are there.
        if (asked - current).abs() <= reach {
            asked
        } else {
            current + reach.copysign(asked - current)
        }
    }
}

/// [`Handling::next_speed`] of today's handling.
#[must_use]
pub fn next_speed(current: f32, throttle: f32, seconds: f32) -> f32 {
    Handling::TODAY.next_speed(current, throttle, seconds)
}

/// [`Handling::speed_towards`] of today's handling.
#[must_use]
pub fn speed_towards(current: f32, target: f32, brakes: bool, seconds: f32) -> f32 {
    Handling::TODAY.speed_towards(current, target, brakes, seconds)
}

/// [`Handling::turn_rate`] of today's handling.
#[must_use]
pub fn turn_rate(speed: f32, steer: f32) -> f32 {
    Handling::TODAY.turn_rate(speed, steer)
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

    #[test]
    fn no_handling_goes_faster_than_another() {
        for handling in Handling::TO_COMPARE {
            let speed = (0..1_000).fold(0.0, |speed, _| handling.next_speed(speed, 1.0, 0.1));
            assert_eq!(speed, TOP_SPEED, "{}", handling.name);
        }
    }

    #[test]
    fn today_the_handlebar_follows_the_player_at_once() {
        assert_eq!(Handling::TODAY.next_steer(-1.0, 1.0, 1.0 / 64.0), 1.0);
    }

    #[test]
    fn soft_hands_take_a_moment_then_reach_what_the_player_asks() {
        let soft = Handling::TO_COMPARE[1];
        assert_eq!(soft.next_steer(0.0, -1.0, 0.1), -0.5);
        assert_eq!(soft.next_steer(0.0, 0.7, 0.2), 0.7);
    }

    #[test]
    fn strong_brakes_stop_the_bike_sooner_than_today() {
        let [today, _, strong, ..] = Handling::TO_COMPARE;
        assert!(strong.next_speed(10.0, -1.0, 0.1) < today.next_speed(10.0, -1.0, 0.1));
    }
}
