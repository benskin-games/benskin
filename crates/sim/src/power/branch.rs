//! The branch of the high voltage that brings the power down to the transformers of the power station.
//!
//! It takes the three wires on one side of a pylon of the line, and the earth wire. The other side of
//! its own pylons stays empty.

use super::{
    high::{HighVoltage, Pylon, WIRES, lifted},
    plan::Around,
};
use crate::map::{Building, BuildingKind};

type Point = (f32, f32);

/// Where the pylons of the branch stand, or close by, from the line to the station. The last one stands
/// aside from the steel frame, so that its three wires spread and never cross.
const WAY: [Point; 2] = [(338.0, -995.0), (352.0, -888.0)];
/// The insulators on the steel frame of the yard, seen from its middle: how far to its left, and how far
/// ahead. They follow the order of [`PHASES`].
const INSULATORS: [Point; 3] = [(0.6, 2.55), (-2.0, 2.55), (-4.6, 2.55)];
/// How high a wire ends there, in metres.
const FRAME_UP: f32 = 6.0;
/// The wires on the side of a pylon that looks to the station, from low to high.
const PHASES: [(f32, f32); 3] = [WIRES[1], WIRES[3], WIRES[5]];
const EARTH: (f32, f32) = WIRES[6];

impl Around<'_> {
    /// Adds the branch, if the map has a yard of transformers.
    pub(super) fn branch(&self, high: &mut HighVoltage) {
        let is_yard = |it: &&Building| it.kind == BuildingKind::TransformerYard;
        let Some(yard) = self.buildings.iter().find(is_yard) else { return };
        let away = |it: &&Pylon| (it.at.0 - WAY[0].0).hypot(it.at.1 - WAY[0].1);
        let nearest = high.pylons.iter().min_by(|one, other| away(one).total_cmp(&away(other)));
        let Some(&line) = nearest else { return };

        let mut last = line;
        for place in WAY {
            let Some(at) = self.place_near(place, way(last.at, place), Some(last.at)) else {
                return;
            };
            let pylon = self.pylon(at, way(last.at, at));
            for wire in PHASES {
                // The line passes across, so its near side holds the wires of the branch.
                let near = if last == line { near_side(&line, wire, at) } else { last.holds(wire) };
                high.wires.push([near, pylon.holds(wire)]);
            }
            high.wires.push([last.holds(EARTH), pylon.holds(EARTH)]);
            high.pylons.push(pylon);
            last = pylon;
        }
        let ((x, z), (ahead_x, ahead_z)) = (yard.area.middle(), yard.towards);
        let up = lifted(self.map, (x, z)) + FRAME_UP;
        for (wire, (left, ahead)) in PHASES.into_iter().zip(INSULATORS) {
            let at =
                [x + ahead * ahead_x + left * ahead_z, up, z + ahead * ahead_z - left * ahead_x];
            high.wires.push([last.holds(wire), at]);
        }
    }
}

/// Where a wire at this height hangs on a pylon of the line, on the side that looks to `at`.
fn near_side(line: &Pylon, (aside, height): (f32, f32), at: Point) -> [f32; 3] {
    let far = |it: &[f32; 3]| (it[0] - at.0).hypot(it[2] - at.1);
    let [one, other] = [aside, -aside].map(|aside| line.holds((aside, height)));
    if far(&one) < far(&other) { one } else { other }
}

/// The way from one place to another, one metre long.
pub(super) fn way(from: Point, to: Point) -> Point {
    let (x, z) = (to.0 - from.0, to.1 - from.1);
    let long = x.hypot(z).max(f32::EPSILON);
    (x / long, z / long)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{map::Map, power::apart};

    #[test]
    fn three_wires_bring_the_power_to_the_station() {
        let map = Map::first(21);
        let high = HighVoltage::of(&map);
        let yard = Around::new(&map).buildings.into_iter();
        let yard = yard.into_iter().find(|it| it.kind == BuildingKind::TransformerYard).unwrap();
        let ends = high.wires.iter().map(|it| it[1]);
        let ends: Vec<_> = ends.filter(|it| yard.area.contains(it[0], it[2])).collect();
        assert_eq!(ends.len(), 3, "{ends:?}");
        assert!(apart(ends[0], [316.5, 6.0, -851.1]) < 0.2, "{ends:?}");
        assert!(apart(ends[2], [315.4, 6.0, -846.0]) < 0.2, "{ends:?}");
    }

    #[test]
    fn no_two_wires_of_the_branch_touch() {
        let high = HighVoltage::of(&Map::first(21));
        let branch = &high.wires[high.wires.len() - 11..];
        for (number, one) in branch.iter().enumerate() {
            for other in &branch[number + 1..] {
                let [one, other] = [one, other].map(|it| HighVoltage::hanging(*it));
                // Two wires that follow each other meet at their insulator.
                let inside = |it: [[f32; 3]; 13]| it.into_iter().skip(1).take(11);
                let near = inside(one).flat_map(|a| inside(other).map(move |b| apart(a, b)));
                let near = near.fold(f32::MAX, f32::min);
                assert!(near > 1.0, "{near} m between {one:?} and {other:?}");
            }
        }
    }
}
