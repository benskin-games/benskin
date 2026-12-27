//! The hills under the uneven ground, and the rivers and bridges that go up and down with them.

use super::{Nearby, Relief};
use crate::{
    map::{Area, Behind, Hill, Map},
    water::{Bridge, Cell, Waters},
};

/// The ground off the roads is flat over this many metres on a hill, along `x` and along `z`.
pub const FLAT: f32 = 10.0;

impl Relief {
    /// The same ground, with the one of each map behind the gates of `map`, out of what `of` finds.
    #[must_use]
    pub fn and_behind(self, map: &Map, of: impl Fn(&Map) -> Self) -> Self {
        let nearby = self.nearby.map(|_| Nearby::default());
        Self { behind: Behind::of(map, of), nearby, ..self }
    }

    /// The same ground on these hills.
    #[must_use]
    pub fn on_hills(self, hills: Vec<Hill>) -> Self {
        Self { hills, nearby: self.nearby.map(|_| Nearby::default()), ..self }
    }

    /// Only the hills of this ground: smooth, without any hole or bump.
    #[must_use]
    pub fn smooth(&self) -> Self {
        let hills = Self::flat().on_hills(self.hills.clone());
        let behind = self.behind.each(Self::smooth);
        Self { waters: self.waters.clone(), land: self.land.clone(), behind, ..hills }
    }

    /// How far the hills lift the ground here, in metres. Everything uneven comes on top.
    #[must_use]
    pub fn lifted(&self, x: f32, z: f32) -> f32 {
        self.behind.mixed_heights((x, z), || self.own_lifted(x, z), |it, x, z| it.lifted(x, z))
    }

    pub(super) fn own_lifted(&self, x: f32, z: f32) -> f32 {
        let land = self.land.as_ref().map_or(0.0, |land| land.lifts(x, z));
        land + self.hills.iter().map(|hill| hill.lifts(x, z)).sum::<f32>()
    }

    /// The same on the ground as it is built off the roads: flat triangles, [`FLAT`] metres wide. The
    /// banks and the water lie on them, so that no gap opens to the ground beside.
    #[must_use]
    pub fn lifted_flat(&self, x: f32, z: f32) -> f32 {
        if self.is_level() {
            return 0.0;
        }
        let (low_x, low_z) = ((x / FLAT).floor() * FLAT, (z / FLAT).floor() * FLAT);
        let (right, down) = ((x - low_x) / FLAT, (z - low_z) / FLAT);
        let at = |right: f32, down: f32| self.lifted(low_x + right * FLAT, low_z + down * FLAT);
        let (beside, next) = (at(1.0, 0.0), at(0.0, 1.0));
        let (corner, right, down) = if right + down <= 1.0 {
            (at(0.0, 0.0), right, down)
        } else {
            // Seen from the other corner, the two sides change places.
            let last = at(1.0, 1.0);
            return last + (next - last) * (1.0 - right) + (beside - last) * (1.0 - down);
        };
        corner + (beside - corner) * right + (next - corner) * down
    }

    /// The ground of a square, cut along these waters. The heights do not count the hill:
    /// [`Relief::lifted_flat`] comes on top, and each piece is flat with it too.
    #[must_use]
    pub fn cells(&self, waters: &Waters, square: &Area) -> Vec<Cell> {
        if !self.is_hilly(square) {
            return waters.cells(square);
        }
        let steps = |from: f32, to: f32| {
            let count = ((to - from) / FLAT).round() as u16;
            (0..count).map(move |step| from + f32::from(step) * FLAT)
        };
        let columns = || steps(square.low.0, square.high.0);
        let corners =
            steps(square.low.1, square.high.1).flat_map(|z| columns().map(move |x| (x, z)));
        let parts = corners.flat_map(|(x, z)| {
            let (beside, next) = ((x + FLAT, z), (x, z + FLAT));
            [vec![(x, z), next, beside], vec![beside, next, (x + FLAT, z + FLAT)]]
        });
        waters.cells_in(square, parts.collect())
    }

    /// How a bridge lies on the hill under it.
    #[must_use]
    pub fn deck(&self, bridge: &Bridge) -> Deck {
        let level = Deck { middle: Bridge::HEIGHT, climbs: 0.0, leans: 0.0, drops: Bridge::HEIGHT };
        let (long, wide) = (bridge.half_length, bridge.half_width + Bridge::RAIL);
        let ground = |along: f32, across: f32| {
            let (x, z) = bridge.point(along, across);
            self.lifted_flat(x, z)
        };
        let sides = [(-long, -wide), (-long, wide), (long, -wide), (long, wide)];
        let [one, two, three, four] = sides.map(|(along, across)| ground(along, across));
        if [one, two, three, four].iter().all(|it| *it == 0.0) {
            return level;
        }
        let deck = Deck {
            middle: (one + two + three + four) / 4.0,
            climbs: (three + four - one - two) / (4.0 * long),
            leans: (two + four - one - three) / (4.0 * wide),
            drops: 0.0,
        };
        // Both of its ends lie on the ground or over it, also where that is not flat.
        let gaps = sides.map(|(along, across)| ground(along, across) - deck.height(along, across));
        let most = gaps.into_iter().fold(0.0, f32::max);
        let least = gaps.into_iter().fold(0.0, f32::min);
        let middle = deck.middle + most + Bridge::HEIGHT;
        Deck { middle, drops: most - least + Bridge::HEIGHT, ..deck }
    }

    /// The height of a bank or of a bed here: 0 where the ground has no water near it.
    #[must_use]
    pub fn bed(&self, x: f32, z: f32) -> f32 {
        self.waters.bed(x, z)
    }

    /// How steep the hills are here for whoever goes along the unit vector `towards`, as a share:
    /// positive when it climbs. The bumps of the road do not count.
    #[must_use]
    pub fn steep(&self, x: f32, z: f32, towards: (f32, f32)) -> f32 {
        if self.is_level() {
            return 0.0;
        }
        rise((x, z), towards, |x, z| self.lifted(x, z))
    }

    /// The same for a rider, who also climbs out of a brook.
    #[must_use]
    pub fn steep_with_banks(&self, x: f32, z: f32, towards: (f32, f32)) -> f32 {
        self.steep(x, z, towards) + rise((x, z), towards, |x, z| self.bed(x, z))
    }

    /// Angle at which something `length` long rests on the ground, in radians: positive when it
    /// climbs. It is centred at `x`, `z` and points along the unit vector `towards`.
    #[must_use]
    pub fn climb(&self, x: f32, z: f32, towards: (f32, f32), length: f32) -> f32 {
        let (ahead_x, ahead_z) = (towards.0 * length / 2.0, towards.1 * length / 2.0);
        let rise = self.height(x + ahead_x, z + ahead_z) - self.height(x - ahead_x, z - ahead_z);
        (rise / length).atan()
    }

    /// Whether the ground of `area` is anywhere higher or lower than zero, apart from its bumps.
    #[must_use]
    pub fn is_hilly(&self, area: &Area) -> bool {
        self.hills.iter().any(|hill| hill.touches(area))
            || self.land.as_ref().is_some_and(|land| land.touches(area))
            || self
                .behind
                .parts(area)
                .any(|(join, it, area)| join.rise() != 0.0 || it.is_hilly(&area))
    }

    fn is_level(&self) -> bool {
        self.hills.is_empty() && self.land.is_none() && self.behind.is_empty()
    }
}

/// How a bridge lies: level, but on a hill, where it goes on with the slope.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deck {
    /// The height of its middle, in metres.
    pub middle: f32,
    /// How much it climbs along its street, for each metre.
    pub climbs: f32,
    /// How much it rises to the right, for each metre.
    pub leans: f32,
    /// How far the ground at its ends is under it, at most, in metres.
    pub drops: f32,
}

impl Deck {
    /// The height of its road this far along it from the middle, and this far on the right.
    #[must_use]
    pub fn height(&self, along: f32, across: f32) -> f32 {
        self.middle + self.climbs * along + self.leans * across
    }
}

/// How much `height` rises around a place, as a share of the way along the unit vector `towards`.
fn rise((x, z): (f32, f32), towards: (f32, f32), height: impl Fn(f32, f32) -> f32) -> f32 {
    const REACH: f32 = 0.5;
    let at = |far: f32| height(x + towards.0 * far, z + towards.1 * far);
    (at(REACH) - at(-REACH)) / (2.0 * REACH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::Region;

    /// The town whose brooks run down through its streets.
    fn town() -> (Map, Relief) {
        let map = Map::of(Region::MountainTown, 21).alone().clone();
        let relief = Relief::of(&map);
        (map, relief)
    }

    #[test]
    fn a_bridge_leans_with_its_hill_and_no_end_of_it_is_under_the_ground() {
        let (map, relief) = town();
        assert!(map.waters.bridges.len() > 10);
        for bridge in &map.waters.bridges {
            let deck = relief.deck(bridge);
            for along in [-bridge.half_length, bridge.half_length] {
                for across in [-bridge.half_width, 0.0, bridge.half_width] {
                    let (x, z) = bridge.point(along, across);
                    let over = deck.height(along, across) - relief.lifted_flat(x, z);
                    assert!((0.0..0.5).contains(&over), "{over} m over the ground at {x}, {z}");
                }
            }
        }
    }

    #[test]
    fn the_ground_cut_on_a_hill_covers_its_square_once() {
        let (map, relief) = town();
        for square in map.waters.squares() {
            let size = |cell: &Cell| {
                let next = cell.corners.iter().cycle().skip(1);
                let sides = cell.corners.iter().zip(next);
                sides.map(|(one, two)| one[2] * two[0] - one[0] * two[2]).sum::<f32>() / 2.0
            };
            let covered: f32 = relief.cells(&map.waters, square).iter().map(size).sum();
            let (wide, long) = (square.high.0 - square.low.0, square.high.1 - square.low.1);
            assert!((covered - wide * long).abs() < 1.0, "{covered} m² of {wide} x {long}");
        }
    }
}
