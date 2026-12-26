//! The land under a whole map: ridges and valleys that its water shaped.
//!
//! `scripts/relief/carve.py` makes a file of heights from the brooks of a map.
//! `docs/how-to/shape-the-land.md` says how. Lengths are in metres.

use std::sync::Arc;

use serde::Deserialize;

use super::Area;
use crate::water::River;

/// Side of a square between four heights. The script has it too.
const STEP: f32 = 20.0;

/// The heights of a land, on a grid. Between them it is round everywhere, without an edge.
#[derive(Debug, Clone, PartialEq)]
pub struct Land {
    low: (f32, f32),
    columns: usize,
    heights: Arc<[f32]>,
}

/// What a file says about the water of a land. The script reads the rest.
#[derive(Debug, Deserialize)]
struct Drawn {
    brooks: Vec<Brook>,
}

#[derive(Debug, Deserialize)]
struct Brook {
    half_width: f32,
    depth: f32,
    bank: f32,
    /// Whether it starts at a spring, and not on another map.
    spring: bool,
    points: Vec<(f32, f32)>,
}

/// The brooks of a land, out of its file.
///
/// # Errors
///
/// Returns what is wrong with the file.
pub(crate) fn brooks(file: &str) -> Result<Vec<River>, toml::de::Error> {
    let Drawn { brooks } = toml::from_str(file)?;
    let river = |it: Brook| {
        let river = River::through(&it.points, it.half_width, it.depth, it.bank);
        if it.spring { river.from_a_spring() } else { river }
    };
    Ok(brooks.into_iter().map(river).collect())
}

impl Land {
    /// Reads the heights that the script wrote: where the first one is, how many stand side by side and
    /// one behind the other, then all of them in centimetres, row by row. `None` when some are missing.
    pub(crate) fn read(file: &[u8]) -> Option<Self> {
        let (numbers, []) = file.as_chunks::<2>() else { return None };
        let mut numbers = numbers.iter().map(|it| i16::from_le_bytes(*it));
        let mut next = || numbers.next();
        let (low_x, low_z, columns, rows) = (next()?, next()?, next()?, next()?);
        let (columns, rows) = (usize::try_from(columns).ok()?, usize::try_from(rows).ok()?);
        let heights: Arc<[f32]> = numbers.map(|it| f32::from(it) / 100.0).collect();
        let is_whole = columns > 0 && rows > 0 && heights.len() == columns * rows;
        is_whole.then_some(Self { low: (low_x.into(), low_z.into()), columns, heights })
    }

    /// How far the land lifts the ground here. Beyond its edge, it goes on as high as there.
    #[must_use]
    pub fn lifts(&self, x: f32, z: f32) -> f32 {
        let (across, down) = ((x - self.low.0) / STEP, (z - self.low.1) / STEP);
        let (column, row) = (across.floor(), down.floor());
        let (right, below) = (shares(across - column), shares(down - row));
        let rows = self.heights.len() / self.columns;
        let last = |count: usize| count as i32 - 1;
        let near = |first: f32, step: usize, count: usize| {
            (first as i32 + step as i32 - 1).clamp(0, last(count)) as usize
        };
        let row_of = |step: usize| {
            let first = near(row, step, rows) * self.columns;
            let heights = right.iter().enumerate();
            heights
                .map(|(at, share)| share * self.heights[first + near(column, at, self.columns)])
                .sum::<f32>()
        };
        below.iter().enumerate().map(|(step, share)| share * row_of(step)).sum()
    }

    /// Whether the ground of this area is anywhere higher or lower than zero.
    #[must_use]
    pub fn touches(&self, area: &Area) -> bool {
        let (x, z) = area.middle();
        super::Lot::from(*area)
            .corners()
            .into_iter()
            .chain([(x, z)])
            .any(|(x, z)| self.lifts(x, z) != 0.0)
    }
}

/// How much each of four heights in a row counts at a place this far from the second one to the third.
fn shares(at: f32) -> [f32; 4] {
    let back = 1.0 - at;
    let near = |it: f32| (3.0 * it * it * it - 6.0 * it * it + 4.0) / 6.0;
    [back * back * back / 6.0, near(at), near(back), at * at * at / 6.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Five heights each way: a peak of 9 m in the middle of ground at 1 m.
    fn peak() -> Vec<u8> {
        let mut numbers = vec![-40_i16, -40, 5, 5];
        numbers.extend((0..25).map(|it| if it == 12 { 900 } else { 100 }));
        numbers.into_iter().flat_map(i16::to_le_bytes).collect()
    }

    #[test]
    fn a_land_is_round_around_a_peak_and_goes_on_beyond_its_edge() {
        let land = Land::read(&peak()).unwrap();
        let top = land.lifts(0.0, 0.0);
        assert!(top > 4.0 && top < 9.0, "{top}");
        assert!((land.lifts(12.0, 0.0) - land.lifts(-12.0, 0.0)).abs() < 1e-4);
        assert!(land.lifts(12.0, 0.0) < top && land.lifts(24.0, 0.0) < land.lifts(12.0, 0.0));
        assert!((land.lifts(-900.0, 700.0) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn a_file_without_all_its_heights_is_refused() {
        let file = peak();
        assert!(Land::read(&file[..file.len() - 2]).is_none());
        assert!(Land::read(&file[..file.len() - 1]).is_none());
        assert!(Land::read(&[]).is_none());
    }

    #[test]
    fn a_brook_of_a_file_starts_at_its_spring() {
        let file = "zero = 1.0\nbrooks = [{ half_width = 2.0, depth = 1.0, bank = 2.0, spring = true, \
                    points = [[0.0, 0.0], [0.0, 60.0], [0.0, 120.0]] }]";
        let waters = crate::water::Waters::new(brooks(file).unwrap(), &[]);
        assert!(waters.depth(0.0, 1.0) == 0.0 && waters.depth(0.0, 60.0) > 0.1);
    }
}
