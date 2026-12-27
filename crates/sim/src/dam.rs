//! The dam that a minister of Ashia opened before anyone built it. Two pieces of wall and three posts
//! stand where the great river leaves its lake, and the river flows on between them.

use crate::{
    map::{Lot, Map},
    region::Region,
};

/// An unfinished dam across a river.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dam {
    /// Its middle, over the river.
    pub at: (f32, f32),
    /// Down the river, with the length 1.
    pub ahead: (f32, f32),
}

/// A block of concrete of a dam. Sideways is to the right of who looks down the river.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    /// From where to where it goes sideways from the middle of the dam, in metres.
    pub across: (f32, f32),
    /// How high it is over the ground, in metres.
    pub top: f32,
    /// How far it goes up and down the river from the crest, in metres.
    pub half: f32,
}

const fn block(from: f32, to: f32, top: f32, half: f32) -> Block {
    Block { across: (from, to), top, half }
}

impl Dam {
    /// How deep all of it stands in the ground and in the bed of the river, in metres.
    pub const FOOT: f32 = -4.4;
    /// What the workers finished: steps on both banks, and three posts in the water.
    pub const BLOCKS: [Block; 8] = [
        block(-24.0, -13.5, 3.2, 1.2),
        block(-13.5, -9.0, 1.6, 1.2),
        block(-4.7, -3.5, 3.4, 2.0),
        block(-0.6, 0.6, 5.2, 2.0),
        block(3.5, 4.7, 2.2, 2.0),
        block(8.5, 12.0, 2.4, 1.2),
        block(12.0, 16.5, 4.2, 1.2),
        block(16.5, 22.0, 5.8, 1.2),
    ];
    /// The middle of the sign beside the path: to the right of who looks down the river, and up it.
    pub const SIGN: (f32, f32) = (27.3, -4.5);
    /// How far the sign is turned towards who comes from the lake, in radians.
    pub const SIGN_TURNS: f32 = 0.4;
    /// How wide the sign is, how high its upper edge is, and how thick it is, in metres.
    pub const SIGN_SIZE: (f32, f32, f32) = (2.6, 2.75, 0.12);
    /// The end of the works is always this many days away.
    const SOON: u32 = 3;
    /// How far the cleared ground goes sideways, and up and down the river, in metres.
    const CLEARED: (f32, f32) = (-26.0, 34.0);
    const CLEARED_HALF: f32 = 14.0;
    /// Where it stands on the first road: at the western end of the lake.
    const ON_THE_FIRST_ROAD: Self = Self { at: (-612.0, 979.0), ahead: (-0.839, -0.544) };

    /// The dam that a player on this map can see, also behind a gate.
    #[must_use]
    pub fn of(map: &Map) -> Option<Self> {
        let dam = Self::ON_THE_FIRST_ROAD;
        if map.region == Region::FirstRoad {
            return Some(dam);
        }
        let (join, _) = map.joins().find(|(_, there)| there.region == Region::FirstRoad)?;
        let laid = join.laid();
        let dam = Self { at: laid.out(dam.at), ahead: laid.turned(dam.ahead) };
        map.has_ground(dam.at.0, dam.at.1).then_some(dam)
    }

    /// The day on which the sign promises the end of the works, for who reads it on this day of the
    /// game. It goes back by one day each night, so nobody ever sees it come.
    #[must_use]
    pub fn promised(day: u32) -> u32 {
        day.saturating_add(Self::SOON)
    }

    /// The ground under one of its blocks.
    #[must_use]
    pub fn lot(&self, block: &Block) -> Lot {
        self.across(block.across, block.half)
    }

    /// The ground that the workers cleared, up to the path: nothing high grows there yet.
    #[must_use]
    pub fn site(&self) -> Lot {
        let (from, to) = Self::CLEARED;
        self.across((from, to), Self::CLEARED_HALF)
    }

    fn across(&self, (from, to): (f32, f32), half: f32) -> Lot {
        let (x, z) = self.ahead;
        let right = (-z, x);
        let aside = f32::midpoint(from, to);
        let middle = (self.at.0 + right.0 * aside, self.at.1 + right.1 * aside);
        Lot::around(middle, ((to - from) / 2.0, half), right)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn it_stands_across_the_river_and_leaves_the_path_free() {
        let map = Map::of(Region::FirstRoad, 21);
        let dam = Dam::of(&map).unwrap();
        let (x, z) = dam.at;
        assert!(map.waters.depth(x, z) > 2.0, "its middle is over deep water");
        for end in [Dam::BLOCKS[0], Dam::BLOCKS[7]] {
            let (x, z) = dam.lot(&end).middle();
            assert_eq!(map.waters.bed(x, z), 0.0, "each end stands on dry ground");
        }
        for block in &Dam::BLOCKS {
            let lot = dam.lot(block);
            for street in &map.streets {
                let (x, z) = lot.middle();
                let place = street.locate(x, z);
                let away = place.across.abs().max(place.beyond) - lot.size().0 / 2.0;
                assert!(away > 5.0, "{away} m from a street");
            }
            assert!(map.buildings().iter().all(|it| !it.area.overlaps(lot)));
        }
    }

    #[test]
    fn a_swimmer_and_the_river_get_through() {
        let mut ends: Vec<_> = Dam::BLOCKS.iter().map(|it| it.across).collect();
        ends.sort_by(|one, other| one.0.total_cmp(&other.0));
        let gaps = ends.windows(2).map(|two| two[1].0 - two[0].1);
        assert_eq!(gaps.filter(|gap| *gap > 2.0).count(), 4);
    }

    #[test]
    fn who_looks_through_a_gate_sees_it_in_the_same_river() {
        let road = Arc::new(Map::of(Region::FirstRoad, 21));
        let mut seen = Vec::new();
        for gate in &road.gates {
            let map = Map::of(gate.to, 21).beside(std::slice::from_ref(&road));
            let map = map.shown();
            let Some(dam) = Dam::of(map) else { continue };
            assert!(map.waters.depth(dam.at.0, dam.at.1) > 2.0, "{:?}", gate.to);
            let (x, z) = dam.lot(&Dam::BLOCKS[7]).middle();
            assert_eq!(map.waters.bed(x, z), 0.0, "{:?}", gate.to);
            seen.push(gate.to);
        }
        assert_eq!(seen, [Region::LargeTown]);
    }

    #[test]
    fn the_promised_day_never_comes() {
        for day in 1..400 {
            assert!(Dam::promised(day) > day);
            assert_eq!(Dam::promised(day + 1), Dam::promised(day) + 1);
        }
    }

    #[test]
    fn the_sign_stands_on_dry_ground_beside_the_path() {
        let map = Map::of(Region::FirstRoad, 21);
        let dam = Dam::of(&map).unwrap();
        let ((aside, up), (wide, ..)) = (Dam::SIGN, Dam::SIGN_SIZE);
        let (ahead, right) = (dam.ahead, (-dam.ahead.1, dam.ahead.0));
        let (sine, cosine) = Dam::SIGN_TURNS.sin_cos();
        for end in [-wide / 2.0, wide / 2.0] {
            let (aside, up) = (aside + end * cosine, up - end * sine);
            let x = dam.at.0 + right.0 * aside - ahead.0 * up;
            let z = dam.at.1 + right.1 * aside - ahead.1 * up;
            assert_eq!(map.waters.bed(x, z), 0.0);
            let from_edge = |street: &crate::map::Street| {
                let place = street.locate(x, z);
                place.across.abs().max(place.beyond) - street.half_width
            };
            let nearest = map.streets.iter().map(from_edge).fold(f32::MAX, f32::min);
            assert!((0.8..6.0).contains(&nearest), "{nearest} m from the path");
            let away = |other: (f32, f32)| (other.0 - x).hypot(other.1 - z);
            assert!(map.objects().iter().all(|it| away(it.at) > it.kind.room()));
        }
    }
}
