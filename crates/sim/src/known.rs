//! The streets that the driver has on his small map: the main roads from the first day, and each
//! shortcut once he has ridden it.
//!
//! The map only ever learns streets. It never knows where the police or the bandits are, because
//! reading the clues in the street must stay useful.

use crate::map::{HALF_WIDTH, Life, Map, Street};

/// How far from every crossing a driver must be on a shortcut to have found it, in metres. Closer
/// than this, he may only be crossing it.
const FOUND_AFTER: f32 = 15.0;

/// What a street is on the small map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Road {
    /// Everybody knows it.
    Main,
    /// The driver found it.
    Shortcut,
}

/// The shortcuts that the driver found, by where they start and end. A new street on the map
/// changes nothing for the others.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Known {
    found: Vec<Ends>,
}

type Ends = ((f32, f32), (f32, f32));

fn is_main(street: &Street) -> bool {
    street.main || street.life == Life::Axis
}

impl Known {
    /// The driver is at `x`, `z`. Returns whether he just found a shortcut.
    pub fn ride(&mut self, map: &Map, x: f32, z: f32) -> bool {
        let before = self.found.len();
        for street in map.streets.iter().filter(|street| !is_main(street)) {
            let place = street.locate(x, z);
            let on_it = place.beyond == 0.0 && place.across.abs() <= HALF_WIDTH;
            if !on_it || self.has(street) {
                continue;
            }
            let mut crossings = map.crossings().into_iter().filter(|at| street.passes(*at));
            if crossings.all(|at| (at.0 - x).hypot(at.1 - z) > FOUND_AFTER) {
                // Whoever rides a part of a lane that bends knows where the rest goes.
                let lane = map.streets.iter().filter(|part| part.lane == street.lane);
                self.found.extend(lane.map(|part| (part.from, part.to)));
            }
        }
        self.found.len() > before
    }

    fn has(&self, street: &Street) -> bool {
        self.found.contains(&(street.from, street.to))
    }

    /// What this street is on the small map, or `None` when the driver does not know it.
    #[must_use]
    pub fn road(&self, street: &Street) -> Option<Road> {
        if is_main(street) { Some(Road::Main) } else { self.has(street).then_some(Road::Shortcut) }
    }

    /// One line for each shortcut.
    #[must_use]
    pub fn to_text(&self) -> String {
        let line = |((x, z), (to_x, to_z)): &Ends| format!("shortcut {x} {z} {to_x} {to_z}\n");
        self.found.iter().map(line).collect()
    }

    /// Reads the lines it knows, and skips every other one.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let read = |line: &str| {
            let numbers = line.strip_prefix("shortcut ")?.split_whitespace();
            let numbers: Vec<f32> = numbers.map(str::parse).collect::<Result<_, _>>().ok()?;
            let &[x, z, to_x, to_z] = numbers.as_slice() else { return None };
            Some(((x, z), (to_x, to_z)))
        };
        Self { found: text.lines().filter_map(read).collect() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On the quiet street, far from its crossings.
    const QUIET: (f32, f32) = (-124.0, 4.0);

    fn roads(map: &Map, known: &Known) -> (usize, usize) {
        let count =
            |wanted| map.streets.iter().filter(|street| known.road(street) == Some(wanted)).count();
        (count(Road::Main), count(Road::Shortcut))
    }

    #[test]
    fn a_new_driver_knows_the_main_roads_and_no_shortcut() {
        assert_eq!(roads(&Map::first(1), &Known::default()), (4, 0));
    }

    #[test]
    fn a_ride_through_a_shortcut_finds_that_one_only_once() {
        let (map, mut known) = (Map::first(1), Known::default());
        assert!(known.ride(&map, QUIET.0, QUIET.1));
        assert!(!known.ride(&map, QUIET.0, QUIET.1 - 5.0));
        // The whole lane, with each of its parts.
        let lane = map.streets.iter().find(|street| street.passes(QUIET)).unwrap().lane;
        let parts = map.streets.iter().filter(|street| street.lane == lane).count();
        assert_eq!(roads(&map, &known), (4, parts));
    }

    #[test]
    fn a_ride_along_the_main_street_finds_no_shortcut() {
        let (map, mut known) = (Map::first(1), Known::default());
        for metre in -860_i16..300 {
            assert!(!known.ride(&map, 2.0, f32::from(metre)), "at {metre}");
        }
    }

    #[test]
    fn a_driver_behind_the_houses_finds_nothing() {
        let mut known = Known::default();
        assert!(!known.ride(&Map::first(1), QUIET.0 + 20.0, QUIET.1));
    }

    #[test]
    fn every_shortcut_can_be_found() {
        let (map, mut known) = (Map::first(1), Known::default());
        for street in &map.streets {
            for step in 0_u8..=100 {
                let share = f32::from(step) / 100.0;
                let mix = |from: f32, to: f32| from + (to - from) * share;
                known.ride(&map, mix(street.from.0, street.to.0), mix(street.from.1, street.to.1));
            }
        }
        assert_eq!(roads(&map, &known), (4, map.streets.len() - 4));
    }

    #[test]
    fn the_shortcuts_come_back_from_their_text() {
        let mut known = Known::default();
        known.ride(&Map::first(1), QUIET.0, QUIET.1);
        assert_eq!(Known::from_text(&known.to_text()), known);
    }

    #[test]
    fn a_damaged_text_keeps_the_lines_that_it_can_read() {
        let text = "shortcut 1 2 3\nnoise\nshortcut 1 2 x 4\nshortcut 1 2 3 4\n";
        assert_eq!(Known::from_text(text).found, [((1.0, 2.0), (3.0, 4.0))]);
    }
}
