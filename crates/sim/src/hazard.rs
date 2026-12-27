//! The rules of road hazards, free of any engine.
//!
//! A pothole throws the bike up, a goat costs it forward speed, and a puddle lets the bike
//! slide sideways until the sliding dies away.

use crate::riding::TOP_SPEED;

/// Share of the bike's speed that a pothole turns upward.
const POTHOLE_KICK: f32 = 0.21;
/// Above this kick, in metres per second, more speed adds less and less: a fast wheel jumps over most
/// of the hole.
const SKIPS_FROM: f32 = POTHOLE_KICK * TOP_SPEED;
/// Share of the bike's speed lost when it bumps a goat.
const GOAT_SHOCK: f32 = 0.3;
/// Rate at which a bike's sideways speed dies away in a puddle, per second.
const PUDDLE_SLIDE: f32 = 7.0;

/// From the rim of a hole down to the water of a puddle that never dries out, in metres.
const LASTING_WATER: f32 = 0.04;
/// From the rim of a hole down to its water once the street is soaked, in metres.
const HIGH_WATER: f32 = 0.01;

/// What fills a puddle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Water that never dries out, and rises in the rain.
    Lasting,
    /// Rain alone: the hole is empty on a dry street.
    Rain,
}

/// From the rim of a hole of this `depth` down to its water, in metres. The wetness of the street
/// goes from 0 when dry to 1 when soaked.
#[must_use]
pub fn water_below_rim(source: Source, depth: f32, wetness: f32) -> f32 {
    let dry = match source {
        Source::Lasting => LASTING_WATER.min(depth),
        Source::Rain => depth,
    };
    dry + (HIGH_WATER.min(depth) - dry) * wetness
}

/// How wet a hole still is on a street this wet, both from 0 to 1. The earth under it `drinks` from
/// 0, like clay, to 1, like loose sand: there the water rises later and leaves sooner. On a soaked
/// street every hole is full.
#[must_use]
pub fn wetness_in_a_hole(wetness: f32, drinks: f32) -> f32 {
    wetness.powf(1.0 + 2.0 * drinks)
}

/// Upward speed a pothole gives the bike, in metres per second. Never negative.
#[must_use]
pub fn pothole_kick(speed: f32) -> f32 {
    let kick = POTHOLE_KICK * speed.abs();
    if kick > SKIPS_FROM { (kick * SKIPS_FROM).sqrt() } else { kick }
}

/// Speed at which a pothole throws a bike up by this much, both in metres per second. So a speed
/// bump or a landing counts as the pothole that shakes the bike as much.
#[must_use]
pub fn speed_over_a_pothole(kick: f32) -> f32 {
    let kick = kick.abs();
    let whole = if kick > SKIPS_FROM { kick * kick / SKIPS_FROM } else { kick };
    whole / POTHOLE_KICK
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
    fn a_fast_wheel_skips_over_a_hole_and_the_kick_still_tells_its_speed() {
        assert!(pothole_kick(2.5 * FULL) < 1.7 * pothole_kick(FULL));
        for speed in [CAREFUL, FULL, 2.5 * FULL] {
            assert!((speed_over_a_pothole(pothole_kick(speed)) - speed).abs() < 1e-3);
        }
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
    fn rain_raises_the_water_of_every_puddle_and_only_lasting_water_stays_when_dry() {
        const DEPTH: f32 = 0.12;
        for source in [Source::Lasting, Source::Rain] {
            let levels = [0.0, 0.25, 0.5, 1.0].map(|wet| water_below_rim(source, DEPTH, wet));
            assert!(levels.is_sorted_by(|dry, wet| dry > wet), "{source:?}: {levels:?}");
            assert!((levels[3] - HIGH_WATER).abs() < 1e-6, "{source:?}: {levels:?}");
        }
        assert_eq!(water_below_rim(Source::Lasting, DEPTH, 0.0), LASTING_WATER);
        assert_eq!(water_below_rim(Source::Rain, DEPTH, 0.0), DEPTH);
    }

    #[test]
    fn water_leaves_sand_before_clay_and_fills_every_hole_on_a_soaked_street() {
        for wetness in [0.2, 0.5, 0.8] {
            let left = [0.0, 0.3, 1.0].map(|drinks| wetness_in_a_hole(wetness, drinks));
            assert!(left.is_sorted_by(|clay, sand| clay > sand), "{left:?}");
        }
        for drinks in [0.0, 1.0] {
            assert_eq!([0.0, 1.0].map(|wet| wetness_in_a_hole(wet, drinks)), [0.0, 1.0]);
        }
    }

    #[test]
    fn water_is_never_below_the_bottom_of_a_shallow_hole() {
        assert_eq!(water_below_rim(Source::Lasting, 0.02, 0.0), 0.02);
        assert_eq!(water_below_rim(Source::Rain, 0.005, 1.0), 0.005);
    }

    #[test]
    fn sliding_for_zero_seconds_changes_nothing() {
        assert_eq!(slide(FULL, 0.0), FULL);
        assert_eq!(slide(-FULL, 0.0), -FULL);
    }
}
