//! Someone whom a bike knocked over: they slide, get up, complain, and go on.

use super::{Bike, Member, Who};
use crate::shock::Moment;

/// A slower bike never knocks anyone over: everyone steps aside in time. In metres per second.
const KNOCKS: f32 = 8.0;
/// How much later someone jumps for each metre per second above that, in seconds. Faster than about
/// 40 km/h, whoever is in the middle of the way is too late.
const LATER: f32 = 0.15;
/// Share of the speed of the bike with which they slide on. The bike only grazes them.
const TAKES: f32 = 0.45;
/// How fast they go out of the way of the bike, in metres per second: it does not ride over them.
const ASIDE: f32 = 2.8;
/// How long they slide, in seconds.
const SLIDES: f32 = 1.1;
/// How long a hen rolls before she runs, in seconds.
const HEN: f32 = 0.9;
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
    /// Which of the bikes it was.
    pub by: usize,
}

impl Down {
    /// What someone does now.
    #[must_use]
    pub fn moment(&self) -> Moment {
        Moment::after(self.seconds, true)
    }

    /// Lets some `seconds` go by. Returns how far they slide across the road and along it.
    pub(super) fn slides(&mut self, seconds: f32) -> (f32, f32) {
        let left = (1.0 - self.seconds / SLIDES).max(0.0);
        self.seconds += seconds;
        (self.aside * left * seconds, self.thrown * left * seconds)
    }

    /// Whether they are on their feet again, and done with complaining.
    pub(super) fn is_over(&self, who: Who) -> bool {
        self.seconds >= if who == Who::Hen { HEN } else { Moment::back_on_the_feet() }
    }
}

/// Forward speed that a bike loses when it knocks someone over, with the same sign as `speed`.
#[must_use]
pub fn graze(speed: f32) -> f32 {
    COSTS.min(speed.abs()).copysign(speed)
}

/// How much later than the others this one jumps away from a bike of this speed, in seconds.
pub(super) fn is_late(member: &Member, speed: f32) -> f32 {
    if member.can_fall() { LATER * (speed.abs() - KNOCKS).max(0.0) } else { 0.0 }
}

/// The fall of a member whom this bike touches now.
pub(super) fn hit(member: &Member, by: usize, bike: &Bike) -> Option<Down> {
    let is_near = (bike.across - member.across).abs() < bike.half_width + member.who.half_length()
        && (bike.along - member.along).abs() < bike.half_length + member.who.half_width();
    let is_hit = is_near && member.can_fall() && bike.speed_along.abs() > KNOCKS;
    let aside = ASIDE.copysign(member.across - bike.across);
    is_hit.then_some(Down { seconds: 0.0, thrown: TAKES * bike.speed_along, aside, by })
}
