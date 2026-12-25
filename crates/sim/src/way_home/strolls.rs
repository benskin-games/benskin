//! The ways of those who walk through the town: from a door or a place beside a street to another.

use super::{Area, DETOUR, Door, Lot, Place, Squares, Ways, length, minus};

/// How far around a way its walls matter, in metres: nobody steps further aside.
const ASIDE: f32 = 3.0;
/// How far apart the places are where someone looks whether they are on a road, in metres.
const LOOKS: f32 = 0.5;
/// This near to its ends, a way may touch the wall of a door, in metres.
const AT_THE_END: f32 = 0.7;
/// Whoever is this near to the middle of the stairs of a house is on them, in metres.
const ON_STAIRS: f32 = 0.8;

/// Where a stroll starts or ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum End {
    /// Behind the door with this number.
    Door(usize),
    /// At a place on the ground.
    At(Place),
}

/// A way from one end to the other, and what is beside it. How far someone is along it is in metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroll {
    /// Each corner, and how far along the way it is.
    corners: Vec<(Place, f32)>,
    /// The parts of the way that are on a road.
    roads: Vec<(f32, f32)>,
    /// Between these two, nobody is in a door.
    outside: (f32, f32),
    walls: Vec<Lot>,
    /// The parts of the stairs at its doors: both ends of each, and how high they are.
    stairs: Vec<[(Place, f32); 2]>,
}

impl Ways {
    /// The way from one end to the other. `None` when a wall is in the way.
    #[must_use]
    pub fn stroll(&self, from: End, to: End) -> Option<Stroll> {
        let (start, out) = self.step_of(from)?;
        let (end, into) = self.step_of(to)?;
        let low = (start.0.min(end.0), start.1.min(end.1));
        let high = (start.0.max(end.0), start.1.max(end.1));
        let around = Area { low, high }.grown(DETOUR);
        let squares = Squares::of(self, &around);
        let middle = squares.way(&[start], end)?;
        if squares.meets_a_wall(&middle, AT_THE_END) {
            return None;
        }
        let first = way_length(out.iter().rev().copied().chain([start]));
        let outdoors = way_length(middle.iter().copied());
        let places = out.iter().rev().chain(&middle).chain(into).copied();
        let mut gone = 0.0;
        let mut corners: Vec<(Place, f32)> = Vec::new();
        for place in places {
            gone += corners.last().map_or(0.0, |last| length(minus(place, last.0)));
            corners.push((place, gone));
        }
        let near = |lots: &[Lot]| -> Vec<Lot> {
            let part: Lot = around.grown(ASIDE - DETOUR).into();
            // A detour can lead further away than that.
            let all = middle.iter().any(|at| !part.contains(at.0, at.1));
            let part = if all { Lot::from(around) } else { part };
            lots.iter().filter(|lot| lot.overlaps(part)).copied().collect()
        };
        let mut stroll = Stroll {
            corners,
            roads: Vec::new(),
            outside: (first, first + outdoors),
            walls: near(&self.walls).into_iter().chain(near(&self.goods)).collect(),
            stairs: [from, to].into_iter().flat_map(|end| self.stairs_of(end)).collect(),
        };
        stroll.roads = stroll.parts_on(&near(&self.roads));
        Some(stroll)
    }

    /// Where someone stands in front of this end, and the corners behind its door.
    fn step_of(&self, end: End) -> Option<(Place, &[Place])> {
        match end {
            End::Door(number) => self.doors.get(number).map(|it| (it.step, &*it.inside)),
            End::At(place) => Some((place, &[])),
        }
    }

    fn stairs_of(&self, end: End) -> Vec<[(Place, f32); 2]> {
        let End::Door(number) = end else { return Vec::new() };
        self.doors.get(number).map(Door::stairs).unwrap_or_default()
    }

    /// Whether people can stand here: on the ground, off the roads, and this far from walls, goods
    /// and water, in metres.
    #[must_use]
    pub fn has_room(&self, at: Place, room: f32) -> bool {
        let near = |lots: &[Lot]| lots.iter().any(|lot| lot.distance(at.0, at.1) <= room);
        self.ground.iter().any(|lot| lot.contains(at.0, at.1))
            && !near(&self.roads)
            && !near(&self.walls)
            && !near(&self.goods)
            && !self.waters.is_near(at.0, at.1, room)
    }

    /// Whether a place is on a road.
    #[must_use]
    pub fn is_on_a_road(&self, at: Place) -> bool {
        self.roads.iter().any(|lot| lot.contains(at.0, at.1))
    }
}

fn way_length(places: impl Iterator<Item = Place>) -> f32 {
    let mut last = None;
    places.map(|at| last.replace(at).map_or(0.0, |it| length(minus(at, it)))).sum()
}

impl Stroll {
    /// How long it is.
    #[must_use]
    pub fn length(&self) -> f32 {
        self.corners.last().map_or(0.0, |it| it.1)
    }

    /// The place this far along the way, and the direction of the way there.
    #[must_use]
    pub fn at(&self, gone: f32) -> (Place, Place) {
        let next = self.corners.partition_point(|corner| corner.1 <= gone);
        let next = next.clamp(1, (self.corners.len() - 1).max(1));
        let (Some(&(from, start)), Some(&(to, end))) =
            (self.corners.get(next - 1), self.corners.get(next))
        else {
            return (self.corners.first().map_or((0.0, 0.0), |it| it.0), (0.0, 1.0));
        };
        let (way, metres) = (minus(to, from), end - start);
        if metres <= 0.0 {
            return (to, (0.0, 1.0));
        }
        let share = ((gone - start) / metres).clamp(0.0, 1.0);
        ((from.0 + way.0 * share, from.1 + way.1 * share), (way.0 / metres, way.1 / metres))
    }

    /// How high the stairs of a house are at this place. `None` for whoever is not on them.
    #[must_use]
    pub fn floor(&self, at: Place) -> Option<f32> {
        let on = |[(from, low), (to, high)]: &[(Place, f32); 2]| {
            let (way, there) = (minus(*to, *from), minus(at, *from));
            let share = (way.0 * there.0 + way.1 * there.1) / (way.0 * way.0 + way.1 * way.1);
            let near = share.clamp(0.0, 1.0);
            let away = length((there.0 - way.0 * near, there.1 - way.1 * near));
            (share > 0.0 && away < ON_STAIRS).then_some((away, low + (high - low) * near))
        };
        let parts = self.stairs.iter().filter_map(on);
        parts.min_by(|one, other| one.0.total_cmp(&other.0)).map(|it| it.1)
    }

    /// The first part of the way on a road that ends after `gone`: from where to where.
    #[must_use]
    pub fn next_road(&self, gone: f32) -> Option<(f32, f32)> {
        self.roads.iter().find(|part| part.1 > gone).copied()
    }

    /// How far it still is to a door, or since one, in metres.
    #[must_use]
    pub fn from_a_door(&self, gone: f32) -> f32 {
        let (first, last) = self.outside;
        let since = if first > 0.0 { gone - first } else { f32::MAX };
        let until = if last < self.length() { last - gone } else { f32::MAX };
        since.min(until).max(0.0)
    }

    /// Whether nothing stands at this place, which is near the way.
    #[must_use]
    pub fn is_free(&self, at: Place) -> bool {
        !self.walls.iter().any(|lot| lot.contains(at.0, at.1))
    }

    fn parts_on(&self, roads: &[Lot]) -> Vec<(f32, f32)> {
        let mut parts: Vec<(f32, f32)> = Vec::new();
        for step in 0..=(self.length() / LOOKS) as u16 {
            let gone = f32::from(step) * LOOKS;
            let (at, _) = self.at(gone);
            if !roads.iter().any(|lot| lot.contains(at.0, at.1)) {
                continue;
            }
            match parts.last_mut() {
                Some(part) if part.1 >= gone - LOOKS * 1.5 => part.1 = gone,
                _ => parts.push((gone, gone)),
            }
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{map::Map, water::Waters};

    /// A road along `z`, and a wall across the way beside it.
    fn ways() -> Ways {
        let lot = |at, half| Lot::from(Area::around(at, half));
        Ways {
            doors: vec![Door { step: (8.0, 0.0), inside: vec![(10.0, 0.0)], floors: Vec::new() }],
            ground: vec![lot((0.0, 0.0), (40.0, 40.0))],
            roads: vec![lot((0.0, 0.0), (4.0, 40.0))],
            goods: Vec::new(),
            walls: vec![lot((7.0, 12.0), (2.0, 1.0))],
            waters: Waters::default(),
        }
    }

    #[test]
    fn a_stroll_goes_out_of_a_door_and_around_a_wall() {
        let stroll = ways().stroll(End::Door(0), End::At((7.0, 20.0))).unwrap();
        assert_eq!((stroll.at(0.0).0, stroll.at(stroll.length()).0), ((10.0, 0.0), (7.0, 20.0)));
        let steps = (0..=(stroll.length() / 0.2) as u16).map(|it| f32::from(it) * 0.2);
        assert!(steps.map(|gone| stroll.at(gone).0).all(|at| stroll.is_free(at)));
    }

    #[test]
    fn a_stroll_knows_where_it_crosses_the_road() {
        let stroll = ways().stroll(End::At((7.0, 0.0)), End::At((-7.0, 0.0))).unwrap();
        let (from, to) = stroll.next_road(0.0).unwrap();
        assert!((from - 3.0).abs() <= 0.5 && (to - 11.0).abs() <= 0.5, "{from} to {to}");
        assert_eq!(stroll.next_road(12.0), None);
    }

    #[test]
    fn a_stroll_knows_how_near_its_door_is() {
        let stroll = ways().stroll(End::At((8.0, 6.0)), End::Door(0)).unwrap();
        assert_eq!(stroll.from_a_door(stroll.length()), 0.0);
        assert!((stroll.from_a_door(1.0) - 5.0).abs() < 0.6);
    }

    #[test]
    fn whoever_strolls_to_a_house_on_a_hill_climbs_its_stairs() {
        let mut ways = ways();
        ways.doors[0].floors = vec![1.0, 2.0];
        let there = End::At((8.0, 6.0));
        for (from, to) in [(there, End::Door(0)), (End::Door(0), there)] {
            let stroll = ways.stroll(from, to).unwrap();
            assert_eq!(stroll.floor((9.0, 0.2)), Some(1.5));
            assert_eq!(stroll.floor((10.0, 0.0)), Some(2.0));
            assert_eq!(stroll.floor((8.0, 3.0)), None);
        }
    }

    #[test]
    fn nobody_strolls_through_a_wall() {
        let mut ways = ways();
        ways.walls.push(Area::around((0.0, 20.0), (40.0, 1.0)).into());
        assert_eq!(ways.stroll(End::At((7.0, 0.0)), End::At((7.0, 30.0))), None);
    }

    #[test]
    fn there_is_no_room_on_a_road_or_beside_a_wall() {
        let ways = ways();
        let room =
            [(0.0, 0.0), (7.0, 10.5), (20.0, 0.0), (90.0, 0.0)].map(|at| ways.has_room(at, 0.7));
        assert_eq!(room, [false, false, true, false]);
    }

    #[test]
    fn people_cross_a_river_on_its_bridge() {
        let map = Map::first(21);
        let ways = Ways::of(&map, Vec::new(), &[]);
        let mut crossed = 0;
        for bridge in &map.waters.bridges {
            let ends = [-1.0, 1.0].map(|side| {
                let along = side * (bridge.half_length + 4.0);
                End::At(bridge.point(along, bridge.half_width))
            });
            let Some(stroll) = ways.stroll(ends[0], ends[1]) else { continue };
            crossed += 1;
            for step in 0..(stroll.length() * 4.0) as u16 {
                let ((x, z), _) = stroll.at(f32::from(step) / 4.0);
                let is_dry = map.waters.bed(x, z) > -0.3 || map.waters.bridge_at(x, z).is_some();
                assert!(is_dry, "in the water at {x}, {z}");
            }
        }
        assert!(crossed > map.waters.bridges.len() / 2, "only {crossed} bridges");
    }

    #[test]
    fn the_map_has_ways_beside_its_streets() {
        let map = Map::first(21);
        let ways = Ways::of(&map, Vec::new(), &[]);
        let street = map.streets[0];
        let ends = [100.0, 130.0].map(|along| End::At(street.point(along, 5.5)));
        assert!(ways.stroll(ends[0], ends[1]).is_some_and(|it| it.length() < 60.0));
    }
}
