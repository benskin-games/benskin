//! How much of a map the driver has uncovered: what is near the roads that he rode, and more around
//! each place where he brought someone or stopped. A quest can uncover a place in the same way, with
//! [`Known::visit`].

use super::Known;
use crate::{
    country::Reach,
    map::{Area, Map},
};

/// He sees this far from a road that he rides, in metres: as far as the small map shows.
const FROM_THE_ROAD: f32 = 110.0;
/// He learns this much around a place that he visited, in metres.
const AROUND_A_PLACE: f32 = 250.0;
/// Where he only knows that the river goes on, this much land shows beside the water, in metres.
const FROM_THE_RIVER: f32 = 40.0;
/// The edge of what he saw fades over this many metres.
const FADES: f32 = 40.0;
/// One cell of the picture, in metres.
pub const CELL: f32 = 20.0;
/// From one place of a street that counts to the next, in metres.
const COUNTS_EVERY: f32 = 20.0;

/// What the driver has uncovered of one map: a picture of cells, from 0 for one that he never saw to
/// 255. They lie in rows, from the corner with the lowest `x` and `z`.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    area: Area,
    columns: usize,
    cells: Vec<u8>,
}

impl Seen {
    /// What this driver saw in the area of a map.
    #[must_use]
    pub fn of(area: Area, known: &Known) -> Self {
        let mut seen = Self::nothing(area);
        known.ridden().for_each(|at| seen.uncover(at, FROM_THE_ROAD));
        known.visited().for_each(|at| seen.uncover(at, AROUND_A_PLACE));
        seen
    }

    /// Only the banks of this part of the river, which he [knows but never saw](super::guessed).
    #[must_use]
    pub fn banks(area: Area, river: &[Reach]) -> Self {
        let mut seen = Self::nothing(area);
        river.iter().for_each(|reach| seen.uncover(reach.at, reach.half_width + FROM_THE_RIVER));
        seen
    }

    fn nothing(area: Area) -> Self {
        let count = |metres: f32| (metres / CELL).ceil().max(1.0) as usize;
        let (columns, rows) = (count(area.size().0), count(area.size().1));
        Self { area, columns, cells: vec![0; columns * rows] }
    }

    fn uncover(&mut self, (x, z): (f32, f32), far: f32) {
        let reach = far + FADES / 2.0;
        let rows = self.cells.len() / self.columns;
        let near = |at: f32, low: f32, count: usize| {
            // A negative number becomes 0.
            let cell = |metres: f32| ((metres - low) / CELL) as usize;
            cell(at - reach)..(cell(at + reach) + 1).min(count)
        };
        for row in near(z, self.area.low.1, rows) {
            for column in near(x, self.area.low.0, self.columns) {
                let (to_x, to_z) = self.middle(column, row);
                let inside = (reach - (to_x - x).hypot(to_z - z)) / FADES;
                let cell = &mut self.cells[row * self.columns + column];
                *cell = (*cell).max((inside.clamp(0.0, 1.0) * 255.0) as u8);
            }
        }
    }

    fn middle(&self, column: usize, row: usize) -> (f32, f32) {
        let middle = |low: f32, step: usize| low + (step as f32 + 0.5) * CELL;
        (middle(self.area.low.0, column), middle(self.area.low.1, row))
    }

    /// Whether the driver saw this place.
    #[must_use]
    pub fn shows(&self, x: f32, z: f32) -> bool {
        if !self.area.contains(x, z) {
            return false;
        }
        let cell = |at: f32, low: f32| ((at - low) / CELL) as usize;
        let (column, row) = (cell(x, self.area.low.0), cell(z, self.area.low.1));
        let cell = self.cells.get(row * self.columns + column.min(self.columns - 1));
        cell.is_some_and(|cell| *cell > 127)
    }

    /// The share of the streets of this map that he saw, from 0 to 1.
    #[must_use]
    pub fn share(&self, map: &Map) -> f32 {
        let (mut all, mut saw) = (0_u32, 0_u32);
        for street in &map.streets {
            for step in 0..=(street.length() / COUNTS_EVERY) as u16 {
                let (x, z) = street.point(f32::from(step) * COUNTS_EVERY, 0.0);
                all += 1;
                saw += u32::from(self.shows(x, z));
            }
        }
        saw as f32 / all.max(1) as f32
    }

    /// The cells, and how many are in a row.
    #[must_use]
    pub fn cells(&self) -> (&[u8], usize) {
        (&self.cells, self.columns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::Region;

    fn whole(map: &Map) -> Area {
        map.ground.iter().copied().reduce(Area::with).unwrap()
    }

    fn seen(map: &Map, known: &Known) -> Seen {
        Seen::of(whole(map), known)
    }

    #[test]
    fn a_new_driver_has_seen_nothing() {
        let map = Map::first(21);
        let seen = seen(&map, &Known::default());
        assert!(!seen.shows(0.0, 0.0));
        assert_eq!(seen.share(&map), 0.0);
    }

    #[test]
    fn a_ride_uncovers_what_is_near_the_road_and_nothing_far_from_it() {
        let (map, mut known) = (Map::first(21), Known::default());
        assert!(known.ride(&map, 0.0, 40.0));
        let seen = seen(&map, &known);
        assert!(seen.shows(0.0, 40.0) && seen.shows(-80.0, 40.0) && seen.shows(0.0, 120.0));
        assert!(!seen.shows(-160.0, 40.0) && !seen.shows(0.0, 200.0));
        let share = seen.share(&map);
        assert!(share > 0.0 && share < 0.1, "{share}");
    }

    #[test]
    fn a_place_where_he_brought_someone_uncovers_more_than_a_road() {
        let (map, mut known) = (Map::first(21), Known::default());
        known.visit((0.0, 40.0));
        let seen = seen(&map, &known);
        assert!(seen.shows(-200.0, 40.0) && !seen.shows(-300.0, 40.0));
    }

    #[test]
    fn only_the_banks_of_a_river_show_where_he_never_was() {
        let area = Area { low: (0.0, 0.0), high: (400.0, 400.0) };
        let river = [100.0, 200.0].map(|x| Reach { at: (x, 200.0), half_width: 5.0 });
        let seen = Seen::banks(area, &river);
        assert!(seen.shows(100.0, 200.0) && seen.shows(200.0, 225.0));
        let lake = [Reach { at: (200.0, 200.0), half_width: 70.0 }];
        assert!(Seen::banks(area, &lake).shows(200.0, 290.0), "the shore of a lake");
        assert!(!seen.shows(100.0, 290.0) && !seen.shows(300.0, 200.0));
    }

    #[test]
    fn whoever_rides_everywhere_has_seen_every_street() {
        for map in Region::ALL.map(|region| Map::of(region, 21)) {
            let mut known = Known::default();
            for street in &map.streets {
                for step in 0..=(street.length() / 50.0) as u16 {
                    known.visit(street.point(f32::from(step) * 50.0, 0.0));
                }
            }
            assert_eq!(seen(&map, &known).share(&map), 1.0, "{:?}", map.region);
        }
    }

    #[test]
    fn a_place_outside_of_the_map_never_shows() {
        let (map, mut known) = (Map::first(21), Known::default());
        let (x, z) = whole(&map).high;
        known.visit((x, z));
        let seen = seen(&map, &known);
        assert!(seen.shows(x - 5.0, z - 5.0) && !seen.shows(x + 5.0, z - 5.0));
    }
}
