//! Someone whom a bike knocked over: they slide, lie there for a while, get up, complain, and go on.

use super::{Bike, JUMPS_WITHIN, Member, Who};
use crate::lying::Lying;

/// A faster bike knocks over whomever it touches: nobody jumps away from it. A slower one only pushes,
/// and people make room for it. In metres per second.
pub(crate) const KNOCKS: f32 = 2.0;
/// A hen still gets away from a bike slower than this, in metres per second.
const CATCHES_A_HEN: f32 = 8.0;
/// How much later she jumps for each metre per second above that, in seconds.
const LATER: f32 = 0.15;
/// Whoever lies there is pushed out of the way of a bike this long before it is over them, in seconds.
pub(crate) const ROLLS_WITHIN: f32 = 0.25;
/// Share of the speed of the bike with which they slide on. The bike only grazes them.
const TAKES: f32 = 0.45;
/// Nobody slides on faster than this, however fast the bike is, in metres per second.
const SLIDES_ON: f32 = 9.0;
/// How fast they go out of the way of the bike, in metres per second: it does not ride over them.
pub(crate) const ASIDE: f32 = 2.8;
/// Speed that the bike loses, in metres per second. No client minds it: they mind the scare.
const COSTS: f32 = 0.8;

/// Since when someone is not on their feet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Down {
    /// Seconds since the hit.
    pub seconds: f32,
    /// How fast the bike threw them along the road, in metres per second.
    pub thrown: f32,
    /// The same across the road.
    pub aside: f32,
    /// Which of the bikes it was. The driver can also kick a hen over.
    pub by: Option<usize>,
    /// How long they stay on the ground.
    pub lying: Lying,
}

impl Down {
    /// Lets some `seconds` go by. Returns how far they slide across the road and along it.
    pub(super) fn slides(&mut self, seconds: f32) -> (f32, f32) {
        let left = Lying::slides(self.seconds);
        self.seconds += seconds;
        (self.aside * left * seconds, self.thrown * left * seconds)
    }

    /// Whether they are on their feet again, and done with complaining.
    pub(super) fn is_over(&self) -> bool {
        self.lying.is_over(self.seconds)
    }
}

/// Forward speed that a bike loses when it knocks someone over, with the same sign as `speed`.
#[must_use]
pub fn graze(speed: f32) -> f32 {
    COSTS.min(speed.abs()).copysign(speed)
}

/// How long before a bike of this speed arrives this one gets out of its way, in seconds. A person does not
/// get away from a bike that can knock them over.
pub(super) fn jumps_within(member: &Member, speed: f32) -> f32 {
    if member.down.is_some() {
        ROLLS_WITHIN
    } else if member.who.is_person() && speed.abs() > KNOCKS {
        0.0
    } else if member.who == Who::Hen {
        JUMPS_WITHIN - LATER * (speed.abs() - CATCHES_A_HEN).max(0.0)
    } else {
        JUMPS_WITHIN
    }
}

/// How fast a bike of this speed throws someone along its way, in metres per second.
pub(crate) fn thrown(speed: f32) -> f32 {
    (TAKES * speed).clamp(-SLIDES_ON, SLIDES_ON)
}

/// The fall of a member whom this bike touches now. The `chance`, from 0 to 1, says how long they lie.
pub(super) fn hit(member: &Member, by: usize, bike: &Bike, chance: f32) -> Option<Down> {
    let is_near = (bike.across - member.across).abs() < bike.half_width + member.who.half_length()
        && (bike.along - member.along).abs() < bike.half_length + member.who.half_width();
    let least = if member.who == Who::Hen { CATCHES_A_HEN } else { KNOCKS };
    let is_hit = is_near && member.who.may_fall() && bike.speed_along.abs() > least;
    let aside = ASIDE.copysign(member.across - bike.across);
    let lying = if member.who == Who::Hen { Lying::animal(chance) } else { Lying::person(chance) };
    is_hit.then_some(Down {
        seconds: 0.0,
        thrown: thrown(bike.speed_along),
        aside,
        by: Some(by),
        lying,
    })
}
