//! Rivers, and the wooden bridges that lead over them. Free of any engine. Lengths are in metres.

use crate::map::{Lot, smooth};

/// How deep the bed lies below the ground beside the river.
const BED: f32 = 1.5;
/// How far the water stands below that ground. It is shallow enough to walk and ride through.
const WATER: f32 = 0.95;
/// From the edge of the bed up to the ground beside it. A bike can climb it.
const BANK: f32 = 5.8;
/// Half the width of a bridge: no wider than a path needs.
pub const HALF_BRIDGE: f32 = 0.65;
/// How high the planks lie above the ground at both ends.
pub const PLANKS: f32 = 0.05;

/// A river: straight parts from one point to the next.
#[derive(Debug, Clone, PartialEq)]
pub struct River {
    /// Where it flows, from its first point to its last one.
    pub points: Vec<(f32, f32)>,
    /// Half the width of its bed.
    pub half_width: f32,
}

/// A wooden bridge, just wide enough for one bike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bridge {
    /// Its middle.
    pub at: (f32, f32),
    /// The direction across the river, with the length 1.
    pub ahead: (f32, f32),
    /// From its middle to each end.
    pub half_length: f32,
}

/// The rivers of a map, and their bridges.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rivers {
    /// The rivers.
    pub rivers: Vec<River>,
    /// The bridges.
    pub bridges: Vec<Bridge>,
}

impl River {
    /// Distance from the middle of the river.
    #[must_use]
    pub fn distance(&self, x: f32, z: f32) -> f32 {
        let parts = self.points.windows(2).map(|ends| to_a_line(ends[0], ends[1], (x, z)));
        parts.fold(f32::MAX, f32::min)
    }

    /// From the middle of the river to the level ground beside it.
    #[must_use]
    pub fn reach(&self) -> f32 {
        self.half_width + BANK
    }

    /// Where the straight way between two places crosses it first, and the direction of the
    /// shortest way over it there.
    pub(crate) fn crossed_by(&self, from: (f32, f32), to: (f32, f32)) -> Option<Bridge> {
        let way = (to.0 - from.0, to.1 - from.1);
        self.points.windows(2).find_map(|ends| {
            let (one, other) = (ends[0], ends[1]);
            let flow = (other.0 - one.0, other.1 - one.1);
            let turn = way.0 * flow.1 - way.1 * flow.0;
            if turn == 0.0 {
                return None;
            }
            let gap = (one.0 - from.0, one.1 - from.1);
            let on_the_way = (gap.0 * flow.1 - gap.1 * flow.0) / turn;
            let on_the_river = (gap.0 * way.1 - gap.1 * way.0) / turn;
            let both = (0.0..=1.0).contains(&on_the_way) && (0.0..=1.0).contains(&on_the_river);
            let at = (from.0 + way.0 * on_the_way, from.1 + way.1 * on_the_way);
            let length = flow.0.hypot(flow.1).copysign(turn);
            let ahead = (flow.1 / length, -flow.0 / length);
            both.then_some(Bridge { at, ahead, half_length: self.reach() + 1.0 })
        })
    }
}

impl Bridge {
    /// Its two ends, the one that is met first along [`ahead`](Self::ahead) first.
    #[must_use]
    pub fn ends(&self) -> [(f32, f32); 2] {
        [-1.0, 1.0].map(|side| self.point(side * self.half_length))
    }

    /// The place this far from its middle, along it.
    #[must_use]
    pub fn point(&self, along: f32) -> (f32, f32) {
        (self.at.0 + self.ahead.0 * along, self.at.1 + self.ahead.1 * along)
    }

    /// The ground below it.
    #[must_use]
    pub fn area(&self) -> Lot {
        Lot::around(self.at, (HALF_BRIDGE, self.half_length), self.ahead)
    }

    /// Distance to its planks. It is 0 on them.
    #[must_use]
    pub fn distance(&self, x: f32, z: f32) -> f32 {
        let [one, other] = self.ends();
        (to_a_line(one, other, (x, z)) - HALF_BRIDGE).max(0.0)
    }
}

impl Rivers {
    /// How far the ground goes down towards the bed of a river.
    #[must_use]
    pub fn drop(&self, x: f32, z: f32) -> f32 {
        let drops = self.rivers.iter().map(|river| {
            BED * (1.0 - smooth(river.half_width * 0.5, river.reach(), river.distance(x, z)))
        });
        drops.fold(0.0, f32::max)
    }

    /// The height of the water.
    #[must_use]
    pub fn water(&self) -> f32 {
        -WATER
    }

    /// How deep the water is, or 0 on dry ground.
    #[must_use]
    pub fn depth(&self, x: f32, z: f32) -> f32 {
        (self.drop(x, z) - WATER).max(0.0)
    }

    /// Whether a river is closer than this to a place, counted from the level ground beside it.
    #[must_use]
    pub fn is_near(&self, x: f32, z: f32, metres: f32) -> bool {
        self.rivers.iter().any(|river| river.distance(x, z) < river.reach() + metres)
    }

    /// Distance to the nearest planks.
    #[must_use]
    pub fn to_a_bridge(&self, x: f32, z: f32) -> f32 {
        self.bridges.iter().map(|bridge| bridge.distance(x, z)).fold(f32::MAX, f32::min)
    }
}

/// Distance from a place to the straight line between two points.
fn to_a_line(one: (f32, f32), other: (f32, f32), (x, z): (f32, f32)) -> f32 {
    let along = (other.0 - one.0, other.1 - one.1);
    let square = along.0 * along.0 + along.1 * along.1;
    let share = ((x - one.0) * along.0 + (z - one.1) * along.1) / square.max(f32::MIN_POSITIVE);
    let share = share.clamp(0.0, 1.0);
    (x - one.0 - along.0 * share).hypot(z - one.1 - along.1 * share)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn along_x() -> River {
        River { points: vec![(-50.0, 0.0), (50.0, 0.0)], half_width: 4.0 }
    }

    #[test]
    fn a_bridge_reaches_level_ground_on_both_sides() {
        let river = along_x();
        let bridge = river.crossed_by((-5.0, -30.0), (5.0, 30.0)).expect("the way crosses it");
        assert_eq!((bridge.at, bridge.ahead), ((0.0, 0.0), (0.0, 1.0)));
        let rivers = Rivers { rivers: vec![river], bridges: vec![bridge] };
        for (x, z) in bridge.ends() {
            assert_eq!(rivers.drop(x, z), 0.0);
        }
        assert!(rivers.depth(0.0, 0.0) > 0.4);
        assert_eq!(rivers.to_a_bridge(0.5, 3.0), 0.0);
    }

    #[test]
    fn a_bridge_points_the_way_that_asks_for_it() {
        let bridge = along_x().crossed_by((0.0, 30.0), (0.0, -30.0)).expect("the way crosses it");
        assert_eq!(bridge.ahead, (0.0, -1.0));
        assert_eq!(along_x().crossed_by((0.0, 30.0), (0.0, 10.0)), None);
    }

    #[test]
    fn a_bike_can_climb_the_bank() {
        let rivers = Rivers { rivers: vec![along_x()], bridges: Vec::new() };
        for step in 0..100u8 {
            let z = f32::from(step) / 10.0;
            let slope = (rivers.drop(0.0, z) - rivers.drop(0.0, z + 0.1)) / 0.1;
            assert!(slope < 0.4, "{slope} at {z}");
        }
    }
}
