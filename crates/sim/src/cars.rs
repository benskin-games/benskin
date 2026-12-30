//! How a car, a taxi or a minibus drives on the large roads. Free of any engine.
//!
//! A driver keeps to the right, never overtakes and never leaves their line. They stop for whatever
//! is in front of them, and wait until it is gone. But a driver is no machine: whoever cuts in too close
//! gets hit. Lengths are in metres, times in seconds and
//! speeds in metres per second.

use crate::{crossing::Who, map::VehicleKind, slip};

mod lane;

pub use lane::{Lane, appears, appears_in_view, lanes, turns};

/// What drives, in this order, again and again. Each one leaves half of the road free. Those that
/// a low level shows come first, and most cars of a town are taxis.
pub const DRIVES: [VehicleKind; 15] = [
    VehicleKind::Taxi,
    VehicleKind::Minibus,
    VehicleKind::Car,
    VehicleKind::Taxi,
    VehicleKind::Keke,
    VehicleKind::Tricycle,
    VehicleKind::Taxi,
    VehicleKind::Pickup,
    VehicleKind::Hatchback,
    VehicleKind::SandTricycle,
    VehicleKind::Taxi,
    VehicleKind::StationWagon,
    VehicleKind::Keke,
    VehicleKind::Truck,
    VehicleKind::GoodsTricycle,
];

/// From the middle of the road to the middle of a car.
pub const LINE: f32 = 2.2;
/// How far in front of the car a driver looks.
pub const SEES: f32 = 30.0;
/// Free way on each side of the car that a driver wants.
pub const BESIDE: f32 = 0.25;
/// The same beside a person or an animal in front of the car, who may still take a step.
const BESIDE_A_PERSON: f32 = 1.0;
/// The same beside one who waits next to the car until it has passed.
const BESIDE_WHO_WAITS: f32 = 0.1;

/// The speed on the worst road and on the best one.
const PACE: (f32, f32) = (4.0, 7.5);
/// How fast a car gains speed.
const GAINS: f32 = 1.5;
/// How hard a driver brakes when they plan it.
const PLANNED_BRAKING: f32 = 4.0;
/// The hardest a car brakes, for something that comes from the side.
const HARDEST_BRAKING: f32 = 9.0;
/// A driver needs so many seconds to see something that is suddenly there, before the car brakes.
const REACTS: f32 = 0.8;
/// Something is suddenly there when it asks for a speed this much lower at once, in metres per second.
const SUDDEN: f32 = 1.0;
/// Share of their speed at which drivers pass when they just heard a crash.
const AFTER_A_CRASH: f32 = 0.5;
/// The speed in a bend where a car turns into another road.
const TURNS_AT: f32 = 3.0;
/// Room left between a car and what it waits for.
const WAITS_AT: f32 = 2.0;

/// Two drivers who block each other wait for so long. Then one of them goes on.
const GIVES_UP: f32 = 4.0;

/// How far before the middle of a crossroads a car gives way.
const GIVES_WAY_AT: f32 = 6.5;
/// Someone on the main street who gets to the crossroads sooner than this goes first.
const GOES_FIRST: f32 = 3.0;
/// Who is this close to the middle of the crossroads is on it.
const ON_THE_CROSSING: f32 = 5.0;
/// Slower than this, someone stands still.
const STANDS: f32 = 1.0;

/// How far from the player a car appears, behind something that hides it.
pub const APPEARS: f32 = 155.0;
/// How far from the player it goes away, once something hides it.
const LOST_BEHIND: f32 = 180.0;
/// The picture shows a car up to here at most.
pub const SHOWS: f32 = 250.0;
/// How far from the player a car appears that nothing hides.
const APPEARS_IN_VIEW: f32 = SHOWS + 5.0;
/// How far from the player every car goes away.
pub const LOST: f32 = SHOWS + 15.0;
/// The same for a car that something holds up for [`PATIENCE`].
const LOST_WHEN_STUCK: f32 = 90.0;
/// How long a car waits before it may go away sooner.
const PATIENCE: f32 = 20.0;
/// Nearer than this to the player, no car appears even when the street fills at once.
const FILLS_FROM: f32 = 45.0;
/// Two cars in one lane never appear closer to each other than this, in metres.
const APART: f32 = 25.0;
/// Nor to a car that comes the other way, in metres.
const APART_FROM_OPPOSITE: f32 = 9.0;
/// No car drives this close to the end of a road.
const BEFORE_THE_END: f32 = 10.0;

/// Something in front of a car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InFront {
    /// From the front of the car to it.
    pub gap: f32,
    /// How fast it goes the same way as the car. Negative when it comes closer by itself.
    pub speed: f32,
    /// Whether the driver counts on it, like a bend, a crossroads or another car. For anyone else,
    /// they need a moment.
    pub is_expected: bool,
}

impl InFront {
    /// The fastest that a car may go behind it and still stop in time.
    fn allows(&self, grip: f32) -> f32 {
        let room = (self.gap - WAITS_AT).max(0.0);
        self.speed.max(0.0) + (2.0 * PLANNED_BRAKING * grip * room).sqrt()
    }
}

/// A person or an animal on the road, if a car has to stop for them. `gap` is how far they are from
/// its front, and `aside` how far from its side.
#[must_use]
pub fn stops_for(who: Who, gap: f32, aside: f32) -> Option<InFront> {
    // Who stands next to the car waits for it: if it waited too, nobody would ever move.
    let waits = gap < who.stands_off();
    let room = if waits { BESIDE_WHO_WAITS } else { BESIDE_A_PERSON };
    let is_near = aside < room && (-who.size()[2]..SEES).contains(&gap);
    is_near.then_some(InFront { gap, speed: 0.0, is_expected: false })
}

/// Someone on the main street, as a car that waits at the crossroads sees them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crosses {
    /// How far before the crossroads they are. Negative when they passed it.
    pub before: f32,
    /// How fast they come closer to it.
    pub speed: f32,
}

impl Crosses {
    /// Whether they go first. Someone who stands still does not hold anyone up.
    fn goes_first(&self) -> bool {
        self.speed > STANDS
            && self.before > -ON_THE_CROSSING
            && self.before < ON_THE_CROSSING + self.speed * GOES_FIRST
    }
}

/// The line where a car of the heavy axis stops for the main street, if it has to. `before` is how
/// far its front is from the middle of the crossroads.
#[must_use]
pub fn gives_way(before: f32, others: impl IntoIterator<Item = Crosses>) -> Option<InFront> {
    let gap = before - GIVES_WAY_AT + WAITS_AT;
    let is_near = (0.0..SEES).contains(&gap);
    let waits = is_near && others.into_iter().any(|it| it.goes_first());
    waits.then_some(InFront { gap, speed: 0.0, is_expected: true })
}

/// The bend in front of a car that turns into another road, or around it. It slows down for that.
#[must_use]
pub fn bend(lane: &Lane, along: f32) -> Option<InFront> {
    let (start, end) = lane.bend?;
    // Such a lane always goes on towards the higher places.
    let gap = (start - along).max(0.0) + WAITS_AT;
    (along < end).then_some(InFront { gap, speed: TURNS_AT, is_expected: true })
}

/// Someone who drives a car.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Driver {
    speed: f32,
    waited: f32,
    /// How long a crash near the road still makes them careful.
    careful: f32,
    /// Since when something is suddenly there.
    surprised: f32,
}

impl Driver {
    /// A driver on the way, on a road of this quality.
    #[must_use]
    pub fn on_the_way(quality: f32) -> Self {
        Self { speed: pace(quality), ..Self::default() }
    }

    /// How fast the car goes.
    #[must_use]
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// Whether they stand for so long that somebody who blocks them has to go on.
    #[must_use]
    pub fn gives_up(&self) -> bool {
        self.waited > GIVES_UP
    }

    /// Tells the driver about a crash that they heard. They go slower for so many `seconds`.
    pub fn hears(&mut self, seconds: f32) {
        self.careful = self.careful.max(seconds);
    }

    /// Drives for some `seconds` on a road of this `quality`, and returns the new speed. `grip` is
    /// the share of the dry grip that is left there: see [`slip`].
    pub fn drive(
        &mut self,
        quality: f32,
        grip: f32,
        in_front: impl IntoIterator<Item = InFront>,
        seconds: f32,
    ) -> f32 {
        self.careful = (self.careful - seconds).max(0.0);
        let calm = if self.careful > 0.0 { AFTER_A_CRASH } else { 1.0 };
        let likes = pace(quality) * slip::careful_pace(grip) * calm;
        let (mut wanted, mut suddenly) = (likes, f32::MAX);
        for it in in_front {
            let least = if it.is_expected { &mut wanted } else { &mut suddenly };
            *least = least.min(it.allows(grip));
        }
        self.surprised =
            if suddenly < self.speed - SUDDEN { self.surprised + seconds } else { 0.0 };
        if self.surprised == 0.0 || self.surprised > REACTS {
            wanted = wanted.min(suddenly);
        }
        let least = (self.speed - HARDEST_BRAKING * grip * seconds).max(0.0);
        self.speed = wanted.clamp(least, self.speed + GAINS * grip * seconds);
        self.waited = if self.speed < STANDS { self.waited + seconds } else { 0.0 };
        self.speed
    }

    /// Whether the car goes away, so far from the player, when something hides it.
    #[must_use]
    pub fn is_lost(&self, distance: f32) -> bool {
        distance > if self.waited > PATIENCE { LOST_WHEN_STUCK } else { LOST_BEHIND }
    }
}

/// The speed that a driver likes on a road of this quality.
fn pace(quality: f32) -> f32 {
    PACE.0 + (PACE.1 - PACE.0) * quality
}

#[cfg(test)]
mod tests;
