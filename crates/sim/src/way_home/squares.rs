//! The ground cut into squares, and the cheapest way over them.

use std::{cmp::Reverse, collections::BinaryHeap, ops::Range};

use super::{BETWEEN_GOODS, BODY, FREE, ON_THE_ROAD, Place, THROUGH_A_WALL, Ways, length, minus};
use crate::{
    map::{Area, Lot},
    water::Waters,
};

/// Side of a square of the ground, in metres. Someone goes from the middle of one to the next.
pub(super) const SQUARE: f32 = 0.5;
/// Further down than this, someone would slide into the water, in metres.
const DOWN_THE_BANK: f32 = -0.15;

/// A part of the ground, cut into squares, and what a metre of each one costs.
pub(super) struct Squares {
    low: Place,
    across: usize,
    along: usize,
    costs: Vec<f32>,
}

impl Squares {
    pub(super) fn of(ways: &Ways, part: &Area) -> Self {
        let count = |metres: f32| (metres / SQUARE).ceil() as usize + 1;
        let (across, along) = (count(part.size().0), count(part.size().1));
        let costs = vec![THROUGH_A_WALL; across * along];
        let mut squares = Self { low: part.low, across, along, costs };
        // What comes later covers what came before.
        let layers = [
            (&ways.ground, FREE),
            (&ways.roads, ON_THE_ROAD),
            (&ways.goods, BETWEEN_GOODS),
            (&ways.walls, THROUGH_A_WALL),
        ];
        for (lots, cost) in layers {
            lots.iter().for_each(|lot| squares.cover(lot, cost));
        }
        squares.cover_the_water(&ways.waters, part);
        squares
    }

    /// The same squares, with vehicles that stand there now.
    pub(super) fn past(mut self, vehicles: &[Lot]) -> Self {
        // A way may pass half a square closer than the middle of a square.
        let room = BODY + SQUARE / 2.0;
        vehicles.iter().for_each(|lot| self.cover(&lot.grown(room), THROUGH_A_WALL));
        self
    }

    /// Nobody walks down a steep bank or through a river: people take the bridge.
    fn cover_the_water(&mut self, waters: &Waters, part: &Area) {
        let ((x, z), (across, along)) = (part.middle(), part.size());
        if !waters.is_near(x, z, across.hypot(along) / 2.0) {
            return;
        }
        let waters = waters.within(part);
        for square in 0..self.costs.len() {
            let (x, z) = self.middle(square);
            if waters.bed(x, z) < DOWN_THE_BANK && waters.bridge_at(x, z).is_none() {
                self.costs[square] = THROUGH_A_WALL;
            }
        }
    }

    /// Gives this cost to every square whose middle is in the lot.
    fn cover(&mut self, lot: &Lot, cost: f32) {
        let corners = lot.corners();
        let columns = Self::between(corners.map(|at| at.0), self.low.0, self.across);
        for row in Self::between(corners.map(|at| at.1), self.low.1, self.along) {
            for column in columns.clone() {
                let square = row * self.across + column;
                let (x, z) = self.middle(square);
                if lot.contains(x, z) {
                    self.costs[square] = cost;
                }
            }
        }
    }

    /// The numbers of the squares, out of `count` from `low` on, that lie between these corners.
    fn between(corners: [f32; 4], low: f32, count: usize) -> Range<usize> {
        let first = corners.into_iter().fold(f32::MAX, f32::min);
        let last = corners.into_iter().fold(f32::MIN, f32::max);
        // A negative number becomes 0.
        let number = |at: f32| ((at - low) / SQUARE) as usize;
        number(first)..(number(last) + 1).min(count)
    }

    fn at(&self, (x, z): Place) -> usize {
        let number = |at: f32, low: f32, count: usize| {
            (((at - low) / SQUARE).round() as usize).min(count - 1)
        };
        number(z, self.low.1, self.along) * self.across + number(x, self.low.0, self.across)
    }

    fn middle(&self, square: usize) -> Place {
        let (column, row) = (square % self.across, square / self.across);
        (self.low.0 + column as f32 * SQUARE, self.low.1 + row as f32 * SQUARE)
    }

    /// The squares around this one, and how far they are, in metres.
    fn next_to(&self, square: usize) -> impl Iterator<Item = (usize, f32)> {
        let (column, row) = (square % self.across, square / self.across);
        let rows = row.saturating_sub(1)..=(row + 1).min(self.along - 1);
        let columns = column.saturating_sub(1)..=(column + 1).min(self.across - 1);
        let across = self.across;
        rows.flat_map(move |r| columns.clone().map(move |c| (r, c)))
            .filter(move |at| *at != (row, column))
            .map(move |(r, c)| {
                let is_corner = r != row && c != column;
                let metres = if is_corner { SQUARE * std::f32::consts::SQRT_2 } else { SQUARE };
                (r * across + c, metres)
            })
    }

    /// Whether a way goes through a wall or over the end of the ground, further than `near` from its
    /// two ends, in metres.
    pub(super) fn meets_a_wall(&self, places: &[Place], near: f32) -> bool {
        let (Some(&first), Some(&last)) = (places.first(), places.last()) else { return false };
        let is_between = |at: Place| [first, last].iter().all(|it| length(minus(at, *it)) > near);
        places.windows(2).any(|leg| {
            let way = minus(leg[1], leg[0]);
            let steps = (length(way) / (SQUARE / 2.0)).ceil().max(1.0) as u16;
            // The same places as in `line`, or a way that only passes a corner would be refused.
            (0..steps)
                .map(|step| (f32::from(step) + 0.5) / f32::from(steps))
                .map(|share| (leg[0].0 + way.0 * share, leg[0].1 + way.1 * share))
                .any(|at| is_between(at) && self.costs[self.at(at)] >= THROUGH_A_WALL)
        })
    }

    /// What a straight line costs.
    fn line(&self, from: Place, to: Place) -> f32 {
        let way = minus(to, from);
        let steps = (length(way) / (SQUARE / 2.0)).ceil().max(1.0) as u16;
        let sum: f32 = (0..steps)
            .map(|step| (f32::from(step) + 0.5) / f32::from(steps))
            .map(|share| self.costs[self.at((from.0 + way.0 * share, from.1 + way.1 * share))])
            .sum();
        sum * length(way) / f32::from(steps)
    }

    /// The corners of the cheapest way from one of the places to another place, with both ends.
    pub(super) fn way(&self, from: &[Place], to: Place) -> Option<Vec<Place>> {
        // In centimetres of free ground, for the queue needs whole numbers.
        let whole = |cost: f32| (cost * 100.0) as u32;
        let left = |square: usize| whole(length(minus(self.middle(square), to)) * FREE);
        let end = self.at(to);
        let mut best = vec![u32::MAX; self.costs.len()];
        let mut before = vec![usize::MAX; self.costs.len()];
        let mut queue = BinaryHeap::new();
        for square in from.iter().map(|at| self.at(*at)) {
            best[square] = whole(self.costs[square] * SQUARE);
            queue.push(Reverse((best[square] + left(square), square)));
        }
        while let Some(Reverse((cost, square))) = queue.pop() {
            if square == end {
                break;
            }
            if cost > best[square] + left(square) {
                continue;
            }
            for (next, metres) in self.next_to(square) {
                let middle = f32::midpoint(self.costs[square], self.costs[next]);
                let cost = best[square] + whole(middle * metres);
                if cost < best[next] {
                    (best[next], before[next]) = (cost, square);
                    queue.push(Reverse((cost + left(next), next)));
                }
            }
        }
        let mut squares = vec![end];
        while let Some(&last) = squares.last()
            && before[last] != usize::MAX
        {
            squares.push(before[last]);
        }
        squares.reverse();
        let start = from.iter().find(|at| squares.first() == Some(&self.at(**at)))?;
        let mut places = vec![*start];
        places.extend(squares.iter().skip(1).map(|it| self.middle(*it)));
        places.push(to);
        Some(self.straight(&places))
    }

    /// The same way with fewer corners: straight on wherever that costs no more.
    fn straight(&self, places: &[Place]) -> Vec<Place> {
        let mut corners = places[..1].to_vec();
        let mut at = 0;
        while at + 1 < places.len() {
            let from = places[at];
            let mut by_squares = self.line(from, places[at + 1]);
            let mut to = at + 1;
            while let Some(&next) = places.get(to + 1) {
                by_squares += self.line(places[to], next);
                if self.line(from, next) > by_squares + 0.01 {
                    break;
                }
                to += 1;
            }
            corners.push(places[to]);
            at = to;
        }
        corners
    }
}
