//! The stadium: its wall, its stands and its pitch, and the shed of the market next to it.
//!
//! People may ride through it. The gate looks at the road in the west, and a piece of the wall is
//! missing in the east, so the pitch is a short way that no map shows. Lengths are in metres.

use crate::map::{Area, Building, BuildingKind, Lot, PASSAGE, Place, PlaceKind, smooth};

/// Length of one piece of the wall, and how many stand along the north and along the east.
const PIECE: f32 = 8.0;
const PIECES: (u8, u8) = (14, 10);
/// The part of the wall in the west that the gate takes.
const GATE: f32 = 14.5;
/// How many pieces of the wall in the west are north of the gate, and how many south of it.
const BESIDE_THE_GATE: (u8, u8) = (4, 5);
/// From the middle of the road to the wall.
const FROM_THE_ROAD: f32 = 14.0;
/// How many pieces of the wall in the east are north of the part that fell. Nobody put it up again.
const BEFORE_THE_HOLE: u8 = 4;
/// How far the way behind the hole goes, up to the lane.
const BEHIND: f32 = 36.0;
/// Half the pitch, and its middle, from the north-west corner of the wall.
const PITCH: (f32, f32) = (42.0, 26.0);
const PITCH_AT: (f32, f32) = (58.0, 46.0);
/// How far the front of the stand and of the terraces is from the lines of the pitch.
const STANDS_BEHIND: f32 = 5.0;
/// From the wall to the masts in its corners, along x and z.
const MASTS: (f32, f32) = (6.0, 5.5);
/// From the middle of the road in front of the gate to the middle of the shed of the market.
const SHED: (f32, f32) = (-13.0, 71.0);
/// Around each goal, the ground is bare up to the first distance and green after the second one.
const WORN: (f32, f32) = (2.0, 10.0);
/// How much grass is left in front of a goal, and in the middle of the pitch.
const LEFT: (f32, f32) = (0.3, 0.5);
/// How thick the grass of the rest is, from 0 to 1.
const MOWN: f32 = 0.85;

/// Where the stadium is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arena {
    /// The middle of the road, in front of the gate.
    gate: (f32, f32),
}

impl Arena {
    /// The stadium of a map with these places, if it has one.
    #[must_use]
    pub fn of(places: &[Place]) -> Option<Self> {
        let place = places.iter().find(|it| it.kind == PlaceKind::Stadium)?;
        Some(Self { gate: place.at })
    }

    /// The ground inside the wall.
    #[must_use]
    pub fn ground(&self) -> Area {
        let (before, after) = BESIDE_THE_GATE;
        let size = (f32::from(PIECES.0) * PIECE, f32::from(before + after) * PIECE + GATE);
        let to_the_gate = f32::from(before) * PIECE + GATE / 2.0;
        let low = (self.gate.0 + FROM_THE_ROAD, self.gate.1 - to_the_gate);
        Area { low, high: (low.0 + size.0, low.1 + size.1) }
    }

    /// Where the wall in the east fell, from north to south.
    fn hole(&self) -> (f32, f32) {
        let ground = self.ground();
        let after = f32::from(PIECES.1 - BEFORE_THE_HOLE) * PIECE;
        (ground.low.1 + f32::from(BEFORE_THE_HOLE) * PIECE, ground.high.1 - after)
    }

    /// The pitch, up to its lines. The goals stand in the west and in the east.
    #[must_use]
    pub fn pitch(&self) -> Area {
        let (x, z) = self.ground().low;
        Area::around((x + PITCH_AT.0, z + PITCH_AT.1), PITCH)
    }

    /// How thick the grass is at this place of the pitch. Beside the pitch, nobody mows.
    #[must_use]
    pub fn grass(&self, x: f32, z: f32) -> Option<f32> {
        let pitch = self.pitch();
        if !pitch.grown(1.0).contains(x, z) {
            return None;
        }
        let middle = pitch.middle();
        let places = [(pitch.low.0, LEFT.0), (middle.0, LEFT.1), (pitch.high.0, LEFT.0)];
        let worn = places.map(|(at, left)| {
            left + (MOWN - left) * smooth(WORN.0, WORN.1, (x - at).hypot(z - middle.1))
        });
        Some(worn.into_iter().fold(MOWN, f32::min))
    }

    /// Where nothing else may stand: the ground inside the wall, and the ways to its two openings.
    pub(crate) fn free(&self) -> [Lot; 3] {
        let ground = self.ground();
        let gate = Area::around(
            (f32::midpoint(self.gate.0, ground.low.0), self.gate.1),
            (FROM_THE_ROAD / 2.0, GATE / 2.0),
        );
        let hole = self.hole();
        let behind = Area { low: (ground.high.0, hole.0), high: (ground.high.0 + BEHIND, hole.1) };
        [ground.grown(PASSAGE).into(), gate.into(), behind.into()]
    }

    /// Whether something here that needs this much room leaves the stadium and the ways to it free.
    pub(crate) fn leaves_a_way(&self, (x, z): (f32, f32), room: f32) -> bool {
        self.free().iter().all(|lot| lot.distance(x, z) >= room)
    }

    /// Builds the stadium and the shed. They take the place of the houses there, so that all others
    /// stay where they are.
    pub(crate) fn raise(&self, buildings: &mut Vec<Building>) {
        let shed = (self.gate.0 + SHED.0, self.gate.1 + SHED.1);
        let shed = standing(BuildingKind::MarketShed, shed, (1.0, 0.0), 0);
        let free = self.free();
        let around = shed.area.grown(PASSAGE);
        buildings.retain(|it| {
            !it.area.overlaps(around) && free.iter().all(|lot| !it.area.overlaps(lot))
        });
        buildings.push(shed);
        buildings.extend(self.wall());
        buildings.extend(self.inside());
    }

    /// The gate, and every piece of the wall.
    fn wall(&self) -> Vec<Building> {
        use BuildingKind::{StadiumGate, StadiumWall};
        let Area { low, high } = self.ground();
        let half = StadiumWall.size().1 / 2.0;
        let mut wall = vec![standing(StadiumGate, (low.0 + half, self.gate.1), (-1.0, 0.0), 0)];
        let mut add = |at, towards| {
            // One piece in three has the painted boards.
            let variant = (wall.len() % 3) as u8;
            wall.push(standing(StadiumWall, at, towards, variant));
        };
        for piece in 0..PIECES.0 {
            let x = low.0 + (f32::from(piece) + 0.5) * PIECE;
            add((x, low.1 - half), (0.0, -1.0));
            add((x, high.1 + half), (0.0, 1.0));
        }
        let middle = |piece: u8| (f32::from(piece) + 0.5) * PIECE;
        let (before, after) = BESIDE_THE_GATE;
        let west = (0..before).map(|it| low.1 + middle(it));
        for z in west.chain((0..after).map(|it| high.1 - middle(it))) {
            add((low.0 + half, z), (-1.0, 0.0));
        }
        let east = (0..BEFORE_THE_HOLE).map(|it| low.1 + middle(it));
        for z in east.chain((0..PIECES.1 - BEFORE_THE_HOLE).map(|it| high.1 - middle(it))) {
            add((high.0 - half, z), (1.0, 0.0));
        }
        wall
    }

    /// The stands, the goals and the masts.
    fn inside(&self) -> Vec<Building> {
        use BuildingKind::{Floodlight, Goal, StadiumStand, StadiumTerrace};
        let (ground, pitch) = (self.ground(), self.pitch());
        let (x, z) = pitch.middle();
        let behind = |kind: BuildingKind| STANDS_BEHIND + kind.size().1 / 2.0;
        let stand = (x, pitch.low.1 - behind(StadiumStand));
        let mut inside = vec![standing(StadiumStand, stand, (0.0, 1.0), 0)];
        for side in [-1.0, 1.0] {
            let aside = StadiumTerrace.size().0 / 2.0 + 0.2;
            let terrace = (x + side * aside, pitch.high.1 + behind(StadiumTerrace));
            inside.push(standing(StadiumTerrace, terrace, (0.0, -1.0), 0));
            // Its posts stand on the line.
            let goal = (x + side * (PITCH.0 + Goal.size().1 / 2.0), z);
            inside.push(standing(Goal, goal, (-side, 0.0), 0));
            for (edge, inwards) in [(ground.low.1, 1.0), (ground.high.1, -1.0)] {
                let wall = if side < 0.0 { ground.low.0 } else { ground.high.0 };
                let mast = (wall - side * MASTS.0, edge + inwards * MASTS.1);
                let (dx, dz) = (x - mast.0, z - mast.1);
                let far = dx.hypot(dz);
                inside.push(standing(Floodlight, mast, (dx / far, dz / far), 0));
            }
        }
        inside
    }
}

/// The ground around each two goals that look at each other. Whoever plays there keeps it free.
pub(crate) fn pitches(buildings: &[Building]) -> Vec<Lot> {
    let goals: Vec<_> = buildings.iter().filter(|it| it.kind == BuildingKind::Goal).collect();
    let pitch = |((x, z), (to_x, to_z)): ((f32, f32), (f32, f32))| {
        let (dx, dz) = (to_x - x, to_z - z);
        let long = dx.hypot(dz).max(1.0);
        let middle = (f32::midpoint(x, to_x), f32::midpoint(z, to_z));
        Lot::around(middle, (long / 2.0 + BEHIND_A_GOAL, HALF_A_FIELD), (dx / long, dz / long))
    };
    goals
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[one, other]| pitch((one.area.middle(), other.area.middle())))
        .collect()
}

/// From a goal and from the middle of a small pitch to where the high grass starts.
const BEHIND_A_GOAL: f32 = 6.0;
const HALF_A_FIELD: f32 = 19.0;

fn standing(kind: BuildingKind, middle: (f32, f32), towards: (f32, f32), variant: u8) -> Building {
    let (width, depth, height) = kind.size();
    let area = Lot::around(middle, (width / 2.0, depth / 2.0), (towards.1, -towards.0));
    Building { kind, area, height, towards, variant }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;

    #[test]
    fn a_bike_crosses_the_stadium_from_the_road_to_the_lane_behind_it() {
        let map = Map::first(21);
        let arena = Arena::of(&map.places).unwrap();
        let (gate, ground, pitch) = (arena.gate, arena.ground(), arena.pitch());
        let hole = (ground.high.0, f32::midpoint(arena.hole().0, arena.hole().1));
        // Through the gate, past the goals, and out where the wall fell.
        let beside = pitch.middle().1 - 12.0;
        let way = [
            gate,
            (ground.low.0 + 5.0, gate.1),
            (pitch.low.0, beside),
            (pitch.high.0, beside),
            (ground.high.0 - 5.0, hole.1),
            (hole.0 + BEHIND - 5.0, hole.1),
        ];
        let buildings = map.buildings();
        for ends in way.windows(2) {
            for step in 0..=60u8 {
                let share = f32::from(step) / 60.0;
                let at = (
                    ends[0].0 + (ends[1].0 - ends[0].0) * share,
                    ends[0].1 + (ends[1].1 - ends[0].1) * share,
                );
                assert!(map.has_ground(at.0, at.1));
                let in_the_way = buildings.iter().find(|it| {
                    it.kind != BuildingKind::StadiumGate && it.area.distance(at.0, at.1) < 1.0
                });
                assert_eq!(in_the_way, None, "at {at:?}");
            }
        }
        // The way ends on a lane.
        let end = (hole.0 + BEHIND, hole.1);
        let near = |street: &crate::map::Street| {
            let place = street.locate(end.0, end.1);
            place.across.abs().max(place.beyond)
        };
        let nearest = map.streets.iter().map(near).fold(f32::MAX, f32::min);
        assert!(nearest < 8.0, "{nearest} m from a lane");
    }

    #[test]
    fn nothing_stands_or_grows_on_the_pitch() {
        let map = Map::first(21);
        let arena = Arena::of(&map.places).unwrap();
        let pitch: Lot = arena.pitch().into();
        assert!(map.buildings().iter().all(|it| !it.area.overlaps(pitch)));
        assert!(map.objects().iter().all(|it| !pitch.contains(it.at.0, it.at.1)));
        assert!(map.vehicles().iter().all(|it| !it.area.overlaps(pitch)));
    }

    #[test]
    fn the_grass_is_worn_in_front_of_the_goals() {
        let arena = Arena::of(&Map::first(21).places).unwrap();
        let (pitch, middle) = (arena.pitch(), arena.pitch().middle());
        let goal = arena.grass(pitch.low.0 + 1.0, middle.1).unwrap();
        let wing = arena.grass(middle.0 + 20.0, pitch.low.1 + 3.0).unwrap();
        assert!(goal < 0.5 && wing > 0.8, "{goal} and {wing}");
        assert_eq!(arena.grass(pitch.low.0 - 5.0, middle.1), None);
    }
}
