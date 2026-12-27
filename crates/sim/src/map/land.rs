//! The land under a whole map: ridges and valleys that its water shaped.
//!
//! A file draws the water, and [`carve`] makes the ground from it. `docs/how-to/shape-the-land.md` says how.
//! Lengths are in metres.

use std::sync::Arc;

use serde::Deserialize;

use super::Area;
use crate::{country::Laid, water::River};

mod carve;

/// Side of a square between four heights.
const STEP: f32 = 20.0;

/// The heights of a land, on a grid. Between them it is round everywhere, without an edge.
#[derive(Debug, Clone, PartialEq)]
pub struct Land {
    low: (f32, f32),
    columns: usize,
    heights: Arc<[f32]>,
}

/// What a file says about the water that a rider sees.
#[derive(Debug, Deserialize)]
struct Wet {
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
    brooks_in_the_country(file, Laid::COUNTRY)
}

/// The same on a map that lies in the country like this. Their width follows the metres of the country, so
/// that a river has the same banks on two maps.
///
/// # Errors
///
/// Returns what is wrong with the file.
pub(crate) fn brooks_in_the_country(file: &str, laid: Laid) -> Result<Vec<River>, toml::de::Error> {
    let Wet { brooks } = toml::from_str(file)?;
    let river = |it: Brook| {
        let points: Vec<_> = it.points.into_iter().map(|at| laid.out(at)).collect();
        let river = River::through(&points, it.half_width, it.depth, it.bank);
        let river = if it.spring { river.from_a_spring() } else { river };
        if laid == Laid::COUNTRY { river } else { river.laid(Laid::COUNTRY.seen_from(laid)) }
    };
    Ok(brooks.into_iter().map(river).collect())
}

impl Land {
    /// Makes the ground that a file draws. It takes a moment, so a map keeps it.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the file.
    pub(crate) fn drawn(file: &str) -> Result<Self, toml::de::Error> {
        let drawn: carve::Drawn = toml::from_str(file)?;
        if !drawn.is_sound() {
            return Err(serde::de::Error::custom("a relief file would divide by zero"));
        }
        Ok(Self { low: drawn.low, columns: drawn.size().0, heights: drawn.carve().into() })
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

    /// A brook from the north to the south, with a level place on its left bank.
    const VALLEY: &str = "zero = 10.0\nlow = [-400, -200]\nhigh = [400, 200]\nvalleys = []\n\
        brooks = [{ flat = 8, heights = [14, 10], points = [[0, -200], [0, 200]] }]\n\
        level = [{ at = [-300, 0], radius = 60, height = 25 }]";

    #[test]
    fn a_land_is_round_around_a_peak_and_goes_on_beyond_its_edge() {
        let heights = (0..25).map(|it| if it == 12 { 9.0 } else { 1.0 }).collect();
        let land = Land { low: (-40.0, -40.0), columns: 5, heights };
        let top = land.lifts(0.0, 0.0);
        assert!(top > 4.0 && top < 9.0, "{top}");
        assert!((land.lifts(12.0, 0.0) - land.lifts(-12.0, 0.0)).abs() < 1e-4);
        assert!(land.lifts(12.0, 0.0) < top && land.lifts(24.0, 0.0) < land.lifts(12.0, 0.0));
        assert!((land.lifts(-900.0, 700.0) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn a_valley_runs_down_with_its_brook_and_climbs_from_both_banks() {
        let land = Land::drawn(VALLEY).unwrap();
        assert!(land.lifts(0.0, -150.0) > land.lifts(0.0, 150.0) + 2.0);
        for side in [-1.0, 1.0] {
            let up = |away: f32| land.lifts(side * away, 0.0);
            assert!(up(60.0) > up(0.0) + 1.0 && up(150.0) > up(60.0) + 4.0, "{side}");
        }
    }

    #[test]
    fn a_level_place_has_its_height_over_the_zero_of_the_map() {
        let land = Land::drawn(VALLEY).unwrap();
        for (x, z) in [(-300.0, 0.0), (-285.0, 10.0)] {
            assert!((land.lifts(x, z) - 15.0).abs() < 0.01, "{}", land.lifts(x, z));
        }
        assert!(Land::drawn("zero = 1.0").is_err());
        let with = |more: &str| Land::drawn(&format!("{more}\n{VALLEY}"));
        assert!(with("flanks = 0.5").is_ok() && with("flanks = 0.0").is_err());
        let terrace = |to: f32| with(&format!("terrace = {{ from = 5, to = {to}, height = 4 }}"));
        assert!(terrace(14.0).is_ok() && terrace(5.0).is_err());
        assert!(Land::drawn(&VALLEY.replace("height = 25", "height = 25, over = 0")).is_err());
    }

    #[test]
    fn a_brook_of_a_file_starts_at_its_spring() {
        let file = "zero = 1.0\nbrooks = [{ half_width = 2.0, depth = 1.0, bank = 2.0, spring = true, \
                    points = [[0.0, 0.0], [0.0, 60.0], [0.0, 120.0]] }]";
        let waters = crate::water::Waters::new(brooks(file).unwrap(), &[]);
        assert!(waters.depth(0.0, 1.0) == 0.0 && waters.depth(0.0, 60.0) > 0.1);
    }
}
