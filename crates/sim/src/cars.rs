//! How a car, a taxi or a minibus drives on the main roads. Free of any engine.
//!
//! A driver keeps to the right, never overtakes and never leaves their line. They stop for whatever
//! is in front of them, and wait until it is gone. Lengths are in metres, times in seconds and
//! speeds in metres per second.

use fastrand::Rng;

use crate::{
    crossing::Who,
    map::{Life, Map, Street, VehicleKind},
    slip,
};

/// What drives, in this order, again and again. Each one leaves half of the road free. Those that
/// a low level shows come first, and most cars of a town are taxis.
pub const DRIVES: [VehicleKind; 10] = [
    VehicleKind::Taxi,
    VehicleKind::Minibus,
    VehicleKind::Car,
    VehicleKind::Taxi,
    VehicleKind::Taxi,
    VehicleKind::Pickup,
    VehicleKind::Hatchback,
    VehicleKind::Taxi,
    VehicleKind::StationWagon,
    VehicleKind::Truck,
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
/// Share of their speed at which drivers pass when they just heard a crash.
const AFTER_A_CRASH: f32 = 0.5;
/// Room left between a car and what it waits for.
const WAITS_AT: f32 = 2.0;

/// How far before the middle of a crossroads a car gives way.
const GIVES_WAY_AT: f32 = 6.5;
/// Someone on the main street who gets to the crossroads sooner than this goes first.
const GOES_FIRST: f32 = 3.0;
/// Who is this close to the middle of the crossroads is on it.
const ON_THE_CROSSING: f32 = 5.0;
/// Slower than this, someone stands still.
const STANDS: f32 = 1.0;

/// How far from the player a car appears.
pub const APPEARS: f32 = 155.0;
/// How far from the player it goes away.
pub const LOST: f32 = 180.0;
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

/// The way of the cars in one direction of a main road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lane {
    /// Whether the road goes along `x`. If not, it goes along `z`.
    pub is_across: bool,
    /// The way the cars go along that axis: 1 or -1.
    pub towards: f32,
    /// The middle of the lane, on the other axis.
    line: f32,
    /// The lowest and the highest place, on the axis of the road.
    ends: (f32, f32),
}

impl Lane {
    /// The point of the lane at this place on the axis of its road.
    #[must_use]
    pub fn at(&self, along: f32) -> (f32, f32) {
        if self.is_across { (along, self.line) } else { (self.line, along) }
    }

    /// Which way the cars look.
    #[must_use]
    pub fn ahead(&self) -> (f32, f32) {
        if self.is_across { (self.towards, 0.0) } else { (0.0, self.towards) }
    }

    /// The place of a point along the axis of the road, and how far it is from the lane.
    #[must_use]
    pub fn locate(&self, (x, z): (f32, f32)) -> (f32, f32) {
        let (along, across) = if self.is_across { (x, z) } else { (z, x) };
        (along, across - self.line)
    }

    /// Whether the road goes on there.
    #[must_use]
    pub fn goes_on(&self, along: f32) -> bool {
        (self.ends.0..=self.ends.1).contains(&along)
    }
}

/// Whether a street goes along `x`. The main roads are straight: along `x` or along `z`.
fn is_across(street: &Street) -> bool {
    street.ahead().1.abs() < street.ahead().0.abs()
}

/// Whether a street goes exactly along one axis.
fn is_straight(street: &Street) -> bool {
    street.from.0 == street.to.0 || street.from.1 == street.to.1
}

/// The lanes of the main roads: two for the main street with the road out, two for each heavy axis.
/// No car drives on a large road at an angle: a lane follows one axis only.
#[must_use]
pub fn lanes(map: &Map) -> Vec<Lane> {
    let mut roads: Vec<(bool, f32, (f32, f32))> = Vec::new();
    let drives = |it: &&Street| (it.main || it.life == Life::Axis) && is_straight(it);
    for street in map.streets.iter().filter(drives) {
        let is_across = is_across(street);
        let (from, to) = (street.from, street.to);
        let (middle, one, other) =
            if is_across { (from.1, from.0, to.0) } else { (from.0, from.1, to.1) };
        let ends = (one.min(other), one.max(other));
        // Streets that follow each other are one road.
        let joined = roads.iter_mut().find(|(across, line, it)| {
            (*across, *line) == (is_across, middle) && it.0 <= ends.1 && ends.0 <= it.1
        });
        match joined {
            Some((.., it)) => *it = (it.0.min(ends.0), it.1.max(ends.1)),
            None => roads.push((is_across, middle, ends)),
        }
    }
    let both_ways = roads.into_iter().flat_map(|(is_across, middle, (low, high))| {
        [1.0, -1.0].map(|towards| Lane {
            is_across,
            towards,
            // The right of someone who looks towards +z is at -x, and towards +x it is at +z.
            line: middle + if is_across { towards } else { -towards } * LINE,
            ends: (low + BEFORE_THE_END, high - BEFORE_THE_END),
        })
    });
    both_ways.collect()
}

/// Where a car appears next: a lane, and the place along it. It is on the road that the player is on
/// or near, and away from the other cars. It is always [`APPEARS`] from the player, or nearer when
/// the street `fills` because the player is suddenly there. `None` when no place is good now.
#[must_use]
pub fn appears(
    lanes: &[Lane],
    player: (f32, f32),
    others: &[(f32, f32)],
    fills: bool,
    rng: &mut Rng,
) -> Option<(usize, f32)> {
    let away = if fills { FILLS_FROM + (APPEARS - FILLS_FROM) * rng.f32() } else { APPEARS };
    let reaches = |lane: &usize| {
        let (along, across) = lanes[*lane].locate(player);
        across.abs() < away
            && (lanes[*lane].goes_on(along - away) || lanes[*lane].goes_on(along + away))
    };
    // A street that fills looks only at the roads around the player: there is no time to lose.
    let near: Vec<usize> = (0..lanes.len()).filter(|lane| !fills || reaches(lane)).collect();
    let lane = rng.choice(near)?;
    let (along, across) = lanes[lane].locate(player);
    let reach = (away * away - across * across).sqrt();
    // Three out of four come towards the player.
    let before = if rng.f32() < 0.75 { -1.0 } else { 1.0 };
    let place = along + before * lanes[lane].towards * reach;
    let at = lanes[lane].at(place);
    let is_free = others.iter().all(|&other| {
        let is_opposite = lanes[lane].locate(other).1.abs() > LINE;
        let apart = if is_opposite { APART_FROM_OPPOSITE } else { APART };
        (other.0 - at.0).hypot(other.1 - at.1) >= apart
    });
    (reach.is_finite() && lanes[lane].goes_on(place) && is_free).then_some((lane, place))
}

/// Something in front of a car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InFront {
    /// From the front of the car to it.
    pub gap: f32,
    /// How fast it goes the same way as the car. Negative when it comes closer by itself.
    pub speed: f32,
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
    is_near.then_some(InFront { gap, speed: 0.0 })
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
    waits.then_some(InFront { gap, speed: 0.0 })
}

/// Someone who drives a car.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Driver {
    speed: f32,
    waited: f32,
    /// How long a crash near the road still makes them careful.
    careful: f32,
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
        let wanted = in_front.into_iter().map(|it| it.allows(grip)).fold(likes, f32::min);
        let least = (self.speed - HARDEST_BRAKING * grip * seconds).max(0.0);
        self.speed = wanted.clamp(least, self.speed + GAINS * grip * seconds);
        self.waited = if self.speed < STANDS { self.waited + seconds } else { 0.0 };
        self.speed
    }

    /// Whether the car goes away, so far from the player.
    #[must_use]
    pub fn is_lost(&self, distance: f32) -> bool {
        distance > if self.waited > PATIENCE { LOST_WHEN_STUCK } else { LOST }
    }
}

/// The speed that a driver likes on a road of this quality.
fn pace(quality: f32) -> f32 {
    PACE.0 + (PACE.1 - PACE.0) * quality
}

#[cfg(test)]
mod tests;
