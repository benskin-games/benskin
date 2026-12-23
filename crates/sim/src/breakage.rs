//! What a hit does to a wooden object of the street, and to the bike that hits it.
//! Nobody is ever hurt.

/// Slower than this, a wooden object only stops the bike, in metres per second.
const TIPS_OVER: f32 = 4.0;
/// From this speed, it breaks into pieces, in metres per second.
const BREAKS: f32 = 9.0;
/// Share of its speed that the bike loses when it knocks an object over.
const TIPPING_SHOCK: f32 = 0.4;
/// Share of its speed that the bike loses when it goes through an object.
const BREAKING_SHOCK: f32 = 0.3;

/// What happens to a wooden object, such as a bench.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WoodDamage {
    /// It stands where it was, and stops the bike.
    Holds,
    /// It falls over, whole.
    TipsOver,
    /// It breaks into pieces.
    Breaks,
}

/// What a hit does to a wooden object. `closing` is how fast the bike comes at it, in metres per
/// second, without the part of its speed that goes past it.
#[must_use]
pub fn wood_damage(closing: f32) -> WoodDamage {
    match closing.abs() {
        speed if speed < TIPS_OVER => WoodDamage::Holds,
        speed if speed < BREAKS => WoodDamage::TipsOver,
        _ => WoodDamage::Breaks,
    }
}

/// Forward speed that the bike loses in a hit, in metres per second, with the same sign as
/// `speed`.
#[must_use]
pub fn wood_shock(damage: WoodDamage, speed: f32) -> f32 {
    match damage {
        WoodDamage::Holds => speed,
        WoodDamage::TipsOver => TIPPING_SHOCK * speed,
        WoodDamage::Breaks => BREAKING_SHOCK * speed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        comfort::{Comfort, Mood},
        riding::TOP_SPEED,
    };

    #[test]
    fn three_speeds_give_three_results() {
        assert_eq!(
            [2.0, 6.0, TOP_SPEED].map(wood_damage),
            [WoodDamage::Holds, WoodDamage::TipsOver, WoodDamage::Breaks]
        );
    }

    #[test]
    fn reversing_into_an_object_counts_as_much_as_riding_into_it() {
        assert_eq!(wood_damage(-6.0), wood_damage(6.0));
    }

    #[test]
    fn a_bike_never_leaves_a_hit_backwards() {
        for damage in [WoodDamage::Holds, WoodDamage::TipsOver, WoodDamage::Breaks] {
            for speed in [TOP_SPEED, -4.0, 0.0] {
                assert!(
                    (speed - wood_shock(damage, speed)) * speed >= 0.0,
                    "{damage:?} at {speed}"
                );
            }
        }
    }

    #[test]
    fn knocking_a_bench_over_never_loses_the_client() {
        let mut client = Comfort::default();
        client.jolt(wood_shock(WoodDamage::TipsOver, BREAKS));
        assert_ne!(client.mood(), Mood::WantsOff);
    }

    #[test]
    fn going_through_a_bench_at_full_speed_worries_the_client() {
        let mut client = Comfort::default();
        client.jolt(wood_shock(WoodDamage::Breaks, TOP_SPEED));
        assert_eq!(client.mood(), Mood::Worried);
    }
}
