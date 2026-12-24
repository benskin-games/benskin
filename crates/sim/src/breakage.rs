//! What a hit does to a wooden object of the street, and to the bike that hits it.
//! Nobody is ever hurt.

use crate::map::{BuildingKind, ObjectKind};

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

/// Whether something that a trader put beside the road gives way to a bike at all.
#[must_use]
pub fn gives_way(kind: BuildingKind) -> bool {
    use BuildingKind::{Display, Goods, Stall, Terrace};
    matches!(kind, Goods | Terrace | Display | Stall)
}

/// Whether its parts fly apart in a hit. `closing` is as in [`wood_damage`]. Tables and crates are
/// light. A stall with its roof only gives way to a fast bike.
#[must_use]
pub fn falls_apart(kind: BuildingKind, closing: f32) -> bool {
    match wood_damage(closing) {
        WoodDamage::Holds => false,
        WoodDamage::TipsOver => gives_way(kind) && kind != BuildingKind::Stall,
        WoodDamage::Breaks => gives_way(kind),
    }
}

/// Whether something beside the road can fly off.
#[must_use]
pub fn is_loose(kind: ObjectKind) -> bool {
    matches!(kind, ObjectKind::TrafficCone | ObjectKind::Barrier | ObjectKind::Drum)
}

/// Whether it flies off in a hit. `closing` is as in [`wood_damage`]. A cone is so light that it never
/// holds.
#[must_use]
pub fn flies_off(kind: ObjectKind, closing: f32) -> bool {
    is_loose(kind) && (kind == ObjectKind::TrafficCone || wood_damage(closing) != WoodDamage::Holds)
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
    fn tables_give_way_sooner_than_a_stall_and_a_house_never_does() {
        let falls = |kind| [2.0, 6.0, TOP_SPEED].map(|speed| falls_apart(kind, speed));
        assert_eq!(falls(BuildingKind::Terrace), [false, true, true]);
        assert_eq!(falls(BuildingKind::Stall), [false, false, true]);
        for kind in [BuildingKind::House, BuildingKind::Shop, BuildingKind::Bar] {
            assert_eq!(falls(kind), [false; 3], "{kind:?}");
        }
    }

    #[test]
    fn a_cone_never_holds_and_a_drum_holds_a_slow_bike() {
        let flies = |kind| [1.0, 6.0].map(|speed| flies_off(kind, speed));
        assert_eq!(flies(ObjectKind::TrafficCone), [true, true]);
        assert_eq!(flies(ObjectKind::Drum), [false, true]);
        assert_eq!(flies(ObjectKind::Barrier), [false, true]);
        assert_eq!(flies(ObjectKind::PowerPole), [false, false]);
    }

    #[test]
    fn what_never_holds_a_bike_is_not_solid() {
        for kind in ObjectKind::ALL.into_iter().filter(|&kind| is_loose(kind)) {
            assert_eq!(kind.trunk().is_none(), flies_off(kind, 0.0), "{kind:?}");
        }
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
