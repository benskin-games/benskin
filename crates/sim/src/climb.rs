//! How long it takes to get on a bike and off it, and the way to its side.
//!
//! Places are seen from the middle of the bike, as `x` to its right and `z` to its back, in metres.

use crate::{bike_kind::BikeKind, hurry::Hurry};

/// How far beside the bike someone stands before they get on, and after they got off, in metres.
pub const BESIDE: f32 = 0.75;
/// Someone this near to that place is there, in metres.
const THERE: f32 = 0.15;
/// Something is in the way of someone who walks for longer, in seconds. They get on from where they are.
const WALKS_AT_MOST: f32 = 6.0;
/// Nobody walks around a bike nearer to its middle than this, in metres.
pub const AROUND: f32 = 1.6;
/// Someone who is this much nearer to the bike than its side is still past it, in metres.
const PAST: f32 = 0.3;
/// How long the driver needs, in seconds.
const DRIVER: f32 = 1.3;

/// The room that people need around a bike to get on it, from its middle, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    /// How far beside it they stand.
    pub beside: f32,
    /// How far from it they go around it.
    pub around: f32,
    /// How far behind its middle the clients get in, when it has a door. Without one, they get on beside
    /// their seat.
    pub door: Option<f32>,
    /// How much of the usual time a client needs to get in or out.
    pub takes: f32,
}

impl Room {
    /// A bike with two wheels.
    pub const BIKE: Self = Self { beside: BESIDE, around: AROUND, door: None, takes: 1.0 };
    /// A tricycle with a cabin.
    pub const CABIN: Self = Self { beside: 1.0, around: 2.1, door: Some(0.75), takes: 1.0 };
    /// A tricycle with a box. Its client climbs in over the edge, right behind the driver.
    pub const BOX: Self = Self { beside: 1.05, around: 2.7, door: Some(0.84), takes: 1.6 };

    /// The room around this kind of bike.
    #[must_use]
    pub fn of(kind: BikeKind) -> Self {
        match kind {
            BikeKind::Keke => Self::CABIN,
            BikeKind::Cargo => Self::BOX,
            BikeKind::Taxi | BikeKind::Trail | BikeKind::Scooter | BikeKind::Giant => Self::BIKE,
        }
    }
}

/// A side of the bike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Where most riders get on.
    Left,
    /// The side of the brake pedal.
    Right,
}

impl Side {
    /// The side where someone at `x` is. In the middle, they take the left.
    #[must_use]
    pub fn of(x: f32) -> Self {
        if x > 0.0 { Self::Right } else { Self::Left }
    }

    /// 1 on the right, and -1 on the left.
    #[must_use]
    pub fn sign(self) -> f32 {
        match self {
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }
}

/// What someone does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Now {
    /// They walk to the side of the bike.
    Comes,
    GetsOn,
    GetsOff,
}

/// Someone changes between their feet and a seat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Climb {
    now: Now,
    side: Side,
    /// How far the seat is behind the middle of the bike, in metres.
    seat: f32,
    room: Room,
    since: f32,
    lasts: f32,
}

/// How long someone needs who has this much time, in seconds. Without a hurry, it is the driver.
fn lasts(hurry: Option<Hurry>) -> f32 {
    match hurry {
        None => DRIVER,
        Some(Hurry::Rushed) => 1.3,
        Some(Hurry::Busy | Hurry::Ordinary) => 1.7,
        Some(Hurry::Unhurried) => 2.2,
    }
}

impl Climb {
    /// They come to this side of the bike, then get on.
    #[must_use]
    pub fn on(side: Side, seat: f32, hurry: Option<Hurry>) -> Self {
        Self { now: Now::Comes, side, seat, room: Room::BIKE, since: 0.0, lasts: lasts(hurry) }
    }

    /// They get off on this side.
    #[must_use]
    pub fn off(side: Side, seat: f32, hurry: Option<Hurry>) -> Self {
        Self { now: Now::GetsOff, side, seat, room: Room::BIKE, since: 0.0, lasts: lasts(hurry) }
    }

    /// The same around a bike that needs more room.
    #[must_use]
    pub fn around(self, room: Room) -> Self {
        Self { room, ..self }
    }

    /// The same for a client, who needs more time where they climb over an edge.
    #[must_use]
    pub fn as_a_client(self) -> Self {
        Self { lasts: self.lasts * self.room.takes, ..self }
    }

    /// The side of the bike where they stand before or after.
    #[must_use]
    pub fn side(&self) -> Side {
        self.side
    }

    /// Whether they get off, and not on.
    #[must_use]
    pub fn gets_off(&self) -> bool {
        self.now == Now::GetsOff
    }

    /// How far they are on the way from their feet, at 0, to the seat, at 1. `None` while they still
    /// walk to the bike.
    #[must_use]
    pub fn share(&self) -> Option<f32> {
        let share = (self.since / self.lasts).clamp(0.0, 1.0);
        match self.now {
            Now::Comes => None,
            Now::GetsOn => Some(share),
            Now::GetsOff => Some(1.0 - share),
        }
    }

    /// Where someone at this place walks next. They never walk through the bike: one who comes from
    /// the other side goes around its back.
    #[must_use]
    pub fn next_place(&self, (x, z): (f32, f32)) -> (f32, f32) {
        let side = self.side.sign();
        let Room { beside, around, .. } = self.room;
        let spot = (side * beside, self.seat);
        if x * side >= beside - PAST {
            spot
        } else if z.abs() >= around - THERE {
            (spot.0, z)
        } else {
            (x.clamp(-beside, beside) * if x.abs() > around { 0.0 } else { 1.0 }, around)
        }
    }

    /// Goes on for a moment, for someone who stands at this place. Returns whether it is over.
    pub fn go(&mut self, (x, z): (f32, f32), seconds: f32) -> bool {
        self.since += seconds;
        if self.now != Now::Comes {
            return self.since >= self.lasts;
        }
        let away = (x - self.side.sign() * self.room.beside).hypot(z - self.seat);
        if away < THERE || self.since > WALKS_AT_MOST {
            self.now = Now::GetsOn;
            self.since = 0.0;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    /// Walks someone from this place to the seat. Returns how long it took, and how near to the bike
    /// they came, as a share of its half width and half length.
    fn walk(from: (f32, f32), side: Side) -> (f32, f32) {
        walk_around(Room::BIKE, (0.3, 0.95), from, side)
    }

    fn walk_around(room: Room, half: (f32, f32), from: (f32, f32), side: Side) -> (f32, f32) {
        let mut climb = Climb::on(side, 0.65, Some(Hurry::Ordinary)).around(room);
        let ((mut x, mut z), mut seconds, mut nearest) = (from, 0.0, f32::MAX);
        while !climb.go((x, z), STEP) {
            if climb.share().is_none() {
                let to = climb.next_place((x, z));
                let (dx, dz) = (to.0 - x, to.1 - z);
                let step = (2.0 * STEP / dx.hypot(dz).max(1e-6)).min(1.0);
                (x, z) = (x + dx * step, z + dz * step);
                nearest = nearest.min((x.abs() / half.0).max(z.abs() / half.1));
            }
            seconds += STEP;
        }
        (seconds, nearest)
    }

    #[test]
    fn whoever_is_beside_the_bike_sits_soon() {
        let (seconds, _) = walk((3.0, 0.0), Side::Right);
        assert!((1.5..3.0).contains(&seconds), "{seconds} s");
    }

    #[test]
    fn nobody_walks_through_the_bike() {
        for from in [(3.5, 0.0), (0.8, 0.0), (0.8, -0.9), (0.0, 1.8), (0.0, -1.8), (2.0, 3.0)] {
            let (seconds, nearest) = walk(from, Side::Left);
            assert!(nearest > 1.0, "through the bike from {from:?}");
            assert!(seconds < WALKS_AT_MOST, "{seconds} s from {from:?}");
        }
    }

    #[test]
    fn nobody_walks_through_the_tricycle() {
        for from in [(3.5, 0.0), (1.1, 0.5), (0.0, 2.4), (2.0, 3.0)] {
            let (seconds, nearest) = walk_around(Room::CABIN, (0.6, 1.75), from, Side::Left);
            assert!(nearest > 1.0, "through the tricycle from {from:?}");
            assert!(seconds < WALKS_AT_MOST, "{seconds} s from {from:?}");
        }
    }

    #[test]
    fn the_seat_comes_after_the_feet_and_the_other_way_around() {
        let mut on = Climb::on(Side::Left, 0.0, None);
        assert_eq!(on.share(), None);
        assert!(!on.go((-BESIDE, 0.0), STEP));
        assert_eq!(on.share(), Some(0.0));
        let mut off = Climb::off(Side::Left, 0.0, None);
        assert_eq!(off.share(), Some(1.0));
        assert!(on.go((0.0, 0.0), DRIVER) && off.go((0.0, 0.0), DRIVER));
        assert_eq!((on.share(), off.share()), (Some(1.0), Some(0.0)));
    }

    #[test]
    fn someone_with_something_in_the_way_gets_on_all_the_same() {
        let mut climb = Climb::on(Side::Left, 0.0, None);
        climb.go((5.0, 5.0), WALKS_AT_MOST + STEP);
        assert_eq!(climb.share(), Some(0.0));
    }
}
