//! A bridge: where it lies, how wide it is and what it is made of.

use super::{
    River,
    course::{Point, length},
};
use crate::map::{Lot, Street};

/// Each end lies at least this far on level ground, in metres.
const RESTS_ON: f32 = 0.4;
/// The river is at most as wide under a bridge as so close to it, in metres.
const WIDE_NEAR: f32 = 14.0;
/// A bridge at one of the places with paving stones is this close to it, in metres.
const NEAR_THE_PLACE: f32 = 30.0;

/// Half the width of the bridge of a path, between its rails: enough for one bike.
const ON_A_PATH: f32 = 0.8;

/// What a bridge is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BridgeKind {
    /// Planks on beams and posts, for a track of earth.
    Wood,
    /// Paving stones on arches of stone.
    Paving,
    /// Asphalt on beams of concrete, for a good road.
    Tar,
}

impl BridgeKind {
    /// All of them.
    pub const ALL: [Self; 3] = [Self::Wood, Self::Paving, Self::Tar];

    /// What people build where a street like this crosses a river.
    fn of(street: &Street) -> Self {
        match street.quality {
            _ if street.paving => Self::Paving,
            0.6.. => Self::Tar,
            0.3.. => Self::Paving,
            _ => Self::Wood,
        }
    }

    /// Half the width of what one can ride on, between the rails, where a street crosses.
    #[must_use]
    pub fn half_width(self) -> f32 {
        match self {
            Self::Wood => 1.9,
            Self::Paving => 3.4,
            Self::Tar => 4.6,
        }
    }

    /// How high its rails stand over what one rides on.
    #[must_use]
    pub fn rails(self) -> f32 {
        match self {
            Self::Wood => 0.95,
            Self::Paving => 0.75,
            Self::Tar => 0.9,
        }
    }
}

/// A bridge. It is level, and starts and ends on level ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bridge {
    /// Its middle.
    pub at: (f32, f32),
    /// The direction of its street, with the length 1.
    pub ahead: (f32, f32),
    /// From its middle to each end: one of [`Bridge::HALF_LENGTHS`], or more.
    pub half_length: f32,
    /// Half the width of what one can ride on, between its rails.
    pub half_width: f32,
    /// What it is made of.
    pub kind: BridgeKind,
}

/// Where a street crosses a river, and where the river flows there.
pub(super) fn crossing(river: &River, street: &Street) -> Option<(Point, Point)> {
    let way = (street.to.0 - street.from.0, street.to.1 - street.from.1);
    river.points().windows(2).find_map(|ends| {
        let flow = (ends[1].0 - ends[0].0, ends[1].1 - ends[0].1);
        let turn = way.0 * flow.1 - way.1 * flow.0;
        if turn == 0.0 {
            return None;
        }
        let gap = (ends[0].0 - street.from.0, ends[0].1 - street.from.1);
        let on_the_way = (gap.0 * flow.1 - gap.1 * flow.0) / turn;
        let on_the_river = (gap.0 * way.1 - gap.1 * way.0) / turn;
        let both = (0.0..=1.0).contains(&on_the_way) && (0.0..1.0).contains(&on_the_river);
        both.then_some((street.point(street.length() * on_the_way, 0.0), flow))
    })
}

impl Bridge {
    /// How high it lies over the ground at both ends.
    pub const HEIGHT: f32 = 0.03;
    /// Bridges come in these lengths, half of each. Each has its own model.
    pub const HALF_LENGTHS: [f32; 3] = [5.2, 9.2, 13.0];
    /// How wide each of its rails is.
    pub const RAIL: f32 = 0.2;

    /// The bridge of a street over a river, where the two cross.
    pub(super) fn over(river: &River, street: &Street, paved: &[Point]) -> Option<Self> {
        let (at, flow) = crossing(river, street)?;
        let has_stones = paved.iter().any(|place| length(*place, at) < NEAR_THE_PLACE);
        let (kind, half_width) = if street.is_path() {
            (BridgeKind::Wood, ON_A_PATH)
        } else {
            let kind = if has_stones { BridgeKind::Paving } else { BridgeKind::of(street) };
            (kind, kind.half_width())
        };
        // A bridge that crosses at a slant is longer, and its corners even more.
        let ahead = street.ahead();
        let long = flow.0.hypot(flow.1);
        let straight = (ahead.0 * flow.1 - ahead.1 * flow.0).abs() / long;
        let slant = (ahead.0 * flow.0 + ahead.1 * flow.1).abs() / long;
        let needed = (river.reach_near(at, WIDE_NEAR) + (half_width + Self::RAIL) * slant)
            / straight
            + RESTS_ON;
        let half_length = Self::HALF_LENGTHS.into_iter().find(|it| *it >= needed).unwrap_or(needed);
        Some(Self { at, ahead, half_length, half_width, kind })
    }

    /// The ground under it, with its rails.
    #[must_use]
    pub fn area(&self) -> Lot {
        let half = (self.half_length, self.half_width + Self::RAIL);
        Lot::around(self.at, half, self.ahead)
    }

    /// The place this far along it from its middle, and this far on its right.
    #[must_use]
    pub fn point(&self, along: f32, across: f32) -> Point {
        let ((x, z), (ahead_x, ahead_z)) = (self.at, self.ahead);
        (x + along * ahead_x - across * ahead_z, z + along * ahead_z + across * ahead_x)
    }

    /// How far along it from its middle a place is, and how far on its right.
    #[must_use]
    pub fn locate(&self, x: f32, z: f32) -> Point {
        let ((at_x, at_z), (ahead_x, ahead_z)) = (self.at, self.ahead);
        let (x, z) = (x - at_x, z - at_z);
        (x * ahead_x + z * ahead_z, z * ahead_x - x * ahead_z)
    }

    /// The ground under each of its two rails.
    #[must_use]
    pub fn rails(&self) -> [Lot; 2] {
        [-1.0, 1.0].map(|side| {
            let across = side * (self.half_width + Self::RAIL / 2.0);
            Lot::around(self.point(0.0, across), (self.half_length, Self::RAIL / 2.0), self.ahead)
        })
    }
}
