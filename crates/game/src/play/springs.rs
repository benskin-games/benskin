//! The springs of each bike, and what they keep away from it. The rule is in
//! `benskin_sim::suspension`, and `bike_motion` shows it.

use avian3d::prelude::LinearVelocity;
use benskin_sim::suspension::Springs;
use bevy::prelude::*;

use crate::bike::Fitted;

const GRAVITY: f32 = 9.81;
/// Without springs, a bike flies higher and longer, and lands a little harder than the hole threw it. This
/// is how much of that the springs take at the landing, next to what they took at the hole. Measured on
/// flat ground, from 25 to 50 km/h.
const LANDS: f32 = 1.2;

/// The springs of this bike. Another kind of bike brings its own.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Sprung(pub Springs);

/// The player swapped the bike: the other one has its own springs.
pub(crate) fn come_with_the_bike(mut bikes: Query<(&Fitted, &mut Sprung), Changed<Fitted>>) {
    for (fitted, mut sprung) in &mut bikes {
        sprung.set_if_neq(Sprung(fitted.0.rides().springs()));
    }
}

/// How much faster the wheels would move without the springs, from a hole until the bike lands, in metres
/// per second. The hole throws it up less, so it also comes down softer: this goes from upwards at the hole
/// to downwards at the landing, and whoever feels the road feels both jolts in full.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Swallowed {
    up: f32,
    /// What the springs took at the hole.
    took: f32,
    /// How fast that turns into a fall, in metres per second squared.
    turns: f32,
}

impl Swallowed {
    /// The springs took this part of a hole, which threw the bike up with the rest, in metres per second.
    pub(crate) fn from_a_hole(threw: f32, took: f32) -> Self {
        let turns = if threw > 0.0 { GRAVITY * took * (1.0 + LANDS) / 2.0 / threw } else { 0.0 };
        Self { up: took, took, turns }
    }

    pub(crate) fn is_empty(self) -> bool {
        self.took == 0.0
    }

    /// The same a moment later, in the air.
    pub(crate) fn later(self, seconds: f32) -> Self {
        Self { up: (self.up - self.turns * seconds).max(-LANDS * self.took), ..self }
    }

    /// The velocity of the wheels: whoever feels the road, or breaks on it, asks for this one.
    pub(crate) fn of_the_wheels(self, velocity: &LinearVelocity) -> Vec3 {
        velocity.0 + Vec3::Y * self.up
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hole_and_the_landing_after_it_feel_as_hard_as_without_springs() {
        let kick = 4.0;
        let (threw, took) = Springs::TAXI.split(kick);
        let mut swallowed = Swallowed::from_a_hole(threw, took);
        let mut velocity = LinearVelocity(Vec3::Y * threw);
        assert!((swallowed.of_the_wheels(&velocity).y - kick).abs() < 1e-5);
        let step = 1.0 / 64.0;
        let steps = (2.0 * threw / GRAVITY / step) as usize;
        for _ in 0..steps {
            let before = swallowed.of_the_wheels(&velocity).y;
            swallowed = swallowed.later(step);
            velocity.y -= GRAVITY * step;
            let jolt = (swallowed.of_the_wheels(&velocity).y - before).abs();
            assert!(jolt < 0.4, "nobody feels the air: {jolt} m/s");
        }
        let falls = -swallowed.of_the_wheels(&velocity).y;
        assert!((falls - kick).abs() < 0.3, "it lands with {falls} m/s");
    }
}
