//! Where each map lies in the country, in metres. Zero is the middle of the large town, `x` goes to
//! the east and `z` to the south.
//!
//! Each map keeps its own metres. Some are also turned in the country, so that a road goes straight on
//! through every gate: both of its ends are the same point here, and look in opposite directions.

use crate::{map::Lot, region::Region};

/// A point, `x` before `z`.
type Point = (f32, f32);

/// How a map lies in the country.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Laid {
    /// Where the zero of the map is.
    pub at: Point,
    /// How far the map is turned, in radians: from the east to the south.
    pub turn: f32,
}

impl Laid {
    /// How the metres of the country lie in themselves.
    pub(crate) const COUNTRY: Self = Self { at: (0.0, 0.0), turn: 0.0 };

    /// This place of the map, in the country.
    #[must_use]
    pub fn out(self, place: Point) -> Point {
        let (x, z) = self.turned(place);
        (x + self.at.0, z + self.at.1)
    }

    /// This place of the country, on the map.
    #[must_use]
    pub fn back(self, (x, z): Point) -> Point {
        Self { turn: -self.turn, ..self }.turned((x - self.at.0, z - self.at.1))
    }

    /// The same map as it lies on another one, in the metres of that one.
    #[must_use]
    pub fn seen_from(self, other: Self) -> Self {
        Self { at: other.back(self.at), turn: self.turn - other.turn }
    }

    /// This direction of the country, on the map.
    #[must_use]
    pub fn turned_back(self, ahead: Point) -> Point {
        Self { turn: -self.turn, ..self }.turned(ahead)
    }

    /// This direction on the map, in the country.
    #[must_use]
    pub fn turned(self, (x, z): Point) -> Point {
        let (sin, cos) = self.turn.sin_cos();
        (x * cos - z * sin, x * sin + z * cos)
    }

    /// This lot of the map, in the country.
    pub(crate) fn lot(self, lot: &Lot) -> Lot {
        let (width, depth) = lot.size();
        let half = (width / 2.0, depth / 2.0);
        Lot::around(self.out(lot.middle()), half, self.turned(lot.ahead()))
    }
}

impl Region {
    /// Where this map lies. Whoever moves a gate also changes the numbers here: the test
    /// `a_road_goes_straight_on_through_every_gate` says the new ones.
    #[must_use]
    pub fn laid(self) -> Laid {
        let (at, turn) = match self {
            Self::LargeTown => ((0.0, 0.0), 0.0),
            Self::FirstRoad => ((2_047.91, -1_859.41), -0.0447),
            Self::MountainTown => ((3_608.98, -2_458.01), 1.1175),
            Self::SecondRoad => ((4_610.17, -1_800.01), 0.6211),
            Self::MarketTown => ((5_236.59, -269.67), -2.2354),
            Self::ForestVillage => ((2_369.07, 216.46), 3.0969),
            Self::SlopeTown => ((1_374.33, -2_831.74), -0.1744),
            Self::LakeTown => ((4_421.51, 1_225.0), 0.9882),
        };
        Laid { at, turn }
    }

    /// How high the zero of this map lies above the sea, in metres. Each map counts its heights from its
    /// own zero, so that both sides of a gate meet: the test `the_ground_of_two_maps_meets_at_their_gate`
    /// says the new numbers.
    #[must_use]
    pub fn zero(self) -> f32 {
        match self {
            // The town rises from the road of the coast.
            Self::MountainTown => -15.0,
            Self::SecondRoad | Self::MarketTown => 23.0,
            // The lake lies on the high plateau above the market.
            Self::LakeTown => 78.0,
            Self::LargeTown | Self::FirstRoad | Self::ForestVillage | Self::SlopeTown => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{map::Map, region::Gate};

    const SEED: u32 = 21;
    /// Two maps may share the ground this close to their gate, in metres: a road ends a little inside.
    const AT_THE_GATE: f32 = 150.0;
    fn away(one: Point, other: Point) -> f32 {
        (one.0 - other.0).hypot(one.1 - other.1)
    }

    /// Where a map with this gate lies when its road goes on from a gate at `end`, and leaves that
    /// other map in the direction `on`.
    fn joined(end: Point, on: Point, gate: &Gate) -> Laid {
        use std::f32::consts::{PI, TAU};
        let turn = on.1.atan2(on.0) - gate.inwards.1.atan2(gate.inwards.0);
        let laid = Laid { at: (0.0, 0.0), turn: (turn + PI).rem_euclid(TAU) - PI };
        let (x, z) = laid.turned(gate.at);
        Laid { at: (end.0 - x, end.1 - z), ..laid }
    }

    #[test]
    fn a_place_of_the_country_leads_back_to_its_place_on_the_map() {
        for laid in Region::ALL.map(Region::laid) {
            assert!(away(laid.back(laid.out((300.0, -700.0))), (300.0, -700.0)) < 0.01);
        }
        // North of a map that is turned to the right by a quarter is in the east.
        let laid = Laid { at: (10.0, 20.0), turn: std::f32::consts::FRAC_PI_2 };
        assert!(away(laid.out((0.0, -5.0)), (15.0, 20.0)) < 0.01);
    }

    #[test]
    fn the_ground_of_two_maps_meets_at_their_gate() {
        let maps = Region::ALL.map(|region| Map::of(region, SEED));
        for map in &maps {
            for gate in &map.gates {
                let there = maps.iter().find(|it| it.region == gate.to).expect("a map");
                let back = there.gate_to(map.region).expect("a gate back");
                let high = |map: &Map, at: Point| map.region.zero() + map.lifts(at.0, at.1);
                let (here, there) = (high(map, gate.at), high(there, back.at));
                let name = map.region;
                assert!(
                    (here - there).abs() < 0.02,
                    "{name:?} at {here}, {:?} at {there}",
                    gate.to
                );
            }
        }
    }

    #[test]
    fn a_road_goes_straight_on_through_every_gate() {
        let maps = Region::ALL.map(|region| Map::of(region, SEED));
        for map in &maps {
            let laid = map.region.laid();
            for gate in &map.gates {
                let there = maps.iter().find(|it| it.region == gate.to).unwrap();
                let back = there.gate_to(map.region).unwrap();
                let (x, z) = laid.turned(gate.inwards);
                let wanted = joined(laid.out(gate.at), (-x, -z), back);
                let other = gate.to.laid();
                let gap = away(other.out(back.at), laid.out(gate.at));
                let (to_x, to_z) = other.turned(back.inwards);
                let bend = (z * to_x - x * to_z).atan2(-x * to_x - z * to_z).to_degrees();
                assert!(
                    gap < 0.05 && bend.abs() < 0.1,
                    "from {:?} to {:?}: {gap} m apart, a bend of {bend} degrees. This fits: {wanted:?}",
                    map.region,
                    gate.to,
                );
            }
        }
    }

    /// Places on the ground of this map, at every 20 metres.
    fn places(map: &Map) -> impl Iterator<Item = Point> {
        const STEP: f32 = 20.0;
        map.ground.iter().flat_map(|area| {
            let (width, depth) = area.size();
            let steps = |metres: f32| 0..(metres / STEP) as u16;
            let middle = |low: f32, step: u16| low + (f32::from(step) + 0.5) * STEP;
            steps(width).flat_map(move |column| {
                steps(depth).map(move |row| (middle(area.low.0, column), middle(area.low.1, row)))
            })
        })
    }

    #[test]
    fn no_two_maps_lie_on_each_other() {
        let maps = Region::ALL.map(|region| Map::of(region, SEED));
        let mut pairs = Vec::new();
        for (number, one) in maps.iter().enumerate() {
            let laid = one.region.laid();
            for other in &maps[number + 1..] {
                let gate = one.gate_to(other.region).map(|gate| gate.at);
                let shared = places(one).any(|place| {
                    let (x, z) = other.region.laid().back(laid.out(place));
                    gate.is_none_or(|gate| away(gate, place) > AT_THE_GATE)
                        && other.ground.iter().any(|area| area.contains(x, z))
                });
                pairs.extend(shared.then_some((one.region, other.region)));
            }
        }
        assert_eq!(pairs, []);
    }
}
