//! Many lots of a map, so that a question about one place only looks at those close to it.

use std::collections::HashMap;

use super::{Area, Lot};

/// Side of a cell, in metres: most houses lie in one to four of them.
const CELL: f32 = 16.0;

/// Lots, and which of them lie in each cell of the ground.
#[derive(Debug, Clone, Default)]
pub struct Lots {
    all: Vec<Lot>,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

impl Lots {
    /// All of them, in the order in which they came.
    pub fn iter(&self) -> impl Iterator<Item = &Lot> {
        self.all.iter()
    }

    /// Whether one of them shares more than an edge with this one.
    #[must_use]
    pub fn overlap(&self, lot: impl Into<Lot>) -> bool {
        let lot = lot.into();
        let is_on = |it: &u32| self.all[*it as usize].overlaps(lot);
        cells(&lot.bounds())
            .any(|cell| self.cells.get(&cell).is_some_and(|it| it.iter().any(is_on)))
    }

    /// Those that are less than this far from a place, in the order in which they came.
    #[must_use]
    pub fn near(&self, (x, z): (f32, f32), far: f32) -> Vec<Lot> {
        let around = Area::around((x, z), (far, far));
        let mut near: Vec<u32> =
            cells(&around).filter_map(|cell| self.cells.get(&cell)).flatten().copied().collect();
        near.sort_unstable();
        near.dedup();
        let near = near.into_iter().map(|it| self.all[it as usize]);
        near.filter(|lot| lot.distance(x, z) < far).collect()
    }
}

/// The cells that an area touches.
fn cells(area: &Area) -> impl Iterator<Item = (i32, i32)> + use<> {
    let of = |at: f32| (at / CELL).floor() as i32;
    let rows = of(area.low.1)..=of(area.high.1);
    (of(area.low.0)..=of(area.high.0))
        .flat_map(move |column| rows.clone().map(move |row| (column, row)))
}

impl Extend<Lot> for Lots {
    fn extend<I: IntoIterator<Item = Lot>>(&mut self, lots: I) {
        for lot in lots {
            let number = self.all.len() as u32;
            for cell in cells(&lot.bounds()) {
                self.cells.entry(cell).or_default().push(number);
            }
            self.all.push(lot);
        }
    }
}

impl FromIterator<Lot> for Lots {
    fn from_iter<I: IntoIterator<Item = Lot>>(lots: I) -> Self {
        let mut all = Self::default();
        all.extend(lots);
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cells_change_no_answer() {
        let mut rng = fastrand::Rng::with_seed(7);
        let mut lot = |size: f32| {
            let mut to = |most: f32| (rng.f32() - 0.5) * most;
            let (middle, turn) = ((to(400.0), to(400.0)), to(6.0));
            let half = (to(size).abs() + 0.5, to(size).abs() + 0.5);
            Lot::around(middle, half, (turn.cos(), turn.sin()))
        };
        let all: Vec<Lot> = (0..300).map(|_| lot(30.0)).collect();
        let lots: Lots = all.iter().copied().collect();
        for _ in 0..500 {
            let asked = lot(8.0);
            assert_eq!(lots.overlap(asked), all.iter().any(|it| it.overlaps(asked)));
            let (x, z) = asked.middle();
            let near: Vec<Lot> =
                all.iter().filter(|it| it.distance(x, z) < 25.0).copied().collect();
            assert_eq!(lots.near((x, z), 25.0), near);
        }
    }
}
