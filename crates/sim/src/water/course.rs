//! A line that water follows, and how high the ground is at each distance from it.

use crate::map::{Area, Lot};

pub(super) type Point = (f32, f32);

/// The most that a bend uses of the way to the next point.
const BENDS_OVER: f32 = 90.0;
/// About the length of a straight part in a bend.
const STEP: f32 = 7.0;
/// So many straight parts share one area in `Course::around`.
const TOGETHER: usize = 8;
/// How far beyond its beach the sea still asks for the straight parts of its line, in metres.
const ACROSS_THE_SEA: f32 = 40.0;

/// A line with a direction, and the ground on both sides of it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Course {
    pub(super) points: Vec<Point>,
    /// Heights of the ground by the distance from the line, on its left less than 0. Further out, the
    /// first and the last one go on.
    pub(super) across: Vec<(f32, f32)>,
    /// The ground around every few straight parts, so that a question looks only at the near ones.
    around: Vec<Area>,
}

/// The place `share` of the way from one point to the other.
fn between(one: Point, other: Point, share: f32) -> Point {
    (one.0 + (other.0 - one.0) * share, one.1 + (other.1 - one.1) * share)
}

/// The smallest area with all of these points.
fn around(points: &[Point]) -> Area {
    let start = Area { low: points[0], high: points[0] };
    points.iter().fold(start, |area, at| Area {
        low: (area.low.0.min(at.0), area.low.1.min(at.1)),
        high: (area.high.0.max(at.0), area.high.1.max(at.1)),
    })
}

pub(super) fn length(one: Point, other: Point) -> f32 {
    (other.0 - one.0).hypot(other.1 - one.1)
}

/// The same way with a wide bend at each point but the two ends.
pub(super) fn bent(points: &[Point]) -> Vec<Point> {
    let mut line = Vec::from_iter(points.first().copied());
    for corner in points.windows(3) {
        let (before, at, after) = (corner[0], corner[1], corner[2]);
        let reach = |to: Point| (length(at, to) / 2.0).min(BENDS_OVER);
        let (from, to) = (reach(before), reach(after));
        let first = between(at, before, from / length(at, before));
        let last = between(at, after, to / length(at, after));
        let steps = ((from + to) / STEP).ceil().max(2.0) as u16;
        for step in 0..=steps {
            let share = f32::from(step) / f32::from(steps);
            let next = between(between(first, at, share), between(at, last, share), share);
            // Two bends that follow each other can share a point.
            if line.last().is_none_or(|it| length(*it, next) > 0.5) {
                line.push(next);
            }
        }
    }
    line.extend(points.last());
    line
}

impl Course {
    pub(super) fn new(points: Vec<Point>, across: Vec<(f32, f32)>) -> Self {
        let last = points.len().saturating_sub(1);
        let around = (0..last)
            .step_by(TOGETHER)
            .map(|first| around(&points[first..=(first + TOGETHER).min(last)]));
        Self { around: around.collect(), points, across }
    }

    /// The number of the nearest straight part, how far aside of it a place is, and how far away the
    /// part is.
    fn nearest(&self, x: f32, z: f32) -> Option<(usize, f32, f32)> {
        let last = self.points.len().checked_sub(2)?;
        let away: Vec<f32> = self.around.iter().map(|area| area.distance(x, z)).collect();
        let closest = (0..away.len()).min_by(|one, other| away[*one].total_cmp(&away[*other]))?;
        let mut best = self.nearest_of(closest, x, z)?;
        for (some, away) in away.iter().enumerate() {
            if some != closest && *away <= best.2 {
                let next = self.nearest_of(some, x, z)?;
                // Of two that are as near, the first one counts.
                if (next.2, next.0) < (best.2, best.0) {
                    best = next;
                }
            }
        }
        let (at, aside, away, beyond) = best;
        // Past its two ends a river stops. Inside a bend, its strips go on.
        let is_past = beyond > 0.0 && (at == 0 || at == last) && {
            let end = if at == 0 { self.points[0] } else { self.points[last + 1] };
            let gap = length(end, (x, z));
            (gap - away).abs() < 1e-3
        };
        Some((at, aside, if is_past { f32::MAX } else { away }))
    }

    /// The same among the straight parts of one area of `around`, and how far past their ends it is.
    fn nearest_of(&self, some: usize, x: f32, z: f32) -> Option<(usize, f32, f32, f32)> {
        let first = some * TOGETHER;
        let last = (first + TOGETHER).min(self.points.len() - 1);
        let parts = self.points[first..=last].windows(2).enumerate().map(|(at, ends)| {
            let (from, to) = (ends[0], ends[1]);
            let (dx, dz) = (to.0 - from.0, to.1 - from.1);
            let long = dx.hypot(dz).max(f32::MIN_POSITIVE);
            let (px, pz) = (x - from.0, z - from.1);
            let along = (px * dx + pz * dz) / long;
            let aside = (pz * dx - px * dz) / long;
            let beyond = (along.clamp(0.0, long) - along).abs();
            (first + at, aside, aside.hypot(beyond), beyond)
        });
        parts.min_by(|one, other| one.2.total_cmp(&other.2))
    }

    /// How far on the right of the line a place is. On its left, less than 0.
    pub(super) fn aside(&self, x: f32, z: f32) -> f32 {
        self.nearest(x, z).map_or(f32::MIN, |it| it.1)
    }

    /// The direction of the nearest straight part, with the length 1.
    pub(super) fn ahead(&self, x: f32, z: f32) -> Point {
        let Some((at, ..)) = self.nearest(x, z) else { return (0.0, 0.0) };
        let (from, to) = (self.points[at], self.points[at + 1]);
        let long = length(from, to).max(f32::MIN_POSITIVE);
        ((to.0 - from.0) / long, (to.1 - from.1) / long)
    }

    /// The height at this distance from the line.
    pub(super) fn profile(&self, aside: f32) -> f32 {
        let next = self.across.iter().position(|it| it.0 > aside);
        match next {
            Some(0) => self.across[0].1,
            None => self.across.last().map_or(0.0, |it| it.1),
            Some(next) => {
                let (one, other) = (self.across[next - 1], self.across[next]);
                one.1 + (other.1 - one.1) * (aside - one.0) / (other.0 - one.0)
            }
        }
    }

    /// The height of the ground, or 0 past an end of the line.
    pub(super) fn height(&self, x: f32, z: f32) -> f32 {
        let reach = self.reach();
        let is_far = |area: &Area| area.distance(x, z) > reach;
        if self.across.last().is_some_and(|it| it.1 == 0.0) && self.around.iter().all(is_far) {
            return 0.0;
        }
        match self.nearest(x, z) {
            Some((_, aside, away)) if away < f32::MAX => self.profile(aside),
            _ => 0.0,
        }
    }

    /// How far from the line its profile goes.
    fn reach(&self) -> f32 {
        self.across.iter().map(|it| it.0.abs()).fold(0.0, f32::max)
    }

    /// The first and the last distance where the ground is not level.
    pub(super) fn sides(&self) -> (f32, f32) {
        let first = self.across.first().map_or(0.0, |it| it.0);
        let last = self.across.last().map_or(0.0, |it| if it.1 == 0.0 { it.0 } else { f32::MAX });
        (first, last)
    }

    /// Whether ground that is not level is less than this many metres away. Most places are far from
    /// all of it, and that is quick to say.
    pub(super) fn is_near(&self, x: f32, z: f32, metres: f32) -> bool {
        let far = self.reach() + metres;
        let is_far = |area: &Area| area.distance(x, z) >= far;
        // The sea has no other side.
        let has_an_end = self.sides().1 < f32::MAX;
        !(has_an_end && self.around.iter().all(is_far)) && self.distance(x, z) < metres
    }

    /// Distance to the ground that is not level: 0 on it.
    pub(super) fn distance(&self, x: f32, z: f32) -> f32 {
        let Some((_, aside, away)) = self.nearest(x, z) else { return f32::MAX };
        let (first, last) = self.sides();
        if away == f32::MAX {
            let ends = [self.points.first(), self.points.last()].into_iter().flatten();
            return ends
                .map(|end| length(*end, (x, z)) - last.min(-first))
                .fold(f32::MAX, f32::min)
                .max(0.0);
        }
        // Off a bend, the way to the line is longer than to its straight part.
        let away = away.copysign(aside);
        (first - away).max(away - last).max(0.0)
    }

    /// Whether some of a rectangle is not level.
    pub(super) fn is_in(&self, area: &Lot) -> bool {
        let (width, length) = area.size();
        let (columns, rows) = ((width / 1.5).ceil() as u16 + 1, (length / 1.5).ceil() as u16 + 1);
        let [one, next, _, last] = area.corners();
        (0..=rows).any(|row| {
            let share = f32::from(row) / f32::from(rows);
            let (left, right) =
                (between(one, last, share), between(next, area.corners()[2], share));
            (0..=columns).any(|column| {
                let at = between(left, right, f32::from(column) / f32::from(columns));
                self.distance(at.0, at.1) == 0.0
            })
        })
    }

    /// Whether some of a square is not level. A course is never wholly inside one.
    pub(super) fn touches(&self, square: &Area) -> bool {
        let (x, z) = square.middle();
        let half = square.size().0.hypot(square.size().1) / 2.0;
        self.distance(x, z) < half && self.is_in(&Lot::from(square))
    }

    /// The straight parts that matter in `area`, as lines without a gap.
    pub(super) fn within(&self, area: &Area) -> Vec<Self> {
        // The strips of the sea go on far out, where the nearest part of its line is not across.
        let has_an_end = self.across.last().is_some_and(|it| it.1 == 0.0);
        let more = if has_an_end { 1.0 } else { ACROSS_THE_SEA };
        let asked = area.grown(self.reach() + more);
        let is_near = |ends: &[Point]| around(ends).grown(0.01).overlaps(&asked);
        let mut lines: Vec<Vec<Point>> = Vec::new();
        let mut last = None;
        for (at, ends) in self.points.windows(2).enumerate() {
            if !is_near(ends) {
                continue;
            }
            match lines.last_mut() {
                Some(line) if last == Some(at - 1) => line.push(ends[1]),
                _ => lines.push(ends.to_vec()),
            }
            last = Some(at);
        }
        lines.into_iter().map(|points| Self::new(points, self.across.clone())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quick_answer_for_far_places_is_the_same_as_the_distance() {
        let line = bent(&[(0.0, 0.0), (120.0, 30.0), (150.0, 160.0)]);
        for sea in [0.0, -3.0] {
            let course = Course::new(line.clone(), vec![(-9.0, 0.0), (-4.0, -2.0), (9.0, sea)]);
            for place in 0..900_u16 {
                let (row, column) = (f32::from(place / 30), f32::from(place % 30));
                let (x, z) = (column * 10.0 - 70.0, row * 10.0 - 70.0);
                for metres in [1.0, 6.0, 25.0] {
                    let is_near = course.distance(x, z) < metres;
                    assert_eq!(course.is_near(x, z, metres), is_near, "{metres} m from {x}, {z}");
                }
            }
        }
    }
}
