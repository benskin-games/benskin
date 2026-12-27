//! The springs of a bike: how far each wheel moves, how the bike calms down, and how much of a hole or
//! of a landing they swallow. Each kind of bike has its own.
//!
//! A hole throws the wheels up as hard as [`crate::hazard`] says. The springs keep most of that away from
//! the bike, so it stays on the road. The clients still feel what the springs took, as they always did:
//! only softer springs spare them.

/// A kick this soft does not move a spring, so all of it reaches the bike, in metres per second.
const STIFF_UNTIL: f32 = 1.0;

/// The spring between one wheel and the bike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strut {
    /// How far the wheel goes up from its place at rest, in metres.
    pub gives: f32,
    /// How far it hangs down once nothing presses on it, in metres.
    pub hangs: f32,
    /// How fast the bike swings on it, in radians per second. A soft spring swings slowly.
    pub swing: f32,
    /// How fast that swing dies away: at 1, the bike no longer swings.
    pub calm: f32,
}

/// The springs of one bike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Springs {
    /// The fork.
    pub front: Strut,
    /// The two springs beside the rear wheel.
    pub rear: Strut,
    /// Share of a hard kick that still throws the bike up.
    pub passes: f32,
    /// Share of a jolt that the clients feel, next to the bike that every client knows.
    pub felt: f32,
    /// The hardest landing that costs nothing, in metres per second.
    pub absorbs: f32,
}

impl Default for Springs {
    fn default() -> Self {
        Self::TAXI
    }
}

impl Springs {
    /// The bike of every moto-taxi: short, and firm enough for a load.
    pub const TAXI: Self = Self {
        front: Strut { gives: 0.08, hangs: 0.07, swing: 12.0, calm: 0.4 },
        rear: Strut { gives: 0.058, hangs: 0.06, swing: 14.0, calm: 0.4 },
        passes: 0.55,
        felt: 1.0,
        absorbs: 4.0,
    };

    /// A bike for bad roads: its wheels move twice as far, and its springs are soft.
    pub const OFF_ROAD: Self = Self {
        front: Strut { gives: 0.15, hangs: 0.10, swing: 9.0, calm: 0.5 },
        rear: Strut { gives: 0.12, hangs: 0.10, swing: 9.5, calm: 0.5 },
        passes: 0.25,
        felt: 0.7,
        absorbs: 6.5,
    };

    /// A scooter: small wheels fall deeper into a hole, and its springs are as short as the usual ones.
    pub const SMALL_WHEELS: Self = Self {
        front: Strut { gives: 0.08, hangs: 0.06, swing: 13.0, calm: 0.4 },
        rear: Strut { gives: 0.058, hangs: 0.05, swing: 15.0, calm: 0.4 },
        passes: 0.7,
        felt: 1.25,
        absorbs: 3.0,
    };

    /// A bike that welders made longer: firm for the weight, with little room for the rear wheel.
    pub const LONG: Self = Self {
        front: Strut { gives: 0.08, hangs: 0.06, swing: 11.0, calm: 0.45 },
        rear: Strut { gives: 0.05, hangs: 0.05, swing: 13.0, calm: 0.45 },
        passes: 0.6,
        felt: 1.1,
        absorbs: 3.5,
    };

    /// A tricycle: small wheels, and firm springs under a heavy body.
    pub const THREE_WHEELS: Self = Self {
        front: Strut { gives: 0.06, hangs: 0.05, swing: 13.0, calm: 0.5 },
        rear: Strut { gives: 0.05, hangs: 0.05, swing: 13.0, calm: 0.5 },
        passes: 0.55,
        felt: 1.15,
        absorbs: 3.0,
    };

    /// A tricycle that carries up to a ton: large wheels on stiff springs, which shake an empty box.
    pub const UNDER_A_BOX: Self = Self {
        front: Strut { gives: 0.08, hangs: 0.06, swing: 13.0, calm: 0.5 },
        rear: Strut { gives: 0.05, hangs: 0.05, swing: 15.0, calm: 0.5 },
        passes: 0.55,
        felt: 1.2,
        absorbs: 3.5,
    };

    /// How a kick that throws the wheels up splits, in metres per second: what still throws the bike up,
    /// and what the springs swallow.
    #[must_use]
    pub fn split(&self, kick: f32) -> (f32, f32) {
        let hard = (kick - STIFF_UNTIL).max(0.0);
        let swallowed = hard * (1.0 - self.passes);
        (kick - swallowed, swallowed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        hazard::pothole_kick,
        riding::{TOP_SPEED, WIDE_OPEN},
    };

    const EACH: [Springs; 2] = [Springs::TAXI, Springs::OFF_ROAD];

    /// How high a kick throws a bike, in metres.
    fn hop(kick: f32) -> f32 {
        kick * kick / (2.0 * 9.81)
    }

    #[test]
    fn springs_never_lose_or_add_a_part_of_a_kick() {
        for springs in EACH {
            for kick in [0.0, 0.5, 1.0, 3.0, 6.0] {
                let (bike, swallowed) = springs.split(kick);
                assert!(bike >= 0.0 && swallowed >= 0.0);
                assert!((bike + swallowed - kick).abs() < 1e-6, "{kick}");
            }
        }
    }

    #[test]
    fn a_hole_throws_a_bike_half_as_high_as_without_springs() {
        for speed in [TOP_SPEED, WIDE_OPEN] {
            let kick = pothole_kick(speed);
            let [taxi, off_road] = EACH.map(|springs| hop(springs.split(kick).0));
            assert!(taxi < 0.55 * hop(kick), "{taxi} m at {speed} m/s");
            assert!(off_road < 0.6 * taxi, "{off_road} m at {speed} m/s");
        }
    }

    #[test]
    fn the_clients_of_a_usual_bike_feel_what_they_always_felt() {
        assert_eq!(Springs::default().felt, 1.0);
    }

    #[test]
    fn small_wheels_feel_every_hole_more() {
        let [taxi, small] = [Springs::TAXI, Springs::SMALL_WHEELS];
        let kick = pothole_kick(TOP_SPEED);
        let [usual, thrown] = [taxi, small].map(|springs| springs.split(kick).0);
        assert!(thrown > usual && thrown < kick, "{thrown} against {usual} m/s");
        assert!(small.felt > taxi.felt && small.absorbs < taxi.absorbs);
    }

    #[test]
    fn a_bike_for_bad_roads_is_softer_in_every_way() {
        let [taxi, off_road] = EACH;
        for (one, other) in [(taxi.front, off_road.front), (taxi.rear, off_road.rear)] {
            assert!(other.gives > one.gives && other.hangs > one.hangs && other.swing < one.swing);
        }
        assert!(off_road.felt < taxi.felt && off_road.absorbs > taxi.absorbs);
    }
}
