//! Rivers, the sea, and the bridges over them. Free of any engine. Lengths are in metres.
//!
//! All water has one level surface, [`LEVEL`]. The ground beside it is level, at height 0, and goes
//! down to the bed in straight strips along the water. `cells.rs` cuts the ground along them.

use crate::map::{Area, Lot, Street};

mod bridge;
mod cells;
mod course;
mod quay;

pub use bridge::{Bridge, BridgeKind};
pub use cells::Cell;
use course::{Course, Point};
pub use quay::{Quay, WallPiece};

/// The height of every river and of the sea. The ground beside them is at 0.
pub const LEVEL: f32 = -0.8;
/// Water up to this deep is safe to walk and ride through. In deeper water nobody stands.
pub const WADED: f32 = 0.6;
/// The bank is steeper beside the water: this share of its width goes up to this height.
const FOOT_OF_THE_BANK: (f32, f32) = (0.4, -0.3);
/// The bed is level up to this share of half the width of a deep river, and of one that a bike can
/// ride through: it must climb out again.
const LEVEL_BED: (f32, f32) = (0.45, 0.1);
/// Heights of the beach and of the ground under the sea, by how far out they are from the line where
/// the water starts.
const BEACH: [(f32, f32); 5] =
    [(-9.0, 0.0), (-2.5, -0.55), (0.0, LEVEL), (7.0, -1.3), (16.0, -4.0)];
/// How far in front of a building or a tree the bank starts.
const KEEPS_AWAY: f32 = 1.5;

/// One river, from where it enters the map to its mouth.
#[derive(Debug, Clone, PartialEq)]
pub struct River {
    /// Half the width of its water.
    pub half_width: f32,
    /// How deep the water is in the middle.
    pub depth: f32,
    /// How wide the bank is on each side.
    pub bank: f32,
    course: Course,
}

impl River {
    /// A river that bends gently near each of these points. The first and the last one are its ends.
    #[must_use]
    pub fn through(points: &[Point], half_width: f32, depth: f32, bank: f32) -> Self {
        let bed = LEVEL - depth;
        let (foot, foot_height) = FOOT_OF_THE_BANK;
        let level_bed = if depth <= WADED { LEVEL_BED.1 } else { LEVEL_BED.0 };
        let side = [
            (level_bed * half_width, bed),
            (half_width, LEVEL),
            (half_width + foot * bank, foot_height),
            (half_width + bank, 0.0),
        ];
        let other = side.iter().rev().map(|&(away, height)| (-away, height));
        let across = other.chain(side).collect();
        Self { half_width, depth, bank, course: Course::new(course::bent(points), across) }
    }

    /// The middle of the river, as short straight parts.
    #[must_use]
    pub fn points(&self) -> &[Point] {
        &self.course.points
    }

    /// From its middle to the level ground beside it.
    #[must_use]
    pub fn reach(&self) -> f32 {
        self.half_width + self.bank
    }

    /// Whether someone can walk and ride through it.
    #[must_use]
    pub fn is_shallow(&self) -> bool {
        self.depth <= WADED
    }
}

/// The rivers of a map, its sea, and the bridges.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Waters {
    /// The rivers.
    pub rivers: Vec<River>,
    /// The bridges.
    pub bridges: Vec<Bridge>,
    /// The quays.
    pub quays: Vec<Quay>,
    /// The line where the sea starts. The sea is on the right of who follows it.
    sea: Option<Course>,
    /// Where the ground is cut along the water: squares of the ground, level at their border.
    squares: Vec<Area>,
}

impl Waters {
    /// These rivers, and a sea whose shore goes near these points, if there are any. Who follows them
    /// has the sea on the right: from the lowest `x` to the highest, it lies towards the highest `z`.
    #[must_use]
    pub fn new(rivers: Vec<River>, shore: &[Point]) -> Self {
        let sea = (shore.len() > 1).then(|| Course::new(course::bent(shore), BEACH.to_vec()));
        Self { rivers, sea, ..Self::default() }
    }

    /// The same waters with a bridge wherever one of these streets crosses a river, and with the
    /// squares of the ground that the water cuts. `paved` lists places whose bridge has paving stones,
    /// whatever its street is made of.
    pub(crate) fn with_bridges(self, streets: &[Street], paved: &[Point]) -> Self {
        let bridges = self
            .rivers
            .iter()
            .flat_map(|river| {
                streets.iter().filter_map(|street| Bridge::over(river, street, paved))
            })
            .collect();
        Self { bridges, ..self }
    }

    /// The same waters with these quays.
    pub(crate) fn with_quays(self, quays: &[Quay]) -> Self {
        Self { quays: quays.to_vec(), ..self }
    }

    /// The same waters, which know in which of these squares of the ground they are.
    pub(crate) fn on(self, squares: impl IntoIterator<Item = Area>) -> Self {
        let is_cut = |square: &Area| self.courses().any(|course| course.touches(square));
        let mut squares: Vec<Area> = squares.into_iter().filter(is_cut).collect();
        squares.sort_by(|one, other| {
            one.low.1.total_cmp(&other.low.1).then(one.low.0.total_cmp(&other.low.0))
        });
        squares.dedup();
        Self { squares, ..self }
    }

    fn courses(&self) -> impl Iterator<Item = &Course> {
        self.rivers.iter().map(|river| &river.course).chain(&self.sea)
    }

    /// Whether the map has any water of this kind.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rivers.is_empty() && self.sea.is_none()
    }

    /// The squares of the ground with a bank, a bed or a beach. The ground is level at their border.
    #[must_use]
    pub fn squares(&self) -> &[Area] {
        &self.squares
    }

    /// The line where the sea starts, from one end of the coast to the other. Empty without a sea.
    #[must_use]
    pub fn shore(&self) -> &[Point] {
        self.sea.as_ref().map_or(&[], |sea| &sea.points)
    }

    /// The height of the bank, of the beach or of the bed: 0 on dry level ground. A bridge changes
    /// nothing about it.
    #[must_use]
    pub fn bed(&self, x: f32, z: f32) -> f32 {
        self.courses().map(|course| course.height(x, z)).fold(0.0, f32::min)
    }

    /// How deep the water is: 0 on dry ground.
    #[must_use]
    pub fn depth(&self, x: f32, z: f32) -> f32 {
        (LEVEL - self.bed(x, z)).max(0.0)
    }

    /// How far out from the line where the sea starts a place is: less than 0 on land. Without a sea,
    /// every place is far inland.
    #[must_use]
    pub fn out_at_sea(&self, x: f32, z: f32) -> f32 {
        self.sea.as_ref().map_or(f32::MIN, |sea| sea.aside(x, z))
    }

    /// Where the nearest river flows here, with the length 1. Nowhere without a river.
    #[must_use]
    pub fn flow(&self, x: f32, z: f32) -> (f32, f32) {
        let away = |river: &&River| river.course.distance(x, z);
        let nearest = self.rivers.iter().min_by(|one, other| away(one).total_cmp(&away(other)));
        nearest.map_or((0.0, 0.0), |river| river.course.ahead(x, z))
    }

    /// The bridge whose planks or stones lie over `x`, `z`.
    #[must_use]
    pub fn bridge_at(&self, x: f32, z: f32) -> Option<&Bridge> {
        self.bridges.iter().find(|bridge| bridge.area().contains(x, z))
    }

    /// Whether this place is on a quay.
    #[must_use]
    pub fn has_a_quay_at(&self, x: f32, z: f32) -> bool {
        self.quays.iter().any(|quay| quay.area.contains(x, z))
    }

    /// Whether the people of a quay need this place, so that nothing grows there.
    #[must_use]
    pub fn is_worked_on(&self, x: f32, z: f32) -> bool {
        self.quays.iter().any(|quay| quay.area.distance(x, z) < Quay::WORKED_ON)
    }

    /// Whether people built something over the ground here: a bridge or a quay.
    #[must_use]
    pub fn is_built_over(&self, x: f32, z: f32) -> bool {
        self.bridge_at(x, z).is_some() || self.has_a_quay_at(x, z)
    }

    /// Whether a bank, a bed or a beach is within this many metres of a place.
    #[must_use]
    pub fn is_near(&self, x: f32, z: f32, metres: f32) -> bool {
        self.courses().any(|course| course.distance(x, z) < metres)
    }

    /// Whether this lot stays on level ground, off every bank, beach and bridge. A crane whose middle
    /// is on a quay stands there with its arm over the sea.
    #[must_use]
    pub fn leaves(&self, lot: &Lot) -> bool {
        let area = lot.grown(KEEPS_AWAY);
        let round = lot.size().0.hypot(lot.size().1) / 2.0 + KEEPS_AWAY;
        let (x, z) = lot.middle();
        self.has_a_quay_at(x, z)
            || !self.is_near(x, z, round)
            || !(self.courses().any(|course| course.is_in(&area))
                || self.bridges.iter().any(|bridge| bridge.area().overlaps(area)))
    }

    /// The same waters around `area`, faster to ask.
    #[must_use]
    pub fn within(&self, area: &Area) -> Self {
        let near = |lot: &Lot| lot.overlaps(area.grown(1.0));
        Self {
            rivers: self
                .rivers
                .iter()
                .flat_map(|river| {
                    let parts = river.course.within(area).into_iter();
                    parts.map(|course| River { course, ..river.clone() })
                })
                .collect(),
            // Which side of the shore a place is on depends on all of it, but only near it.
            sea: self.sea.clone(),
            bridges: self.bridges.iter().filter(|it| near(&it.area())).copied().collect(),
            quays: {
                let around = area.grown(Quay::WORKED_ON);
                self.quays.iter().filter(|it| it.area.overlaps(&around)).copied().collect()
            },
            squares: self
                .squares
                .iter()
                .filter(|square| square.overlaps(&area.grown(LEVELS_OVER + 1.0)))
                .copied()
                .collect(),
        }
    }

    /// How uneven the ground may be: 0 on the squares that the water cuts, then more and more.
    pub(crate) fn unevenness(&self, x: f32, z: f32) -> f32 {
        // They are in order from the north to the south.
        let after = |z: f32| self.squares.partition_point(|square| square.low.1 < z);
        let size = self.squares.first().map_or(0.0, |square| square.size().1);
        let near = &self.squares[after(z - size - LEVELS_OVER)..after(z + LEVELS_OVER)];
        let away = near.iter().map(|square| square.distance(x, z)).fold(f32::MAX, f32::min);
        crate::map::smooth(0.0, LEVELS_OVER, away)
    }
}

/// From a square that the water cuts to ground as uneven as elsewhere.
const LEVELS_OVER: f32 = 9.0;

#[cfg(test)]
mod tests;
