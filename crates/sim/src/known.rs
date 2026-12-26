//! What the driver has on his map: the main roads from the first day, each shortcut once he has
//! ridden it, where he already was, and the point that he picked.
//!
//! The map only ever learns where he goes. It never knows where the police or the bandits are, because
//! reading the clues in the street must stay useful.

use std::collections::BTreeSet;

use crate::{
    map::{HALF_WIDTH, Life, Map, Street},
    shortcut::Shortcut,
};

mod river;
mod seen;

pub use river::guessed;
pub use seen::{CELL, Seen};

/// How far from every crossing a driver must be on a shortcut to have found it, in metres. Closer
/// than this, he may only be crossing it.
const FOUND_AFTER: f32 = 15.0;
/// How far apart the points of a ridden road are, in metres.
pub const RIDDEN_EVERY: f32 = 10.0;
/// The driver has reached the point that he picked within this distance, in metres.
const REACHED: f32 = 12.0;

/// Whoever is this close to the middle of a yard has found the way through it, in metres.
const IN_THE_YARD: f32 = 4.0;

/// What a street is on the small map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Road {
    /// Everybody knows it.
    Main,
    /// The driver found it.
    Shortcut,
}

/// A point on whole metres, `x` before `z`.
type Point = (i32, i32);

/// What the driver found. It keeps a shortcut by where it starts and ends, and the rest by where it
/// is, so that a new street on the map changes nothing for the others.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Known {
    found: Vec<Ends>,
    /// The middles of the yards that he rode through.
    yards: BTreeSet<Point>,
    ridden: BTreeSet<Point>,
    visited: BTreeSet<Point>,
    picked: Option<Point>,
}

fn point((x, z): (f32, f32)) -> Point {
    (x.round() as i32, z.round() as i32)
}

fn place((x, z): Point) -> (f32, f32) {
    (x as f32, z as f32)
}

type Ends = ((f32, f32), (f32, f32));

fn middle(yard: &Shortcut) -> Point {
    point(yard.way().point(yard.middle(), 0.0))
}

fn is_main(street: &Street) -> bool {
    street.main || street.life == Life::Axis
}

impl Known {
    /// The driver is at `x`, `z`. Returns whether the map changed.
    pub fn ride(&mut self, map: &Map, x: f32, z: f32) -> bool {
        let before = (self.shortcuts(), self.ridden.len(), self.picked);
        for street in &map.streets {
            let place = street.locate(x, z);
            if place.beyond > 0.0 || place.across.abs() > HALF_WIDTH {
                continue;
            }
            // The nearest of the points in the middle of the road.
            let along = (place.along / RIDDEN_EVERY).round() * RIDDEN_EVERY;
            let middle = street.point(along.clamp(0.0, street.length()), 0.0);
            self.ridden.insert(point(middle));
            if is_main(street) || self.has(street) {
                continue;
            }
            let lane = || map.streets.iter().filter(|part| part.lane == street.lane);
            // Nobody gets that far from both ends of a short block.
            let longest = lane().map(Street::length).fold(0.0, f32::max);
            let far = FOUND_AFTER.min(longest * 0.4);
            let mut crossings = map.crossings().into_iter().filter(|at| street.passes(*at));
            if crossings.all(|at| (at.0 - x).hypot(at.1 - z) > far) {
                // Whoever rides a part of a lane that bends knows where the rest goes.
                self.found.extend(lane().map(|part| (part.from, part.to)));
            }
        }
        for yard in &map.shortcuts {
            let place = yard.way().locate(x, z);
            if (place.along - yard.middle()).hypot(place.across) < IN_THE_YARD {
                self.yards.insert(middle(yard));
            }
        }
        if self.picked().is_some_and(|(to_x, to_z)| (to_x - x).hypot(to_z - z) < REACHED) {
            self.picked = None;
        }
        (self.shortcuts(), self.ridden.len(), self.picked) != before
    }

    /// The driver stopped at this place. Returns whether it is new to him.
    pub fn visit(&mut self, at: (f32, f32)) -> bool {
        self.visited.insert(point(at))
    }

    /// The player picks a point to ride to, or none.
    pub fn pick(&mut self, at: Option<(f32, f32)>) {
        self.picked = at.map(point);
    }

    /// The point that the player picked, until the driver reaches it.
    #[must_use]
    pub fn picked(&self) -> Option<(f32, f32)> {
        self.picked.map(place)
    }

    /// Points in the middle of each road that the driver rode, [`RIDDEN_EVERY`] metres apart.
    pub fn ridden(&self) -> impl ExactSizeIterator<Item = (f32, f32)> {
        self.ridden.iter().copied().map(place)
    }

    /// The places where the driver stopped.
    pub fn visited(&self) -> impl ExactSizeIterator<Item = (f32, f32)> {
        self.visited.iter().copied().map(place)
    }

    /// How many shortcuts he found, those through yards included.
    #[must_use]
    pub fn shortcuts(&self) -> usize {
        self.found.len() + self.yards.len()
    }

    /// Whether he found the way through this yard.
    #[must_use]
    pub fn has_found(&self, yard: &Shortcut) -> bool {
        self.yards.contains(&middle(yard))
    }

    fn has(&self, street: &Street) -> bool {
        self.found.contains(&(street.from, street.to))
    }

    /// What this street is on the small map, or `None` when the driver does not know it.
    #[must_use]
    pub fn road(&self, street: &Street) -> Option<Road> {
        if is_main(street) { Some(Road::Main) } else { self.has(street).then_some(Road::Shortcut) }
    }

    /// One line for each thing that he knows.
    #[must_use]
    pub fn to_text(&self) -> String {
        let shortcut = |((x, z), (to_x, to_z)): &Ends| format!("shortcut {x} {z} {to_x} {to_z}\n");
        let points = |name, points: Vec<&Point>| {
            points.into_iter().map(|(x, z)| format!("{name} {x} {z}\n")).collect::<String>()
        };
        self.found.iter().map(shortcut).collect::<String>()
            + &points("yard", self.yards.iter().collect())
            + &points("ridden", self.ridden.iter().collect())
            + &points("visited", self.visited.iter().collect())
            + &points("picked", self.picked.iter().collect())
    }

    /// Reads the lines it knows, and skips every other one.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        fn numbers<T: std::str::FromStr, const N: usize>(words: &str) -> Option<[T; N]> {
            let numbers: Result<Vec<T>, _> = words.split_whitespace().map(str::parse).collect();
            numbers.ok()?.try_into().ok()
        }
        let mut known = Self::default();
        for (name, words) in text.lines().filter_map(|line| line.split_once(' ')) {
            let point = || numbers(words).map(|[x, z]| (x, z));
            match name {
                "shortcut" => known
                    .found
                    .extend(numbers(words).map(|[x, z, to_x, to_z]| ((x, z), (to_x, to_z)))),
                "yard" => known.yards.extend(point()),
                "ridden" => known.ridden.extend(point()),
                "visited" => known.visited.extend(point()),
                "picked" => known.picked = point(),
                _ => {}
            }
        }
        known
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On the quiet street, far from its crossings.
    const QUIET: (f32, f32) = (-38.0, 112.4);

    fn roads(map: &Map, known: &Known) -> (usize, usize) {
        let count =
            |wanted| map.streets.iter().filter(|street| known.road(street) == Some(wanted)).count();
        (count(Road::Main), count(Road::Shortcut))
    }

    #[test]
    fn a_new_driver_knows_the_main_roads_and_no_shortcut() {
        let map = Map::first(1);
        let main = map.streets.iter().filter(|it| is_main(it)).count();
        assert!(main > 4 && main * 10 < map.streets.len(), "{main}");
        assert_eq!(roads(&map, &Known::default()), (main, 0));
    }

    #[test]
    fn a_ride_through_a_shortcut_finds_that_one_only_once() {
        let (map, mut known) = (Map::first(1), Known::default());
        assert!(known.ride(&map, QUIET.0, QUIET.1));
        assert!(!known.ride(&map, QUIET.0 - 1.0, QUIET.1), "nothing new");
        // The whole lane, with each of its parts.
        let lane = map.streets.iter().find(|street| street.passes(QUIET)).unwrap().lane;
        let parts = map.streets.iter().filter(|street| street.lane == lane).count();
        assert_eq!(
            (roads(&map, &known), known.shortcuts()),
            ((roads(&map, &Known::default()).0, parts), parts)
        );
    }

    #[test]
    fn a_yard_is_found_in_its_middle_and_not_at_its_opening() {
        let (map, mut known) = (Map::first(21), Known::default());
        let yard = &map.shortcuts[0];
        let mut ride = |along| {
            let (x, z) = yard.way().point(along, 0.5);
            known.ride(&map, x, z);
            known.has_found(yard)
        };
        assert!(!ride(yard.openings[0].along));
        assert!(ride(yard.middle()));
        assert_eq!(map.shortcuts.iter().filter(|it| known.has_found(it)).count(), 1);
        assert_eq!(Known::from_text(&known.to_text()), known);
    }

    #[test]
    fn a_ride_along_the_main_street_finds_no_shortcut() {
        let (map, mut known) = (Map::first(1), Known::default());
        for metre in -329_i16..230 {
            known.ride(&map, 2.0, f32::from(metre));
        }
        assert_eq!(known.shortcuts(), 0);
        // One point every 10 m, and one on each of the roads that he crossed.
        assert!((56..=90).contains(&known.ridden().len()), "{}", known.ridden().len());
    }

    #[test]
    fn a_driver_behind_the_houses_finds_nothing() {
        let mut known = Known::default();
        assert!(!known.ride(&Map::first(1), QUIET.0, QUIET.1 + 20.0));
    }

    #[test]
    fn the_picked_point_goes_once_the_driver_is_there() {
        let (map, mut known) = (Map::first(1), Known::default());
        known.pick(Some((0.0, 60.0)));
        known.ride(&map, 0.0, 30.0);
        assert_eq!(known.picked(), Some((0.0, 60.0)));
        assert!(known.ride(&map, 0.0, 50.0));
        assert_eq!(known.picked(), None);
    }

    #[test]
    fn a_second_stop_at_a_place_is_not_new() {
        let mut known = Known::default();
        assert!(known.visit((16.0, -137.0)));
        assert!(!known.visit((16.0, -137.0)));
        assert_eq!(known.visited().collect::<Vec<_>>(), [(16.0, -137.0)]);
    }

    #[test]
    fn every_shortcut_can_be_found() {
        let (map, mut known) = (Map::first(1), Known::default());
        for street in &map.streets {
            for step in 0_u8..=20 {
                let share = f32::from(step) / 20.0;
                let mix = |from: f32, to: f32| from + (to - from) * share;
                known.ride(&map, mix(street.from.0, street.to.0), mix(street.from.1, street.to.1));
            }
        }
        let main = map.streets.iter().filter(|it| is_main(it)).count();
        assert_eq!(roads(&map, &known), (main, map.streets.len() - main));
    }

    #[test]
    fn everything_comes_back_from_its_text() {
        let mut known = Known::default();
        known.ride(&Map::first(1), QUIET.0, QUIET.1);
        known.visit((16.0, -137.0));
        known.pick(Some((-40.0, 90.0)));
        assert_eq!(Known::from_text(&known.to_text()), known);
    }

    #[test]
    fn a_damaged_text_keeps_the_lines_that_it_can_read() {
        let text = "shortcut 1 2 3\nnoise\nshortcut 1 2 x 4\nshortcut 1 2 3 4\nridden 5\n";
        let known = Known::from_text(text);
        assert_eq!(known.found, [((1.0, 2.0), (3.0, 4.0))]);
        assert_eq!(known.ridden().len(), 0);
    }
}
