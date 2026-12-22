//! The rules of road hazards, free of any engine.
//!
//! A pothole throws the bike up, a goat costs it forward speed, and a puddle lets the bike
//! slide sideways until the sliding dies away.

/// Share of the bike's speed that a pothole turns upward.
const POTHOLE_KICK: f32 = 0.21;
/// Share of the bike's speed lost when it bumps a goat.
const GOAT_SHOCK: f32 = 0.3;
/// Rate at which a bike's sideways speed dies away in a puddle, per second.
const PUDDLE_SLIDE: f32 = 7.0;

/// Upward speed a pothole gives the bike, in metres per second. Never negative.
#[must_use]
pub fn pothole_kick(speed: f32) -> f32 {
    POTHOLE_KICK * speed.abs()
}

/// Forward speed lost when the bike bumps a goat, in metres per second, with the same sign as
/// `speed`.
#[must_use]
pub fn goat_shock(speed: f32) -> f32 {
    GOAT_SHOCK * speed
}

/// Sideways speed left, in metres per second, after `seconds` sliding in a puddle.
#[must_use]
pub fn slide(sideways: f32, seconds: f32) -> f32 {
    sideways * (-PUDDLE_SLIDE * seconds).exp()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::comfort::{Comfort, Mood};

    const FULL: f32 = 14.0;
    const CAREFUL: f32 = 4.2;

    fn over_a_pothole(client: &mut Comfort, speed: f32) {
        let kick = pothole_kick(speed);
        client.jolt(kick);
        client.jolt(-kick);
    }

    #[test]
    fn a_pothole_at_full_speed_worries_the_client() {
        let mut client = Comfort::default();
        over_a_pothole(&mut client, FULL);
        assert_eq!(client.mood(), Mood::Worried);
    }

    #[test]
    fn potholes_taken_carefully_leave_the_client_calm() {
        let mut client = Comfort::default();
        for _ in 0..100 {
            over_a_pothole(&mut client, CAREFUL);
        }
        assert_eq!(client.mood(), Mood::Calm);
    }

    #[test]
    fn two_potholes_at_full_speed_lose_the_client() {
        let mut client = Comfort::default();
        over_a_pothole(&mut client, FULL);
        over_a_pothole(&mut client, FULL);
        assert_eq!(client.mood(), Mood::WantsOff);
    }

    #[test]
    fn a_goat_at_full_speed_worries_the_client() {
        let mut client = Comfort::default();
        client.jolt(goat_shock(FULL));
        assert_eq!(client.mood(), Mood::Worried);
    }

    #[test]
    fn two_goats_at_full_speed_lose_the_client() {
        let mut client = Comfort::default();
        client.jolt(goat_shock(FULL));
        client.jolt(goat_shock(FULL));
        assert_eq!(client.mood(), Mood::WantsOff);
    }

    #[test]
    fn a_goat_taken_carefully_leaves_the_client_calm() {
        let mut client = Comfort::default();
        client.jolt(goat_shock(CAREFUL));
        assert_eq!(client.mood(), Mood::Calm);
        for _ in 0..20 {
            client.jolt(goat_shock(CAREFUL));
        }
        assert_eq!(client.mood(), Mood::Calm);
    }

    #[test]
    fn reversing_still_slows_the_bike_at_a_goat_and_kicks_it_up_at_a_pothole() {
        let speed = -FULL;
        let shock = goat_shock(speed);
        assert!(shock < 0.0);
        assert!((speed - shock).abs() < speed.abs());
        assert!(pothole_kick(speed) > 0.0);
    }

    #[test]
    fn sliding_shrinks_sideways_speed_without_changing_its_sign() {
        for sideways in [FULL, -FULL, CAREFUL, -CAREFUL] {
            let left = slide(sideways, 0.1);
            assert!(left.abs() < sideways.abs());
            assert_eq!(left.signum(), sideways.signum());
        }
    }

    #[test]
    fn sliding_for_zero_seconds_changes_nothing() {
        assert_eq!(slide(FULL, 0.0), FULL);
        assert_eq!(slide(-FULL, 0.0), -FULL);
    }
}
