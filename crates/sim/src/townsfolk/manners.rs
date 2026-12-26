//! How people keep out of the way: they pass others, wait at the kerb, and jump away from vehicles.

use super::{Place, Walker, length, minus};
use crate::{
    crossing::{JUMPS_WITHIN, KNOCKS, too_late},
    way_home::Stroll,
};

/// Nearer than this to a door, they walk one after the other, in metres.
pub(super) const ONE_BY_ONE: f32 = 2.0;
/// The least room between two people, from middle to middle, in metres.
const ROOM: f32 = 0.62;
/// How far ahead they look for whoever is in the way, and where they pass, in metres.
const LOOKS: [f32; 2] = [0.7, 1.4];
const PASSES: [f32; 7] = [0.0, 0.7, -0.7, 1.3, -1.3, 1.9, -1.9];
/// Those who fell behind hurry by this much.
const HURRIES: f32 = 1.4;
/// This far before a road, they look whether it is free, in metres.
const KERB: f32 = 0.9;
/// A vehicle comes too near to someone who crosses, from this far beside its way, in metres.
const IN_THE_WAY: f32 = 3.0;
/// A crossing takes no longer than this in their mind, in seconds.
const CROSSES_IN: f32 = 8.0;
/// They jump aside when a vehicle would reach them in this time, in seconds.
const JUMPS: f32 = 1.4;
/// The room they want between a vehicle and them, in metres.
const CLEAR: f32 = 0.6;
/// How fast they jump, in metres per second, and how long they stay away, in seconds.
const RUNS: f32 = 4.4;
const STAYS_AWAY: f32 = 0.6;
/// Slower than this, a vehicle frightens nobody, in metres per second.
const CREEPS: f32 = 1.2;

/// Nobody stands nearer than this to the middle of a bike that hardly moves, in metres.
const PUSHES: f32 = 1.15;
const COMES_BACK: f32 = 0.3;
/// Anything wider than twice this is no bike, in metres.
const WIDEST_BIKE: f32 = 0.6;

/// A bike or a car that moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vehicle {
    /// Its middle.
    pub at: Place,
    /// In metres per second.
    pub velocity: Place,
    /// Half its width, in metres.
    pub half_width: f32,
}

/// One of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Member {
    /// Who it is.
    pub who: Walker,
    /// Another number is someone else.
    pub number: u8,
    /// Where they are.
    pub at: Place,
    /// Which way they look.
    pub towards: Place,
    /// A vehicle frightened them, and they stay at this place for so long still.
    pub(super) refuge: Option<(Place, f32)>,
    /// A bike knocked them over, or they walk back after it. Someone else moves them.
    pub(super) is_astray: bool,
}

/// How far to the right of the way they pass whoever is ahead.
pub(super) fn passes(
    way: &Stroll,
    gone: f32,
    aside: f32,
    number: u32,
    others: &[(u32, Place)],
) -> f32 {
    if way.from_a_door(gone) < ONE_BY_ONE {
        return 0.0;
    }
    let (here, _) = way.at(gone);
    let near: Vec<Place> = others
        .iter()
        .filter(|it| it.0 != number && length(minus(it.1, here)) < 4.0)
        .map(|it| it.1)
        .collect();
    let is_good = |right: f32| {
        LOOKS.iter().all(|ahead| {
            let (at, (x, z)) = way.at(gone + ahead);
            let place = (at.0 - z * right, at.1 + x * right);
            near.iter().all(|other| length(minus(*other, place)) >= ROOM)
                && (right == 0.0 || way.is_free(place))
        })
    };
    // Whoever is already aside stays there until the way itself is free.
    let mut tries = PASSES.to_vec();
    tries.sort_by(|one, other| {
        let effort = |it: f32| if it == 0.0 { 0.0 } else { (it - aside).abs() + 0.1 };
        effort(*one).total_cmp(&effort(*other))
    });
    tries.into_iter().find(|it| is_good(*it)).unwrap_or(0.0)
}

/// Whether they may step on the next road, or are not in front of one.
pub(super) fn may_cross(way: &Stroll, gone: f32, pace: f32, vehicles: &[Vehicle]) -> bool {
    let Some((from, to)) = way.next_road(gone) else { return true };
    if gone >= from || from - gone > KERB {
        return true;
    }
    let (middle, _) = way.at(f32::midpoint(from, to));
    let seconds = ((to - gone) / pace + 1.0).min(CROSSES_IN);
    let half = (to - from) / 2.0;
    !vehicles.iter().any(|it| it.reaches(middle, seconds, IN_THE_WAY.max(half.min(5.0))))
}

impl Vehicle {
    fn speed(&self) -> f32 {
        length(self.velocity)
    }

    /// How far a place is ahead of it, and how far to the right of its way.
    fn sees(&self, at: Place) -> (f32, f32) {
        let speed = self.speed().max(1e-3);
        let (x, z) = (self.velocity.0 / speed, self.velocity.1 / speed);
        let to = minus(at, self.at);
        (to.0 * x + to.1 * z, to.1 * x - to.0 * z)
    }

    fn is_a_bike(&self) -> bool {
        self.half_width < WIDEST_BIKE
    }

    /// The nearest place where someone has room beside a bike that hardly moves.
    fn beside(&self, at: Place) -> Place {
        let away = minus(at, self.at);
        let metres = length(away);
        let (x, z) = if metres > 1e-3 { (away.0 / metres, away.1 / metres) } else { (1.0, 0.0) };
        (self.at.0 + x * PUSHES, self.at.1 + z * PUSHES)
    }

    /// Whether it comes this near to a place in so many seconds.
    fn reaches(&self, at: Place, seconds: f32, near: f32) -> bool {
        let (ahead, right) = self.sees(at);
        let speed = self.speed();
        speed > CREEPS
            && ahead > -1.0
            && ahead < speed * seconds + 1.0
            && right.abs() < self.half_width + near
    }
}

impl Member {
    /// Whether a fast bike can knock them over.
    #[must_use]
    pub fn can_fall(&self) -> bool {
        self.who.can_fall(self.number)
    }

    /// How long before a vehicle arrives they jump, in seconds. Grown-ups see a fast bike late, as
    /// everyone does who [crosses the road](crate::crossing).
    fn jumps_before(&self, vehicle: &Vehicle) -> f32 {
        let speed = vehicle.speed();
        if self.can_fall() && vehicle.is_a_bike() && speed > KNOCKS {
            JUMPS_WITHIN - too_late(speed)
        } else {
            JUMPS
        }
    }

    /// Whoever is in the way of a vehicle jumps to the nearer side of it.
    pub(super) fn watch_out(
        &mut self,
        seconds: f32,
        vehicles: &[Vehicle],
        way: Option<&Stroll>,
        stands: bool,
    ) {
        let near = |it: &&Vehicle| it.reaches(self.at, self.jumps_before(it), CLEAR);
        let Some(comes) = vehicles.iter().find(near) else {
            // Whoever stands stays aside until the bike is gone.
            let room = if self.refuge.is_some() && stands { PUSHES + COMES_BACK } else { PUSHES };
            let pushes = |it: &&Vehicle| it.is_a_bike() && length(minus(self.at, it.at)) < room;
            self.refuge = match vehicles.iter().find(pushes) {
                Some(bike) => Some((bike.beside(self.at), STAYS_AWAY)),
                None => self.refuge.map(|it| (it.0, it.1 - seconds)).filter(|it| it.1 > 0.0),
            };
            return;
        };
        let (_, right) = comes.sees(self.at);
        let speed = comes.speed();
        let (x, z) = (comes.velocity.0 / speed, comes.velocity.1 / speed);
        let beside = |side: f32| {
            let out = side * (comes.half_width + CLEAR + 0.3) - right;
            (self.at.0 - z * out, self.at.1 + x * out)
        };
        let is_free = |at: &Place| way.is_none_or(|way| way.is_free(*at));
        let first = if right < 0.0 { -1.0 } else { 1.0 };
        let to = [first, -first].map(beside).into_iter().find(is_free);
        self.refuge = Some((to.unwrap_or(self.at), STAYS_AWAY));
    }

    /// They go on towards a place, and look this way once they are there.
    pub(super) fn follow(&mut self, place: Place, towards: Place, seconds: f32, hurry: f32) {
        let (goal, speed) = match self.refuge {
            Some((refuge, _)) => (refuge, RUNS),
            None => (place, self.who.pace() * hurry * HURRIES),
        };
        let way = minus(goal, self.at);
        let left = length(way);
        let step = speed * seconds;
        if left > step {
            let share = step / left;
            self.at = (self.at.0 + way.0 * share, self.at.1 + way.1 * share);
            self.towards = (way.0 / left, way.1 / left);
        } else {
            self.at = goal;
            if self.refuge.is_none() {
                self.towards = towards;
            }
        }
    }
}
