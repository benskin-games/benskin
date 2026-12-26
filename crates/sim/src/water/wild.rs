//! No river has an even edge. Its water eats into one bank and leaves mud at the other, so each side
//! is wider and narrower on its own.

use super::course::{Point, length};
use crate::relief::noise;

/// Every river has the same numbers on every map: the bends of its line make it different.
const SEED: u32 = 0x71_4e;
/// Lengths of the bays and of the notches in them, in metres, and how much each counts.
const BAYS: [(f32, f32); 2] = [(31.0, 0.62), (9.0, 0.38)];
/// The water is this much narrower or wider than half the width of the river, as a share of it.
const WATER: (f32, f32) = (-0.2, 0.36);
/// From this half width on, the edge gets smoother again, the wider the water is. The shore of a lake would
/// have notches of 15 m otherwise.
const SMOOTHER: f32 = 23.5;
/// The bank is so much wider than the river says, at least and at most: never steeper.
const BANK: (f32, f32) = (0.0, 0.55);
/// The same for a brook. It is never narrower than its river says, so that a bike gets out of it.
const BROOK_WATER: (f32, f32) = (0.0, 0.36);
const BROOK_BANK: (f32, f32) = (0.2, 0.55);
/// Mud under shallow water takes this share of the water beside the bank, at least and at most, and
/// never more than this many metres.
const SHELF: (f32, f32, f32) = (0.1, 0.42, 1.9);

/// One side of a river at one of its points, in metres.
pub(super) struct Edge {
    /// From the middle to where the water ends.
    pub(super) water: f32,
    /// How wide the bank is.
    pub(super) bank: f32,
    /// How wide the shallow water is.
    pub(super) shelf: f32,
}

/// Half the width of a river at each point of its line: it opens slowly, and fast at its end.
pub(super) fn widths(line: &[Point], half_width: f32, (mouth, over): (f32, f32)) -> Vec<f32> {
    let mut left: f32 = line.windows(2).map(|ends| length(ends[0], ends[1])).sum();
    let steps = line.windows(2).map(|ends| length(ends[0], ends[1])).chain([0.0]);
    steps
        .map(|step| {
            let share = (1.0 - left / over).max(0.0);
            left -= step;
            half_width + (mouth - half_width) * share.powf(1.6)
        })
        .collect()
}

/// The narrowest bank, as a share of what the river says.
pub(super) fn least_bank(is_brook: bool) -> f32 {
    1.0 + if is_brook { BROOK_BANK.0 } else { BANK.0 }
}

impl Edge {
    /// The left side, 0, or the right one, 1, of a river that is about this wide with banks like
    /// this. A bike rides through a brook.
    pub(super) fn at(
        side: u32,
        (x, z): Point,
        (half_width, bank): (f32, f32),
        is_brook: bool,
    ) -> Self {
        let (waters, banks) = if is_brook { (BROOK_WATER, BROOK_BANK) } else { (WATER, BANK) };
        // From 0 to 1, and mostly not in the middle.
        let wild = |layer: u32| {
            let parts = BAYS
                .map(|(long, share)| share * noise(SEED ^ (layer * 2 + side), x / long, z / long));
            // The noise goes from -1 to 1.
            (parts.iter().sum::<f32>() * 0.85 + 0.5).clamp(0.0, 1.0)
        };
        let from = |(low, high): (f32, f32), share: f32| low + (high - low) * share;
        let uneven = half_width.min(SMOOTHER * SMOOTHER / half_width);
        let water = half_width + uneven * from(waters, wild(1));
        let shelf = (water * from((SHELF.0, SHELF.1), wild(2))).min(SHELF.2);
        Self { water, bank: bank * (1.0 + from(banks, wild(3))), shelf }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_river_is_as_often_narrower_as_wider_than_the_middle() {
        let water = |step: u16| {
            let at = (f32::from(step) * 3.0, f32::from(step) * 7.0);
            Edge::at(0, at, (1.0, 1.0), false).water
        };
        let widths: Vec<f32> = (0..2_000).map(water).collect();
        let share = |is_in: &dyn Fn(f32) -> bool| {
            widths.iter().filter(|it| is_in(**it)).count() as f32 / widths.len() as f32
        };
        let (low, high) = (1.0 + WATER.0, 1.0 + WATER.1);
        let wide = share(&|it| it > f32::midpoint(low, high));
        assert!((0.4..0.6).contains(&wide), "{wide}");
        for end in [low, high] {
            let at_the_end = share(&|it| (it - end).abs() < 1e-4);
            assert!(at_the_end < 0.2, "{at_the_end} of the river is {end} wide");
        }
    }
}
