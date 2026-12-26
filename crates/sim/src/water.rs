//! Rivers, the sea, and the bridges over them. Free of any engine. Lengths are in metres.
//!
//! All water has one level surface, [`LEVEL`]. The ground beside it is level, at height 0, and goes
//! down to the bed in straight strips along the water. `cells.rs` cuts the ground along them.

use crate::map::{Area, Lot, Street};

mod bridge;
mod cells;
pub(crate) mod course;
mod flood;
mod joined;
mod murmur;
mod quay;
mod stream;
mod strips;
mod wild;

pub use bridge::{Bridge, BridgeKind};
pub use cells::Cell;
use course::{Course, Point};
pub use flood::{FASTER, RISES};
pub use murmur::Murmur;
pub use quay::{Quay, WallPiece};
pub use stream::{Meeting, Mouth, Reach, Stream};

/// The height of every river and of the sea. The ground beside them is at 0.
pub const LEVEL: f32 = -0.8;
/// Water up to this deep is safe to walk and ride through. In deeper water nobody stands.
pub const WADED: f32 = 0.6;
/// The bank is steeper beside the water: this share of its width goes up to this height.
const FOOT_OF_THE_BANK: (f32, f32) = (0.4, -0.3);
/// The bed is level up to this share of half the width of a deep river, and of one that a bike can
/// ride through: it must climb out again.
const LEVEL_BED: (f32, f32) = (0.45, 0.1);
/// The bed of a lake climbs over so many metres before its bank, and is level everywhere else.
const LAKE_CLIMBS: f32 = 18.0;
/// Beside its banks, a deep river is only this deep, in metres: mud that one sees through the water.
const SHELF: f32 = 0.22;
/// Heights of the beach and of the ground under the sea, by how far out they are from the line where
/// the water starts.
const BEACH: [(f32, f32); 5] =
    [(-9.0, 0.0), (-2.5, -0.55), (0.0, LEVEL), (7.0, -1.3), (16.0, -4.0)];
/// Up to so many metres from a bridge a river is narrow, and from so many as wide as elsewhere.
const NARROW: (f32, f32) = (16.0, 34.0);
/// A river is as deep as it says so many metres from its spring.
const SPRING: f32 = 24.0;
/// How far in front of a building or a tree the bank starts.
const KEEPS_AWAY: f32 = 1.5;
/// A river is a lake where it is at least this wide with its banks, in metres.
const LAKE: f32 = 60.0;

/// One river, from where it enters the map to its mouth.
#[derive(Debug, Clone, PartialEq)]
pub struct River {
    /// About half the width of its water. No river is as wide everywhere.
    pub half_width: f32,
    /// How deep the water is in the middle.
    pub depth: f32,
    /// About how wide the bank is on each side.
    pub bank: f32,
    course: Course,
}

impl River {
    /// A river that bends gently near each of these points. The first and the last one are its ends.
    #[must_use]
    pub fn through(points: &[Point], half_width: f32, depth: f32, bank: f32) -> Self {
        Self::with_mouth(points, (half_width, depth, bank), (half_width, 1.0))
    }

    /// The same with this half width, depth and bank, and a mouth: at its end, half of it is as wide
    /// as the first number of `mouth`. It starts to widen so many metres before, as the second says.
    #[must_use]
    pub fn with_mouth(points: &[Point], is: (f32, f32, f32), mouth: (f32, f32)) -> Self {
        let line = course::with_more_points(&course::bent(points));
        let wide = wild::widths(&line, is.0, mouth);
        Self::on(line, wide, is)
    }

    /// The same along a line that needs no more bends, with half its width at each of these points.
    pub(crate) fn along(
        points: impl IntoIterator<Item = (Point, f32)>,
        is: (f32, f32, f32),
    ) -> Self {
        let (line, wide) = points.into_iter().unzip();
        Self::on(line, wide, is)
    }

    fn on(line: Vec<Point>, wide: Vec<f32>, (half_width, depth, bank): (f32, f32, f32)) -> Self {
        let (foot, foot_height) = FOOT_OF_THE_BANK;
        let is_shallow = depth <= WADED;
        let level_bed = if is_shallow { LEVEL_BED.1 } else { LEVEL_BED.0 };
        let mut side = vec![LEVEL - depth, LEVEL, foot_height, 0.0];
        if !is_shallow {
            side.insert(1, LEVEL - SHELF);
        }
        let heights = side.iter().rev().chain(&side).copied().collect();
        let aways = line.iter().zip(wide).map(|(&at, half_width)| {
            let [left, right] = [0, 1].map(|side| {
                let edge = wild::Edge::at(side, at, (half_width, bank), is_shallow);
                let mut away = vec![
                    (level_bed * edge.water).max(edge.water - LAKE_CLIMBS),
                    edge.water,
                    edge.water + foot * edge.bank,
                    edge.water + edge.bank,
                ];
                if !is_shallow {
                    away.insert(1, edge.water - edge.shelf);
                }
                away
            });
            left.into_iter().rev().map(|away| -away).chain(right).collect()
        });
        let aways = aways.collect();
        Self { half_width, depth, bank, course: Course::new(line, heights, aways) }
    }

    /// The same river when it starts at a spring: its first point. It gets as deep as it says over some
    /// metres, so nobody falls into its end.
    #[must_use]
    pub fn from_a_spring(self) -> Self {
        Self { course: self.course.deeper_over(SPRING), ..self }
    }

    /// Makes the river no wider than about its half width and its bank near these places, for people
    /// build a bridge where a river is narrow.
    fn narrow_at(&mut self, places: &[Point]) {
        let most = self.half_width + self.bank * wild::least_bank(self.is_shallow());
        self.course.narrow(|at| {
            let near = places.iter().map(|it| course::length(*it, at)).fold(f32::MAX, f32::min);
            let (all, none) = NARROW;
            (most, 1.0 - crate::map::smooth(all, none, near))
        });
    }

    /// The middle of the river, as short straight parts.
    #[must_use]
    pub fn points(&self) -> &[Point] {
        &self.course.points
    }

    /// From its middle to the level ground beside it, where this is widest.
    #[must_use]
    pub fn reach(&self) -> f32 {
        self.course.reach()
    }

    /// The same near a place.
    fn reach_near(&self, at: Point, metres: f32) -> f32 {
        let is_near = |point: &&(usize, &Point)| course::length(*point.1, at) < metres;
        let near = self.course.points.iter().enumerate();
        let aways = near.filter(|it| is_near(&it)).flat_map(|(at, _)| &self.course.aways[at]);
        aways.map(|it| it.abs()).fold(0.0, f32::max)
    }

    /// How far its water reaches on the left and on the right of each of its points.
    #[must_use]
    pub fn edges(&self) -> Vec<(f32, f32)> {
        (0..self.course.points.len()).map(|at| self.edges_of(at)).collect()
    }

    fn edges_of(&self, at: usize) -> (f32, f32) {
        let middle = self.course.heights.len() / 2;
        let edge = if self.is_shallow() { 1 } else { 2 };
        let away = &self.course.aways[at];
        (-away[middle - 1 - edge], away[middle + edge])
    }

    /// The same between a point and the next one, at this share of the way.
    fn edges_at(&self, at: usize, share: f32) -> (f32, f32) {
        let (one, next) = (self.edges_of(at), self.edges_of(at + 1));
        (one.0 + (next.0 - one.0) * share, one.1 + (next.1 - one.1) * share)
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

/// The road of a street may get so much wider with each metre from the end of a bridge.
const TAPERS: f32 = 2.0;

/// A road that people built over the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Built {
    pub(crate) kind: BridgeKind,
    /// How far inside its edge a place is, in metres: less than 0 beside it.
    pub(crate) inside: f32,
    /// A street that is wider than its bridge has no road beside the rails: `inside` its own edge is
    /// this at most.
    pub(crate) most: f32,
}

impl Waters {
    /// These rivers, and a sea whose shore goes near these points, if there are any. Who follows them
    /// has the sea on the right: from the lowest `x` to the highest, it lies towards the highest `z`.
    #[must_use]
    pub fn new(rivers: Vec<River>, shore: &[Point]) -> Self {
        let sea = (shore.len() > 1).then(|| Course::even(course::bent(shore), &BEACH));
        Self { rivers, sea, ..Self::default() }
    }

    /// The same waters with a bridge wherever one of these streets crosses a river, and with the
    /// squares of the ground that the water cuts. `paved` lists places whose bridge has paving stones,
    /// whatever its street is made of.
    pub(crate) fn with_bridges(mut self, streets: &[Street], paved: &[Point]) -> Self {
        for river in &mut self.rivers {
            let crossed = streets.iter().filter_map(|it| Some(bridge::crossing(river, it)?.0));
            let crossed: Vec<Point> = crossed.collect();
            river.narrow_at(&crossed);
        }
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

    /// The road that people built over the ground nearest to a place, up to `within` metres from it.
    pub(crate) fn built_near(&self, x: f32, z: f32, within: f32) -> Option<Built> {
        let bridges = self.bridges.iter().map(|bridge| {
            let (along, across) = bridge.area().margins(x, z);
            let most = across + TAPERS * (-along).max(0.0);
            Built { kind: bridge.kind, inside: bridge.area().inside(x, z), most }
        });
        // The quay has stones like those of a paved street.
        let quays = self.quays.iter().map(|quay| {
            let inside = Lot::from(quay.area).inside(x, z);
            Built { kind: BridgeKind::Paving, inside, most: f32::INFINITY }
        });
        let near = bridges.chain(quays).filter(|it| it.inside > -within);
        near.max_by(|one, other| one.inside.total_cmp(&other.inside))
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
        self.courses().any(|course| course.is_near(x, z, metres))
    }

    /// The same, without the sea.
    #[must_use]
    pub fn is_beside_a_river(&self, x: f32, z: f32, metres: f32) -> bool {
        self.rivers.iter().any(|river| river.course.distance(x, z) < metres)
    }

    /// Whether a lake is less than this many metres away: a river that is very wide there.
    #[must_use]
    pub fn is_beside_a_lake(&self, x: f32, z: f32, metres: f32) -> bool {
        self.rivers.iter().any(|river| river.course.is_near_wide(x, z, metres, LAKE))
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
