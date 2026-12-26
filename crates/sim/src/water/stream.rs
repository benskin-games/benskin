//! How the water of a river moves: how far down the river a place is, and how fast the water is there.

use super::{Cell, River, Waters, course::Course};

/// So many points before its end, a river is beside the one that it joins.
const AN_ARM: usize = 2;

/// The water at one place of a river.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stream {
    /// How far down the river it is, in metres from its first point.
    pub along: f32,
    /// How far on the right of the middle it is, in metres. On the left, less than 0.
    pub aside: f32,
    /// The same as a share of the way to the bank: 1 where the water ends on the right.
    pub share: f32,
    /// How sharply the river turns to the right here, as 1 through the radius in metres.
    pub bend: f32,
    /// Where the water goes, with the length 1.
    pub ahead: (f32, f32),
}

/// One straight part of a river, to ask about more places beside it.
#[derive(Debug, Clone, Copy)]
pub struct Reach<'a> {
    river: &'a River,
    at: usize,
}

/// Where a river ends in another one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meeting {
    /// The place, on the middle of the larger river.
    pub at: (f32, f32),
    /// How far down the larger river it is, in metres.
    pub along: f32,
    /// Whether the smaller river comes from the right.
    pub is_on_the_right: bool,
}

/// Where a river flows into the sea.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mouth {
    /// The place on the middle of the river where the sea starts.
    pub at: (f32, f32),
    /// Half the width of the river there.
    pub half_width: f32,
}

impl Stream {
    /// Beside a bank, the water is this fast, as a share of the fastest water.
    const BESIDE_A_BANK: f32 = 0.25;
    /// In a bend, the fastest water is this many metres of the radius on the outside, at most the
    /// second number, as a share of the way to the bank.
    const OUTSIDE: (f32, f32) = (14.0, 0.45);

    /// How fast the water is, as a share of the fastest water: slow beside a bank, and fast on the
    /// outside of a bend.
    #[must_use]
    pub fn speed(&self) -> f32 {
        let (metres, most) = Self::OUTSIDE;
        let fastest = (-self.bend * metres).clamp(-most, most);
        let away = (self.share.clamp(-1.0, 1.0) - fastest) / (1.0 + fastest.abs());
        1.0 - (1.0 - Self::BESIDE_A_BANK) * away * away
    }
}

impl River {
    /// Water this shallow rushes over its stones, and water this deep is calm, in metres.
    const RUSHES_AND_RESTS: (f32, f32) = (0.4, 3.0);

    /// How fast the fastest water of a deep calm river is, and of a shallow wild one, in metres per
    /// second. `FLOWS` in `open_water.wesl` is the same.
    const PACES: (f32, f32) = (0.5, 2.1);

    /// How wild the water is: 1 for a shallow brook that rushes over its bed, 0 for a deep calm
    /// river.
    #[must_use]
    pub fn wild(&self) -> f32 {
        let (rushes, rests) = Self::RUSHES_AND_RESTS;
        1.0 - ((self.depth - rushes) / (rests - rushes)).clamp(0.0, 1.0)
    }
}

impl Reach<'_> {
    /// How fast the fastest water of its river is on a dry day, in metres per second.
    #[must_use]
    pub fn pace(&self) -> f32 {
        let (calm, wild) = River::PACES;
        calm + (wild - calm) * self.river.wild()
    }

    /// How wild its river is, as [`River::wild`] says.
    #[must_use]
    pub fn wild(&self) -> f32 {
        self.river.wild()
    }

    /// The water at a place beside this straight part.
    #[must_use]
    pub fn at(&self, x: f32, z: f32) -> Stream {
        let mut stream = self.river.course.stream(self.at, x, z);
        let share = stream.along_the_part;
        let edges = self.river.edges_at(self.at, share);
        stream.water.share =
            stream.water.aside / if stream.water.aside < 0.0 { edges.0 } else { edges.1 };
        stream.water
    }
}

impl Waters {
    /// Every place where a river flows into the sea.
    #[must_use]
    pub fn mouths(&self) -> Vec<Mouth> {
        let ends_in_the_sea = |river: &River| {
            let is_out = |&(x, z): &(f32, f32)| self.out_at_sea(x, z) >= 0.0;
            let at = river.points().iter().position(is_out)?;
            let (left, right) = river.edges_of(at);
            Some(Mouth { at: river.points()[at], half_width: f32::midpoint(left, right) })
        };
        self.rivers.iter().filter_map(ends_in_the_sea).collect()
    }

    /// Every place where a river ends in another one.
    #[must_use]
    pub fn meetings(&self) -> Vec<Meeting> {
        let ends_in = |river: &River| {
            let points = river.points();
            let (&at, &before) = (points.last()?, points.iter().nth_back(AN_ARM)?);
            let is_other =
                |other: &&River| *other != river && other.course.distance(at.0, at.1) == 0.0;
            let other = self.rivers.iter().find(is_other)?;
            let reach = Reach { river: other, at: other.course.part_at(at.0, at.1)? };
            let aside = reach.at(before.0, before.1).aside;
            let along = reach.at(at.0, at.1).along;
            Some(Meeting { at, along, is_on_the_right: aside > 0.0 })
        };
        self.rivers.iter().filter_map(ends_in).collect()
    }

    /// The part of a river that the water of this piece belongs to. The sea is none.
    #[must_use]
    pub fn reach_of(&self, cell: &Cell) -> Option<Reach<'_>> {
        let count = cell.corners.len() as f32;
        let sum = cell.corners.iter().fold((0.0, 0.0), |sum, it| (sum.0 + it[0], sum.1 + it[2]));
        self.reach_at(sum.0 / count, sum.1 / count)
    }

    /// The part of the nearest river.
    #[must_use]
    pub fn reach_at(&self, x: f32, z: f32) -> Option<Reach<'_>> {
        let away = |river: &&River| river.course.distance(x, z);
        let river = self.rivers.iter().min_by(|one, other| away(one).total_cmp(&away(other)))?;
        Some(Reach { river, at: river.course.part_at(x, z)? })
    }
}

/// A place beside a straight part, and its share of the way along it.
pub(super) struct Beside {
    water: Stream,
    along_the_part: f32,
}

impl Course {
    /// The water beside a straight part. It is the same on both sides of a line across a bend, so
    /// what floats does not jump there.
    pub(super) fn stream(&self, at: usize, x: f32, z: f32) -> Beside {
        let (from, to) = (self.points[at], self.points[at + 1]);
        let past = |at: usize| {
            let ((from_x, from_z), (right_x, right_z)) = (self.points[at], self.right(at));
            // Ahead is on the left of the right side.
            ((x - from_x) * right_z - (z - from_z) * right_x) / right_x.hypot(right_z)
        };
        let (start, end) = (past(at).max(0.0), (-past(at + 1)).max(0.0));
        let share = if start + end > 0.0 { start / (start + end) } else { 0.0 };
        let long = super::course::length(from, to).max(f32::MIN_POSITIVE);
        let ahead = ((to.0 - from.0) / long, (to.1 - from.1) / long);
        let water = Stream {
            along: self.along(at) + share * long,
            aside: (z - from.1) * ahead.0 - (x - from.0) * ahead.1,
            share: 0.0,
            bend: self.bend(at) * (1.0 - share) + self.bend(at + 1) * share,
            ahead,
        };
        Beside { water, along_the_part: share }
    }

    /// How sharply the line turns to the right at a point.
    fn bend(&self, at: usize) -> f32 {
        let Some(before) = at.checked_sub(1) else { return 0.0 };
        let Some(&after) = self.points.get(at + 1) else { return 0.0 };
        let (here, before) = (self.points[at], self.points[before]);
        let (one, other) =
            ((here.0 - before.0, here.1 - before.1), (after.0 - here.0, after.1 - here.1));
        let (first, second) = (one.0.hypot(one.1), other.0.hypot(other.1));
        let turn = (one.0 * other.1 - one.1 * other.0) / (first * second).max(f32::MIN_POSITIVE);
        turn.clamp(-1.0, 1.0).asin() * 2.0 / (first + second)
    }
}
