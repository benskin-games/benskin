//! The way of someone who got off the bike: along the side of the street to a door, and inside.
//!
//! They go around houses, poles and goods, and cross the road only when they must. Places are in
//! metres, as `(x, z)` on the ground.

mod squares;
mod strolls;
mod visits;

use squares::Squares;
pub use strolls::{End, Stroll};

use crate::{
    clutter::clutter,
    map::{Area, Building, BuildingKind, HALF_WIDTH, Lot, Map, Object},
    water::{Bridge, Waters},
};

/// Half the width of a person, in metres.
const BODY: f32 = 0.3;
/// Half the width of a street lamp, in metres.
const LAMP: f32 = 0.1;
/// How far around the start and the door someone looks for a way, in metres.
const DETOUR: f32 = 14.0;
/// From the front of a building to where someone stands before they go in, in metres.
const DOORSTEP: f32 = 0.4;

/// What a metre of ground costs. Someone takes the cheapest way.
const FREE: f32 = 1.0;
/// People leave the road to the bikes.
const ON_THE_ROAD: f32 = 2.5;
/// Between the tables of a bar or the goods of a shop, there is just enough room.
const BETWEEN_GOODS: f32 = 8.0;
/// Only someone who starts there, against a wall, pays this to come out.
const THROUGH_A_WALL: f32 = 1_000.0;

type Place = (f32, f32);

/// Where someone goes into a building.
#[derive(Debug, Clone, PartialEq)]
pub struct Door {
    /// In front of the building.
    step: Place,
    /// The corners of the way from there. At the last one, nobody sees them any more.
    inside: Vec<Place>,
    /// How high the step and each corner are. Empty for a door on the ground.
    floors: Vec<f32>,
}

impl Door {
    /// The door of this building, and the way through it: how far each corner is to the right of the
    /// middle of the front, for someone who looks at it, and how far behind the front, in metres.
    /// `None` without a corner.
    #[must_use]
    pub fn of(building: &Building, corners: &[(f32, f32)]) -> Option<Self> {
        let &(first, _) = corners.first()?;
        let (x, z) = building.towards;
        let (middle, size) = (building.area.middle(), building.area.size());
        let (ahead_x, ahead_z) = building.area.ahead();
        // Its front can look along the lot or across it.
        let (along, across) = (x * ahead_x + z * ahead_z, z * ahead_x - x * ahead_z);
        let half = (size.0 * along.abs() + size.1 * across.abs()) / 2.0;
        let at =
            |aside: f32, out: f32| (middle.0 + z * aside + x * out, middle.1 - x * aside + z * out);
        let inside = corners.iter().map(|&(aside, deep)| at(aside, half - deep)).collect();
        Some(Self { step: at(first, half + DOORSTEP), inside, floors: Vec::new() })
    }

    /// The parts of its stairs: both ends of each, and how high they are.
    fn stairs(&self) -> Vec<[(Place, f32); 2]> {
        let corners = [self.step].into_iter().chain(self.inside.iter().copied());
        let corners: Vec<_> = corners.zip(self.floors.iter().copied()).collect();
        corners.array_windows().copied().collect()
    }

    /// The same door at the top of stairs: `floors` is how high each corner is, and `ground` how
    /// high the ground is, in metres.
    #[must_use]
    pub fn up_stairs(mut self, floors: &[f32], ground: impl Fn(Place) -> f32) -> Self {
        debug_assert_eq!(floors.len(), self.inside.len());
        self.floors = [ground(self.step)].into_iter().chain(floors.iter().copied()).collect();
        self
    }
}

/// The doors of the map, and what stands between them.
#[derive(Debug, Clone, PartialEq)]
pub struct Ways {
    doors: Vec<Door>,
    ground: Vec<Lot>,
    roads: Vec<Lot>,
    goods: Vec<Lot>,
    walls: Vec<Lot>,
    waters: Waters,
}

impl Ways {
    /// The ways to these doors. `others` are walls that the map does not know.
    #[must_use]
    pub fn of(map: &Map, doors: Vec<Door>, others: &[Area]) -> Self {
        let grown = |lot: Lot| lot.grown(BODY);
        let buildings = map.buildings();
        let areas = |are_goods: bool| {
            let some = buildings.iter().filter(move |it| is_open(it.kind) == are_goods);
            some.map(|it| grown(it.area))
        };
        let lamps = map.lamps().into_iter().map(|it| Area::around(it.at, (LAMP, LAMP)).into());
        let objects = map.objects();
        let poles = objects.iter().filter_map(Object::solid);
        let vehicles = map.vehicles().into_iter().map(|it| it.area);
        let straight = poles.chain(lamps).chain(others.iter().copied().map(Lot::from));
        let kept = clutter(map).into_iter().filter(|it| it.kind.is_solid()).map(|it| it.area);
        let rails = map.waters.bridges.iter().flat_map(Bridge::rails);
        let alone = straight.chain(vehicles).chain(kept).chain(rails).map(grown);
        Self {
            doors,
            ground: map.ground.iter().map(Lot::from).collect(),
            roads: map.streets.iter().map(|street| street.area(HALF_WIDTH)).collect(),
            goods: areas(true).collect(),
            walls: areas(false).chain(alone).collect(),
            waters: map.waters.clone(),
        }
    }

    /// The way from the best of the places `from` to the door nearest to `near`. `None` on a map
    /// without a door.
    #[must_use]
    pub fn home(&self, from: &[Place], near: Place) -> Option<Walk> {
        let away = |door: &&Door| length(minus(door.step, near));
        let door = self.doors.iter().min_by(|one, other| away(one).total_cmp(&away(other)))?;
        let around = from.iter().fold(Area { low: door.step, high: door.step }, |area, at| Area {
            low: (area.low.0.min(at.0), area.low.1.min(at.1)),
            high: (area.high.0.max(at.0), area.high.1.max(at.1)),
        });
        let mut legs = Squares::of(self, &around.grown(DETOUR)).way(from, door.step)?;
        legs.extend(&door.inside);
        legs.reverse();
        let place = legs.pop()?;
        let floors: Vec<_> = door.floors.iter().rev().copied().collect();
        Some(Walk { place, floor: floors.get(legs.len()).copied(), legs, floors })
    }
}

/// Whether people can go between what stands there.
fn is_open(kind: BuildingKind) -> bool {
    matches!(kind, BuildingKind::Terrace | BuildingKind::Display)
}

/// Someone on their way to a door.
#[derive(Debug, Clone, PartialEq)]
pub struct Walk {
    place: Place,
    /// The corners of the way still to come. The next one is the last.
    legs: Vec<Place>,
    /// How high they are, once they are on the stairs of a house.
    floor: Option<f32>,
    /// How high the last corners of the way are, in the order of `legs`.
    floors: Vec<f32>,
}

impl Walk {
    /// Where they are.
    #[must_use]
    pub fn place(&self) -> Place {
        self.place
    }

    /// How high they are on the stairs of the house. `None` while they walk on the ground.
    #[must_use]
    pub fn floor(&self) -> Option<f32> {
        self.floor
    }

    /// The same way, but it starts at the first of these places and goes through the others first.
    #[must_use]
    pub fn after(mut self, places: [Place; 3]) -> Self {
        let [first, then @ ..] = places;
        self.legs.extend(then.into_iter().rev());
        self.place = first;
        self
    }

    /// Goes on for this many metres. Returns whether they are inside.
    pub fn go(&mut self, mut metres: f32) -> bool {
        while let Some(&next) = self.legs.last() {
            let way = minus(next, self.place);
            let left = length(way);
            if left > metres {
                let share = metres / left;
                self.place = (self.place.0 + way.0 * share, self.place.1 + way.1 * share);
                let next = self.floors.get(self.legs.len() - 1);
                self.floor = self.floor.zip(next).map(|(from, to)| from + (to - from) * share);
                return false;
            }
            metres -= left;
            self.place = next;
            self.legs.pop();
            self.floor = self.floors.get(self.legs.len()).copied();
        }
        true
    }
}

fn minus(one: Place, other: Place) -> Place {
    (one.0 - other.0, one.1 - other.1)
}

fn length(of: Place) -> f32 {
    of.0.hypot(of.1)
}

#[cfg(test)]
mod tests {
    use super::{squares::SQUARE, *};
    use crate::map::Street;

    /// A door in the middle of each building where people live or work.
    fn ways(map: &Map) -> (Ways, Vec<Building>) {
        use BuildingKind::{Bank, Bar, HillHouse, House, Shop, TallBuilding, TwoStorey, Villa};
        let has_a_door = |it: &Building| {
            matches!(
                it.kind,
                House | Villa | Shop | Bar | Bank | TwoStorey | TallBuilding | HillHouse
            )
        };
        let homes: Vec<_> = map.buildings().into_iter().filter(has_a_door).collect();
        let doors = homes.iter().filter_map(|it| Door::of(it, &[(0.0, 2.5)])).collect();
        (Ways::of(map, doors, &[]), homes)
    }

    /// Every place where they are, 20 cm apart.
    fn steps(mut walk: Walk) -> Vec<Place> {
        let mut places = vec![walk.place()];
        while !walk.go(0.2) {
            places.push(walk.place());
        }
        places.push(walk.place());
        places
    }

    /// Both edges of every street, every 15 metres.
    fn edges(map: &Map) -> Vec<Place> {
        let beside = |&street: &Street| {
            let count = (street.length() / 15.0) as u16;
            (1..count).flat_map(move |number| {
                let along = f32::from(number) * 15.0;
                [-1.0, 1.0].map(|side| street.point(along, side * (HALF_WIDTH - 1.0)))
            })
        };
        map.streets.iter().flat_map(beside).collect()
    }

    #[test]
    fn from_every_street_people_reach_a_building_around_houses_and_vehicles() {
        let map = Map::first(1);
        let (ways, homes) = ways(&map);
        let (buildings, vehicles) = (map.buildings(), map.vehicles());
        for from in edges(&map) {
            if ways.walls.iter().any(|wall| wall.contains(from.0, from.1)) {
                continue;
            }
            let places = steps(ways.home(&[from], from).unwrap());
            let (x, z) = places[places.len() - 1];
            let home = homes.iter().find(|it| it.area.contains(x, z)).unwrap();
            for &(x, z) in &places {
                let vehicle = vehicles.iter().find(|it| it.area.contains(x, z));
                assert!(vehicle.is_none(), "{from:?} through {vehicle:?}");
                let others = buildings.iter().filter(|it| !is_open(it.kind) && *it != home);
                for other in others {
                    assert!(!other.area.contains(x, z), "{from:?} through {other:?}");
                }
            }
        }
    }

    #[test]
    fn a_walk_that_starts_elsewhere_goes_through_every_place() {
        let walk =
            Walk { place: (9.0, 9.0), legs: vec![(5.0, 0.0)], floors: Vec::new(), floor: None };
        let places = steps(walk.after([(-1.0, 0.0), (-1.0, 2.0), (1.0, 2.0)]));
        for at in [(-1.0, 0.0), (-1.0, 2.0), (1.0, 2.0), (5.0, 0.0)] {
            assert!(places.iter().any(|&it| length(minus(it, at)) < 0.11), "not through {at:?}");
        }
        assert!(places.iter().all(|&it| length(minus(it, (9.0, 9.0))) > 4.0));
    }

    #[test]
    fn someone_goes_into_the_building_nearest_to_where_they_asked_to_go() {
        let map = Map::first(1);
        let (ways, homes) = ways(&map);
        for home in &homes {
            let door = Door::of(home, &[(0.0, 2.5)]).unwrap();
            let from = (door.step.0 + 5.0 * home.towards.0, door.step.1 + 5.0 * home.towards.1);
            let walk = ways.home(&[from], door.step).unwrap();
            assert_eq!(steps(walk).last(), door.inside.last());
        }
    }

    #[test]
    fn people_walk_beside_the_road_and_not_on_it() {
        let map = Map::first(1);
        let (ways, _) = ways(&map);
        let far_from_a_door = (3.0, -500.0);
        let places = steps(ways.home(&[far_from_a_door], far_from_a_door).unwrap());
        let on_the_road = places.iter().filter(|(x, _)| x.abs() < HALF_WIDTH - SQUARE).count();
        assert!(on_the_road * 5 < places.len(), "{on_the_road} of {}", places.len());
    }

    #[test]
    fn someone_gets_off_on_the_side_that_is_free() {
        let map = Map::first(1);
        let (mut ways, _) = ways(&map);
        ways.walls.push(Area::around((-1.0, 0.0), (0.8, 3.0)).into());
        let walk = ways.home(&[(-1.0, 0.0), (1.0, 0.0)], (-20.0, 0.0)).unwrap();
        assert_eq!(walk.place(), (1.0, 0.0));
    }

    #[test]
    fn the_door_is_on_the_front_and_to_the_right_of_who_looks_at_it() {
        let building = Building {
            kind: BuildingKind::House,
            area: Lot::around((0.0, 0.0), (5.0, 3.0), (1.0, 0.0)),
            height: 4.0,
            towards: (0.0, 1.0),
            variant: 0,
        };
        let door = Door::of(&building, &[(1.5, 2.0)]).unwrap();
        assert_eq!(
            door,
            Door { step: (1.5, 3.0 + DOORSTEP), inside: vec![(1.5, 1.0)], floors: vec![] }
        );
        let turned = Building { towards: (-1.0, 0.0), ..building };
        let door = Door::of(&turned, &[(1.5, 2.0)]).unwrap();
        assert_eq!(
            door,
            Door { step: (-5.0 - DOORSTEP, 1.5), inside: vec![(-3.0, 1.5)], floors: vec![] }
        );
    }

    #[test]
    fn someone_follows_each_corner_of_the_way_through_a_yard() {
        let map = Map::first(1);
        let (mut ways, homes) = ways(&map);
        let door = Door::of(&homes[0], &[(1.0, 1.5), (-1.0, 2.0)]).unwrap();
        ways.doors = vec![door.clone()];
        let walk = ways.home(&[door.step], door.step).unwrap();
        assert_eq!(walk.legs[..2], [door.inside[1], door.inside[0]]);
        assert_eq!(steps(walk).last(), Some(&door.inside[1]));
    }

    #[test]
    fn someone_climbs_the_stairs_of_a_house_without_a_jump() {
        let map = Map::first(1);
        let (mut ways, homes) = ways(&map);
        let door = Door::of(&homes[0], &[(0.0, 0.5), (0.0, 2.5)]).unwrap();
        let from = (door.step.0 + 3.0 * homes[0].towards.0, door.step.1 + 3.0 * homes[0].towards.1);
        ways.doors = vec![door.up_stairs(&[0.2, 1.2], |_| 0.1)];
        let mut walk = ways.home(&[from], from).unwrap();
        assert_eq!(walk.floor(), None);
        let mut floors = Vec::new();
        while !walk.go(0.1) {
            floors.extend(walk.floor());
        }
        assert_eq!(walk.floor(), Some(1.2));
        assert!(floors[0] < 0.15 && floors.len() > 25, "{floors:?}");
        assert!(
            floors.windows(2).all(|two| (0.0..0.06).contains(&(two[1] - two[0]))),
            "{floors:?}"
        );
    }

    #[test]
    fn the_door_of_a_building_beside_a_slanted_street_is_on_its_front() {
        let map = Map::first(1);
        let (_, homes) = ways(&map);
        let is_slanted = |it: &&Building| it.towards.0.abs().min(it.towards.1.abs()) > 0.1;
        assert!(homes.iter().filter(is_slanted).count() > 10);
        for home in &homes {
            let door = Door::of(home, &[(0.0, 2.0)]).unwrap();
            let step = home.area.distance(door.step.0, door.step.1);
            assert!((step - DOORSTEP).abs() < 1e-3, "{step} m from {home:?}");
            assert!(door.inside.iter().all(|at| home.area.contains(at.0, at.1)), "{home:?}");
        }
    }

    #[test]
    fn a_map_without_a_door_has_no_way_home() {
        assert_eq!(Ways::of(&Map::first(1), Vec::new(), &[]).home(&[(0.0, 0.0)], (0.0, 0.0)), None);
    }
}
