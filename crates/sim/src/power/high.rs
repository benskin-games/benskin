//! The high voltage: a line of large pylons that brings the power from the dams, far away. It
//! passes the power station and leaves the map on the other side.
//!
//! Its wires hang over streets and houses, higher than any roof. No pylon stands on either.

use super::{POINTS, apart, branch::way, hang, length, plan::Around};
use crate::{
    map::{HALF_WIDTH, Lot, Map},
    region::Region,
};

type Point = (f32, f32);

/// Where each part of the line begins and ends. A pylon stands at each of these places, or close by.
///
/// It comes in beside the road to the other towns, turns at the factories, and goes out in the west,
/// north of the university.
const WAY: [Point; 6] = [
    (1176.0, -1050.0),
    (800.0, -1045.0),
    (560.0, -1060.0),
    (330.0, -1100.0),
    (-120.0, -1110.0),
    (-740.0, -1130.0),
];
/// The longest way from one pylon to the next.
const LONGEST: f32 = 135.0;
/// The shortest one. The line looks crowded where two stand closer.
const SHORTEST: f32 = 60.0;
/// From the middle of a pylon to the outside of its feet.
const HALF: f32 = 3.2;
/// Free ground around its feet.
const FREE: f32 = 1.0;
/// From the edge of a road to its feet. The poles of the street stand there too.
const FROM_A_ROAD: f32 = 5.0;
/// How far a pylon may stand from its place on the way, along it and aside, and the steps between.
const ALONG: (i8, f32) = (12, 4.0);
const ASIDE: (i8, f32) = (4, 3.0);
/// How far the middle of a wire hangs down, as a share of its span.
const SAG: f32 = 0.026;

/// Where the wires hang on a pylon: how far aside, and how high. Three on each side, and the earth
/// wire on the top.
pub const WIRES: [(f32, f32); 7] = [
    (-4.4, 18.15),
    (4.4, 18.15),
    (-5.4, 22.15),
    (5.4, 22.15),
    (-3.9, 26.15),
    (3.9, 26.15),
    (0.0, 32.5),
];
/// Where its four feet stand, from its middle.
pub const FEET: f32 = 2.72;

/// A pylon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pylon {
    /// The middle of its feet.
    pub at: (f32, f32),
    /// Which way the line goes on.
    pub towards: (f32, f32),
    /// How far the hills lift its lowest foot, in metres.
    pub lifted: f32,
}

impl Pylon {
    /// The ground that it takes.
    #[must_use]
    pub fn area(&self) -> Lot {
        Lot::around(self.at, (HALF, HALF), self.towards)
    }

    /// Where a wire hangs: `x`, its height above the level ground, and `z`.
    #[must_use]
    pub fn holds(&self, (aside, height): (f32, f32)) -> [f32; 3] {
        let (x, z) = self.towards;
        [self.at.0 - z * aside, self.lifted + height, self.at.1 + x * aside]
    }
}

/// The line of the high voltage.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HighVoltage {
    /// Its pylons, from the east to the west.
    pub pylons: Vec<Pylon>,
    /// The two ends of each wire. The first and the last ones go on to a pylon that is not on the map.
    pub wires: Vec<[[f32; 3]; 2]>,
}

impl HighVoltage {
    /// The points of a wire between these ends.
    #[must_use]
    pub fn hanging([one, other]: [[f32; 3]; 2]) -> [[f32; 3]; POINTS] {
        let span = apart(one, other);
        hang(one, other, length(span, SAG * span))
    }

    /// Hangs all [`WIRES`] over a span.
    fn join(&mut self, one: &Pylon, other: &Pylon) {
        self.wires.extend(WIRES.map(|wire| [one.holds(wire), other.holds(wire)]));
    }
}

/// How far the hills lift the ground here, in metres.
pub(super) fn lifted(map: &Map, (x, z): Point) -> f32 {
    map.hills.iter().map(|hill| hill.lifts(x, z)).sum()
}

impl Around<'_> {
    /// The way is that of the large town. No other map has the line.
    pub(super) fn high_voltage(&self) -> HighVoltage {
        if self.map.region != Region::LargeTown {
            return HighVoltage::default();
        }
        let mut places: Vec<Point> = Vec::new();
        for (part, two) in WAY.windows(2).enumerate() {
            let (from, to) = (two[0], two[1]);
            let long = (to.0 - from.0).hypot(to.1 - from.1);
            let steps = (long / LONGEST).ceil() as u16;
            for step in u16::from(part > 0)..=steps {
                let share = f32::from(step) / f32::from(steps);
                let place = (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share);
                let ahead = ((to.0 - from.0) / long, (to.1 - from.1) / long);
                let last = places.last().copied();
                places.extend(self.place_near(place, ahead, last));
            }
        }
        let mut pylons: Vec<Pylon> = Vec::new();
        for (number, &at) in places.iter().enumerate() {
            // At a bend, it looks half way between the two parts.
            let before = places[number.saturating_sub(1)];
            let after = places[(number + 1).min(places.len() - 1)];
            let (one, other) = (way(before, at), way(at, after));
            let towards = way((0.0, 0.0), (one.0 + other.0, one.1 + other.1));
            pylons.push(self.pylon(at, towards));
        }
        let (Some(first), Some(last)) = (pylons.first(), pylons.last()) else {
            return HighVoltage::default();
        };
        let beyond = |it: &Pylon, far: f32| {
            let at = (it.at.0 + it.towards.0 * far, it.at.1 + it.towards.1 * far);
            Pylon { at, ..*it }
        };
        let mut high = HighVoltage::default();
        high.join(&beyond(first, -LONGEST), first);
        pylons.windows(2).for_each(|two| high.join(&two[0], &two[1]));
        high.join(last, &beyond(last, LONGEST));
        high.pylons = pylons;
        self.branch(&mut high);
        high
    }

    /// A pylon on this ground.
    pub(super) fn pylon(&self, at: Point, towards: Point) -> Pylon {
        let (x, z) = towards;
        let feet = [(FEET, FEET), (FEET, -FEET), (-FEET, FEET), (-FEET, -FEET)];
        let feet = feet.map(|(along, aside)| {
            lifted(self.map, (at.0 + x * along - z * aside, at.1 + z * along + x * aside))
        });
        Pylon { at, towards, lifted: feet.into_iter().fold(f32::MAX, f32::min) }
    }

    /// The nearest free place for a pylon, not too close to the last one.
    pub(super) fn place_near(
        &self,
        (x, z): Point,
        ahead: Point,
        last: Option<Point>,
    ) -> Option<Point> {
        let along = -ALONG.0..=ALONG.0;
        let mut places: Vec<(f32, Point)> = along
            .flat_map(|along| (-ASIDE.0..=ASIDE.0).map(move |aside| (along, aside)))
            .map(|(along, aside)| {
                let (along, aside) = (f32::from(along) * ALONG.1, f32::from(aside) * ASIDE.1);
                let at =
                    (x + ahead.0 * along - ahead.1 * aside, z + ahead.1 * along + ahead.0 * aside);
                // A bend in the line shows more than a pylon that stands a little early.
                (along.abs() + 3.0 * aside.abs(), at)
            })
            .collect();
        places.sort_by(|one, other| one.0.total_cmp(&other.0));
        let is_apart =
            |at: &Point| last.is_none_or(|last| (at.0 - last.0).hypot(at.1 - last.1) >= SHORTEST);
        places.into_iter().map(|(_, at)| at).find(|at| is_apart(at) && self.is_free_for(*at, ahead))
    }

    fn is_free_for(&self, at: Point, ahead: Point) -> bool {
        let area = Lot::around(at, (HALF + FREE, HALF + FREE), ahead);
        let post = |at: Point, half: f32| Lot::around(at, (half, half), (1.0, 0.0));
        let far = HALF_WIDTH + FROM_A_ROAD + HALF * std::f32::consts::SQRT_2;
        area.corners().iter().all(|it| self.map.has_ground(it.0, it.1))
            && self.map.streets.iter().all(|street| {
                let place = street.locate(at.0, at.1);
                place.across.abs().max(place.beyond) > far
            })
            && self.map.shortcuts.iter().all(|it| !it.free().overlaps(area))
            && self.buildings.iter().all(|it| !it.area.overlaps(area))
            && self.vehicles.iter().all(|it| !it.area.overlaps(area))
            && self.objects.iter().all(|it| !post(it.at, it.kind.room()).overlaps(area))
            // The slowest question comes last.
            && self.map.waters.leaves(&area)
    }
}

impl HighVoltage {
    /// The line of a map. The same map always gives the same one.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        Around::new(map).high_voltage()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{BuildingKind, Hill, ObjectKind};

    /// Free air under the wires, over any roof or tree.
    const AIR: f32 = 1.5;

    /// What the wires come too close to. Some of them end at the yard of transformers.
    fn touched_by(around: &Around, high: &HighVoltage) -> Vec<String> {
        let mut touched = Vec::new();
        for &wire in &high.wires {
            let points = HighVoltage::hanging(wire);
            // The points are up to eleven metres apart, so the roof counts for a wider place.
            let wider = apart(points[0], points[1]) / 2.0 + 0.5;
            let near = |lot: Lot, height: f32| {
                let lot = lot.grown(wider);
                points.iter().any(|it| {
                    let ground = lifted(around.map, (it[0], it[2]));
                    lot.contains(it[0], it[2]) && it[1] < ground + height + AIR
                })
            };
            let roofs = around
                .buildings
                .iter()
                .filter(|it| it.kind != BuildingKind::TransformerYard && near(it.area, it.height));
            touched.extend(roofs.map(|it| format!("{it:?}")));
            let trees = around.objects.iter().filter(|it| {
                let is_tree = matches!(it.kind, ObjectKind::LargeTree | ObjectKind::Palm);
                is_tree && near(Lot::around(it.at, (2.0, 2.0), (1.0, 0.0)), 9.0)
            });
            touched.extend(trees.map(|it| format!("{it:?}")));
            let poles = around.objects.iter().filter(|it| {
                let post = Lot::around(it.at, (0.7, 0.7), (1.0, 0.0));
                it.kind == ObjectKind::PowerPole
                    && it.kind.trunk().is_some_and(|(.., height)| near(post, height))
            });
            touched.extend(poles.map(|it| format!("{it:?}")));
        }
        touched
    }

    #[test]
    fn the_line_crosses_the_town_without_a_gap() {
        let high = HighVoltage::of(&Map::first(21));
        assert!(high.pylons.len() > 12, "only {} pylons", high.pylons.len());
        for &[one, other] in high.wires.iter().filter(|it| it[0][1] == it[1][1]) {
            let far = apart(one, other);
            let around = SHORTEST - 12.0..LONGEST + 45.0;
            assert!(around.contains(&far), "{far} m from {one:?} to {other:?}");
        }
    }

    #[test]
    fn no_pylon_stands_in_a_river_or_on_its_bank() {
        let map = Map::first(21);
        let wet = |it: &&Pylon| !map.waters.leaves(&it.area());
        let high = HighVoltage::of(&map);
        assert_eq!(high.pylons.iter().find(wet), None);
    }

    #[test]
    fn the_line_climbs_a_hill() {
        let mut map = Map::first(21);
        let level = HighVoltage::of(&map);
        let (one, other) = (level.pylons[7].at, level.pylons[8].at);
        let middle = (one.0.midpoint(other.0), one.1.midpoint(other.1));
        map.hills = vec![Hill { middle, radius: 165.0, height: 12.0 }];
        let high = HighVoltage::of(&map);
        assert!(high.pylons.iter().any(|it| it.lifted > 6.0), "{:?}", high.pylons);
        for wire in high.wires.iter().map(|it| HighVoltage::hanging(*it)) {
            for [x, height, z] in wire {
                let air = height - lifted(&map, (x, z));
                assert!(air > 5.9, "only {air} m of air at {x}, {z}");
            }
        }
    }

    #[test]
    fn only_the_large_town_has_the_line() {
        let has_it = |region: &Region| !HighVoltage::of(&Map::of(*region, 21)).pylons.is_empty();
        let with: Vec<Region> = Region::ALL.into_iter().filter(has_it).collect();
        assert_eq!(with, [Region::LargeTown]);
    }

    #[test]
    fn the_wires_hang_over_every_roof_tree_and_pole() {
        for seed in [1, 7, 21] {
            let map = Map::first(seed);
            let around = Around::new(&map);
            let high = around.high_voltage();
            assert_eq!(touched_by(&around, &high), Vec::<String>::new(), "seed {seed}");
        }
    }
}
