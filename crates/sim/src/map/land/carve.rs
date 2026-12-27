//! Makes the ground of a map from its water. Each valley climbs from its water, and a ridge stands where
//! two valleys meet. `docs/how-to/shape-the-land.md` says how to draw one.
//!
//! It only adds, multiplies and takes square roots, so each machine makes the same ground.

use serde::Deserialize;

use super::STEP;
use crate::relief::noise;

type Place = (f32, f32);

/// The longest piece of a water, in metres.
const PIECE: f32 = 20.0;
/// Water further away than this hardly shapes the ground, in metres.
const REACH: f32 = 1000.0;
/// Beside the flat ground at the water, a flank gets steeper over so many metres.
const EASES: f32 = 50.0;
/// Then it climbs by so much for each metre.
const FLANK: f32 = 0.092;
/// It ends in the broad back of a hill, about so many metres up.
const TOP: f32 = 26.0;
/// No ground climbs by more for each metre.
const STEEPEST: f32 = 0.1;
/// Around a level place, the ground goes back to its own height over so many metres, or as its file says.
const LEVELS_OVER: f32 = 75.0;

/// What a file says about the ground of a map.
#[derive(Debug, Deserialize)]
pub(super) struct Drawn {
    /// The height above the sea that is zero on the map.
    zero: f32,
    /// How high its hills stand over their valleys, as a share of old ones.
    #[serde(default = "old")]
    flanks: f32,
    /// Makes a plain and plateaus out of its hills.
    terrace: Option<Terrace>,
    pub(super) low: Place,
    high: Place,
    brooks: Vec<Water>,
    valleys: Vec<Water>,
    level: Vec<Level>,
}

/// The share of old hills.
fn old() -> f32 {
    1.0
}

/// A plain at zero up to one height of the hills, and a level plateau, so many metres high, from another.
#[derive(Debug, Clone, Copy, Deserialize)]
struct Terrace {
    from: f32,
    to: f32,
    height: f32,
}

/// Water that shapes the ground, from its start to its end.
#[derive(Debug, Deserialize)]
struct Water {
    /// So many metres of ground are flat on each side.
    flat: f32,
    /// From the first point to the last one, as far from each other.
    heights: Vec<f32>,
    points: Vec<Place>,
}

/// A place where the ground is level: at its own height when the file names none.
#[derive(Debug, Deserialize)]
struct Level {
    at: Place,
    radius: f32,
    height: Option<f32>,
    /// The ground around it goes back to its own height over so many metres.
    #[serde(default = "levels_over")]
    over: f32,
}

fn levels_over() -> f32 {
    LEVELS_OVER
}

/// A short straight piece of a water, with the height at both ends.
struct Piece {
    from: Place,
    way: Place,
    length: f32,
    heights: (f32, f32),
    flat: f32,
}

impl Drawn {
    /// Without what would divide by zero.
    pub(super) fn is_sound(&self) -> bool {
        self.flanks > 0.0
            && self.terrace.is_none_or(|terrace| terrace.to > terrace.from)
            && self.level.iter().all(|level| level.over > 0.0)
    }

    /// How many heights stand side by side, and one behind the other.
    pub(super) fn size(&self) -> (usize, usize) {
        let count = |low: f32, high: f32| ((high - low) / STEP).max(0.0) as usize + 1;
        (count(self.low.0, self.high.0), count(self.low.1, self.high.1))
    }

    /// The heights of the ground over the zero of the map, row by row.
    pub(super) fn carve(&self) -> Vec<f32> {
        let (columns, rows) = self.size();
        let waters = self.brooks.iter().chain(&self.valleys);
        let pieces: Vec<Piece> = waters.flat_map(Water::pieces).collect();
        let place = |at: usize| {
            let (column, row) = (at % columns, at / columns);
            (self.low.0 + column as f32 * STEP, self.low.1 + row as f32 * STEP)
        };
        let mut heights: Vec<f32> =
            (0..columns * rows).map(|at| height(&pieces, self.flanks, place(at))).collect();
        if let Some(terrace) = self.terrace {
            for height in &mut heights {
                *height = terrace.lifts(*height);
            }
        }
        cut_what_is_steep(&mut heights, columns);
        if self.terrace.is_some() {
            round_off(&mut heights, columns);
        }
        for level in &self.level {
            level.press(&mut heights, place);
        }
        cut_what_is_steep(&mut heights, columns);
        heights.into_iter().map(|height| height - self.zero).collect()
    }
}

impl Terrace {
    fn lifts(self, height: f32) -> f32 {
        let share = ((height - self.from) / (self.to - self.from)).clamp(0.0, 1.0);
        self.height * share * share * (3.0 - 2.0 * share)
    }
}

impl Water {
    fn pieces(&self) -> Vec<Piece> {
        let ends = || self.points.windows(2).map(|it| (it[0], it[1]));
        let whole: f32 = ends().map(|(from, to)| away(from, to)).sum();
        let mut before = 0.0;
        let mut all = Vec::new();
        for (from, to) in ends() {
            let length = away(from, to);
            let count = (length / PIECE).ceil();
            let way = ((to.0 - from.0) / count, (to.1 - from.1) / count);
            for number in (0..count as u16).map(f32::from) {
                let high = |number: f32| self.height((before + length * number / count) / whole);
                all.push(Piece {
                    from: (from.0 + way.0 * number, from.1 + way.1 * number),
                    way,
                    length: length / count,
                    heights: (high(number), high(number + 1.0)),
                    flat: self.flat,
                });
            }
            before += length;
        }
        all
    }

    /// The height of the water at this share of its way.
    fn height(&self, share: f32) -> f32 {
        let last = self.heights.len().saturating_sub(1);
        let at = share.clamp(0.0, 1.0) * last as f32;
        let first = at as usize;
        let high = |at: usize| self.heights.get(at.min(last)).copied().unwrap_or(0.0);
        high(first) + (high(first + 1) - high(first)) * (at - first as f32)
    }
}

impl Level {
    /// Makes the ground level here.
    fn press(&self, heights: &mut [f32], place: impl Fn(usize) -> Place) {
        let outside = |at: usize| away(place(at), self.at) - self.radius;
        let own = || {
            let under = heights.iter().enumerate().filter(|(at, _)| outside(*at) <= STEP);
            let (sum, count) =
                under.fold((0.0, 0.0), |(sum, count), (_, high)| (sum + high, count + 1.0));
            sum / f32::max(count, 1.0)
        };
        let middle = self.height.unwrap_or_else(own);
        for (at, height) in heights.iter_mut().enumerate() {
            let share = (outside(at) / self.over).clamp(0.0, 1.0);
            *height = middle + (*height - middle) * share * share * (3.0 - 2.0 * share);
        }
    }
}

/// The height of a place. All water around it pulls it to its own height, the nearest by far most.
fn height(pieces: &[Piece], flanks: f32, (x, z): Place) -> f32 {
    let (mut pulls, mut water, mut nears) = (0.0, 0.0, 0.0);
    for piece in pieces {
        let (here_x, here_z) = (x - piece.from.0, z - piece.from.1);
        let ahead = here_x * piece.way.0 + here_z * piece.way.1;
        let share = (ahead / (piece.length * piece.length)).clamp(0.0, 1.0);
        let away = away((here_x, here_z), (piece.way.0 * share, piece.way.1 * share));
        let beside = (away - piece.flat).max(0.0);
        let squared = beside * beside + 100.0;
        let away = squared.sqrt();
        let near = (1.0 - away / REACH).max(1e-3);
        let pull = near * near * piece.length / (squared * squared);
        pulls += pull;
        water += pull * (piece.heights.0 + (piece.heights.1 - piece.heights.0) * share);
        nears += pull / away;
    }
    let nearest = ((1.33 / nears).sqrt().sqrt() - 9.0).max(0.0);
    let swell = |seed: u32, length: f32| noise(seed, x / length, z / length);
    let flank = flank(nearest * (1.0 + 0.25 * swell(1, 330.0)), TOP * flanks)
        * (1.0 + 0.35 * swell(2, 1000.0));
    water / pulls + flank + flanks * 1.2 * swell(3, 140.0) * (nearest / 80.0).min(1.0)
}

/// How high a flank is this far from the flat ground beside its water, on the way to the back of the hill.
fn flank(away: f32, top: f32) -> f32 {
    let near = away.min(EASES);
    let high = FLANK * (near * near / (2.0 * EASES) + (away - EASES).max(0.0));
    let over = (high / top - 0.45).max(0.0) / 0.55;
    if over == 0.0 { high } else { top * (0.45 + 0.55 * over / (1.0 + 0.6 * over)) }
}

/// Makes the edges of plateaus round, so that the pieces of the roads meet on them. What is lower than this
/// afterwards, in metres, stays in the plain: a river may flow there.
fn round_off(heights: &mut Vec<f32>, columns: usize) {
    const PLAIN: f32 = 0.03;
    let last = heights.len() - 1;
    for beside in [1, columns].repeat(4) {
        let is_end = |at: usize| match beside {
            1 => at.is_multiple_of(columns) || at % columns == columns - 1,
            _ => at < columns || at + columns > last,
        };
        let mean = |at: usize| {
            if is_end(at) {
                return heights[at];
            }
            (heights[at - beside] + 2.0 * heights[at] + heights[at + beside]) / 4.0
        };
        *heights = (0..=last).map(mean).collect();
    }
    for height in heights {
        *height = (*height - PLAIN).max(0.0);
    }
}

/// Cuts off what is too steep. The low ground stays, so that all water still runs down.
fn cut_what_is_steep(heights: &mut [f32], columns: usize) {
    const AROUND: [(isize, isize); 8] =
        [(1, 0), (0, 1), (1, 1), (1, -1), (2, 1), (1, 2), (2, -1), (1, -2)];
    let around = AROUND.map(|(right, down)| {
        let far = away((0.0, 0.0), (right as f32, down as f32)) * STEP;
        (right, down, far * STEEPEST)
    });
    let count = heights.len();
    loop {
        let mut most = 0.0_f32;
        for at in (0..count).chain((0..count).rev()) {
            let (column, row) = (at % columns, at / columns);
            for (right, down, climbs) in around {
                for (right, down) in [(right, down), (-right, -down)] {
                    let beside = column.checked_add_signed(right).filter(|it| *it < columns);
                    let low = beside.zip(row.checked_add_signed(down)).and_then(|(column, row)| {
                        heights.get(row * columns + column).map(|low| low + climbs)
                    });
                    if let Some(low) = low.filter(|low| *low < heights[at]) {
                        most = most.max(heights[at] - low);
                        heights[at] = low;
                    }
                }
            }
        }
        if most < 1e-3 {
            return;
        }
    }
}

fn away(from: Place, to: Place) -> f32 {
    let (x, z) = (to.0 - from.0, to.1 - from.1);
    (x * x + z * z).sqrt()
}

#[cfg(test)]
mod tests {
    use super::round_off;

    #[test]
    fn rounding_keeps_a_slope_up_to_every_edge() {
        let slope = |at: usize| 1.0 + (at % 5) as f32 + (at / 5) as f32;
        let mut heights: Vec<f32> = (0..30).map(slope).collect();
        round_off(&mut heights, 5);
        for (at, height) in heights.iter().enumerate() {
            assert!((height - slope(at) + 0.03).abs() < 1e-4, "{height} at {at}");
        }
    }
}
