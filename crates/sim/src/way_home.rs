//! The way of someone who got off the bike: along the side of the street to a door, and inside.
//!
//! They go around houses, poles and goods, and cross the road only when they must. Places are in
//! metres, as `(x, z)` on the ground.

use std::{cmp::Reverse, collections::BinaryHeap};

use crate::map::{Area, Building, BuildingKind, HALF_WIDTH, Map, Object};

/// Side of a square of the ground, in metres. Someone goes from the middle of one to the next.
const SQUARE: f32 = 0.5;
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
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Door {
    /// In front of it.
    step: Place,
    /// Behind it, where nobody sees them any more.
    inside: Place,
}

impl Door {
    /// The door of this building. It is `aside` metres from the middle of the front, to the right of
    /// someone who looks at it. Nobody sees whoever is `deep` metres behind the front.
    #[must_use]
    pub fn of(building: &Building, aside: f32, deep: f32) -> Self {
        let (x, z) = building.towards;
        let (middle, size) = (building.area.middle(), building.area.size());
        let half = (size.0 * x.abs() + size.1 * z.abs()) / 2.0;
        let at = |out: f32| (middle.0 + z * aside + x * out, middle.1 - x * aside + z * out);
        Self { step: at(half + DOORSTEP), inside: at(half - deep) }
    }
}

/// The doors of the map, and what stands between them.
#[derive(Debug, Clone, PartialEq)]
pub struct Ways {
    doors: Vec<Door>,
    ground: Vec<Area>,
    roads: Vec<Area>,
    goods: Vec<Area>,
    walls: Vec<Area>,
}

impl Ways {
    /// The ways to these doors. `others` are walls that the map does not know.
    #[must_use]
    pub fn of(map: &Map, doors: Vec<Door>, others: &[Area]) -> Self {
        let grown = |area: Area| area.grown(BODY);
        let buildings = map.buildings();
        let areas = |are_goods: bool| {
            let some = buildings.iter().filter(move |it| is_open(it.kind) == are_goods);
            some.map(|it| grown(it.area))
        };
        let lamps = map.lamps().into_iter().map(|it| Area::around(it.at, (LAMP, LAMP)));
        let objects = map.objects();
        let poles = objects.iter().filter_map(Object::solid);
        let alone = poles.chain(lamps).chain(others.iter().copied()).map(grown);
        Self {
            doors,
            ground: map.ground.clone(),
            roads: map.streets.iter().map(|street| street.area(HALF_WIDTH)).collect(),
            goods: areas(true).collect(),
            walls: areas(false).chain(alone).collect(),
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
        legs.push(door.inside);
        legs.reverse();
        let place = legs.pop()?;
        Some(Walk { place, legs })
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
}

impl Walk {
    /// Where they are.
    #[must_use]
    pub fn place(&self) -> Place {
        self.place
    }

    /// Goes on for this many metres. Returns whether they are inside.
    pub fn go(&mut self, mut metres: f32) -> bool {
        while let Some(&next) = self.legs.last() {
            let way = minus(next, self.place);
            let left = length(way);
            if left > metres {
                let share = metres / left;
                self.place = (self.place.0 + way.0 * share, self.place.1 + way.1 * share);
                return false;
            }
            metres -= left;
            self.place = next;
            self.legs.pop();
        }
        true
    }
}

/// A part of the ground, cut into squares, and what a metre of each one costs.
struct Squares {
    low: Place,
    across: usize,
    along: usize,
    costs: Vec<f32>,
}

impl Squares {
    fn of(ways: &Ways, part: &Area) -> Self {
        let count = |metres: f32| (metres / SQUARE).ceil() as usize + 1;
        let (across, along) = (count(part.size().0), count(part.size().1));
        let costs = vec![THROUGH_A_WALL; across * along];
        let mut squares = Self { low: part.low, across, along, costs };
        // What comes later covers what came before.
        let layers = [
            (&ways.ground, FREE),
            (&ways.roads, ON_THE_ROAD),
            (&ways.goods, BETWEEN_GOODS),
            (&ways.walls, THROUGH_A_WALL),
        ];
        for (areas, cost) in layers {
            areas.iter().for_each(|area| squares.cover(area, cost));
        }
        squares
    }

    /// Gives this cost to every square whose middle is in the area.
    fn cover(&mut self, area: &Area, cost: f32) {
        // A negative number becomes 0.
        let first = |at: f32, low: f32| ((at - low) / SQUARE).ceil() as usize;
        let end = |at: f32, low: f32| ((at - low) / SQUARE + 1.0).floor() as usize;
        let columns = first(area.low.0, self.low.0)..end(area.high.0, self.low.0).min(self.across);
        for row in first(area.low.1, self.low.1)..end(area.high.1, self.low.1).min(self.along) {
            for column in columns.clone() {
                self.costs[row * self.across + column] = cost;
            }
        }
    }

    fn at(&self, (x, z): Place) -> usize {
        let number = |at: f32, low: f32, count: usize| {
            (((at - low) / SQUARE).round() as usize).min(count - 1)
        };
        number(z, self.low.1, self.along) * self.across + number(x, self.low.0, self.across)
    }

    fn middle(&self, square: usize) -> Place {
        let (column, row) = (square % self.across, square / self.across);
        (self.low.0 + column as f32 * SQUARE, self.low.1 + row as f32 * SQUARE)
    }

    /// The squares around this one, and how far they are, in metres.
    fn next_to(&self, square: usize) -> impl Iterator<Item = (usize, f32)> {
        let (column, row) = (square % self.across, square / self.across);
        let rows = row.saturating_sub(1)..=(row + 1).min(self.along - 1);
        let columns = column.saturating_sub(1)..=(column + 1).min(self.across - 1);
        let across = self.across;
        rows.flat_map(move |r| columns.clone().map(move |c| (r, c)))
            .filter(move |at| *at != (row, column))
            .map(move |(r, c)| {
                let is_corner = r != row && c != column;
                let metres = if is_corner { SQUARE * std::f32::consts::SQRT_2 } else { SQUARE };
                (r * across + c, metres)
            })
    }

    /// What a straight line costs.
    fn line(&self, from: Place, to: Place) -> f32 {
        let way = minus(to, from);
        let steps = (length(way) / (SQUARE / 2.0)).ceil().max(1.0) as u16;
        let sum: f32 = (0..steps)
            .map(|step| (f32::from(step) + 0.5) / f32::from(steps))
            .map(|share| self.costs[self.at((from.0 + way.0 * share, from.1 + way.1 * share))])
            .sum();
        sum * length(way) / f32::from(steps)
    }

    /// The corners of the cheapest way from one of the places to another place, with both ends.
    fn way(&self, from: &[Place], to: Place) -> Option<Vec<Place>> {
        // In centimetres of free ground, for the queue needs whole numbers.
        let whole = |cost: f32| (cost * 100.0) as u32;
        let left = |square: usize| whole(length(minus(self.middle(square), to)) * FREE);
        let end = self.at(to);
        let mut best = vec![u32::MAX; self.costs.len()];
        let mut before = vec![usize::MAX; self.costs.len()];
        let mut queue = BinaryHeap::new();
        for square in from.iter().map(|at| self.at(*at)) {
            best[square] = whole(self.costs[square] * SQUARE);
            queue.push(Reverse((best[square] + left(square), square)));
        }
        while let Some(Reverse((cost, square))) = queue.pop() {
            if square == end {
                break;
            }
            if cost > best[square] + left(square) {
                continue;
            }
            for (next, metres) in self.next_to(square) {
                let middle = f32::midpoint(self.costs[square], self.costs[next]);
                let cost = best[square] + whole(middle * metres);
                if cost < best[next] {
                    (best[next], before[next]) = (cost, square);
                    queue.push(Reverse((cost + left(next), next)));
                }
            }
        }
        let mut squares = vec![end];
        while let Some(&last) = squares.last()
            && before[last] != usize::MAX
        {
            squares.push(before[last]);
        }
        squares.reverse();
        let start = from.iter().find(|at| squares.first() == Some(&self.at(**at)))?;
        let mut places = vec![*start];
        places.extend(squares.iter().skip(1).map(|it| self.middle(*it)));
        places.push(to);
        Some(self.straight(&places))
    }

    /// The same way with fewer corners: straight on wherever that costs no more.
    fn straight(&self, places: &[Place]) -> Vec<Place> {
        let mut corners = places[..1].to_vec();
        let mut at = 0;
        while at + 1 < places.len() {
            let from = places[at];
            let mut by_squares = self.line(from, places[at + 1]);
            let mut to = at + 1;
            while let Some(&next) = places.get(to + 1) {
                by_squares += self.line(places[to], next);
                if self.line(from, next) > by_squares + 0.01 {
                    break;
                }
                to += 1;
            }
            corners.push(places[to]);
            at = to;
        }
        corners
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
    use super::*;

    /// A door in the middle of each building where people live or work.
    fn ways(map: &Map) -> (Ways, Vec<Building>) {
        use BuildingKind::{Bank, Bar, House, Shop, TallBuilding, TwoStorey, Villa};
        let has_a_door = |it: &Building| {
            matches!(it.kind, House | Villa | Shop | Bar | Bank | TwoStorey | TallBuilding)
        };
        let homes: Vec<_> = map.buildings().into_iter().filter(has_a_door).collect();
        let doors = homes.iter().map(|it| Door::of(it, 0.0, 2.5)).collect();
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
        let beside = |street: &crate::map::Street| {
            let area = street.area(HALF_WIDTH - 1.0);
            let across = street.is_across();
            let count = (street.length() / 15.0) as u16;
            (1..count)
                .flat_map(move |number| {
                    let along = f32::from(number) * 15.0;
                    [0.0, 1.0].map(|side| {
                        let ((x, z), (width, depth)) = (area.low, area.size());
                        if across {
                            (x + along, z + side * depth)
                        } else {
                            (x + side * width, z + along)
                        }
                    })
                })
                .collect::<Vec<_>>()
        };
        map.streets.iter().flat_map(beside).collect()
    }

    #[test]
    fn from_every_street_people_reach_a_building_without_going_through_another_one() {
        let map = Map::first(1);
        let (ways, homes) = ways(&map);
        let buildings = map.buildings();
        for from in edges(&map) {
            if ways.walls.iter().any(|wall| wall.contains(from.0, from.1)) {
                continue;
            }
            let places = steps(ways.home(&[from], from).unwrap());
            let (x, z) = places[places.len() - 1];
            let home = homes.iter().find(|it| it.area.contains(x, z)).unwrap();
            for &(x, z) in &places {
                let others = buildings.iter().filter(|it| !is_open(it.kind) && *it != home);
                for other in others {
                    assert!(!other.area.contains(x, z), "{from:?} through {other:?}");
                }
            }
        }
    }

    #[test]
    fn someone_goes_into_the_building_nearest_to_where_they_asked_to_go() {
        let map = Map::first(1);
        let (ways, homes) = ways(&map);
        for home in &homes {
            let door = Door::of(home, 0.0, 2.5);
            let from = (door.step.0 + 5.0 * home.towards.0, door.step.1 + 5.0 * home.towards.1);
            let walk = ways.home(&[from], door.step).unwrap();
            assert_eq!(steps(walk).last(), Some(&door.inside));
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
        ways.walls.push(Area::around((-1.0, 0.0), (0.8, 3.0)));
        let walk = ways.home(&[(-1.0, 0.0), (1.0, 0.0)], (-20.0, 0.0)).unwrap();
        assert_eq!(walk.place(), (1.0, 0.0));
    }

    #[test]
    fn the_door_is_on_the_front_and_to_the_right_of_who_looks_at_it() {
        let building = Building {
            kind: BuildingKind::House,
            area: Area::around((0.0, 0.0), (5.0, 3.0)),
            height: 4.0,
            towards: (0.0, 1.0),
            variant: 0,
        };
        let door = Door::of(&building, 1.5, 2.0);
        assert_eq!(door, Door { step: (1.5, 3.0 + DOORSTEP), inside: (1.5, 1.0) });
        let turned = Building { towards: (-1.0, 0.0), ..building };
        let door = Door::of(&turned, 1.5, 2.0);
        assert_eq!(door, Door { step: (-5.0 - DOORSTEP, 1.5), inside: (-3.0, 1.5) });
    }

    #[test]
    fn a_map_without_a_door_has_no_way_home() {
        assert_eq!(Ways::of(&Map::first(1), Vec::new(), &[]).home(&[(0.0, 0.0)], (0.0, 0.0)), None);
    }
}
