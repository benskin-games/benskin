//! Cuts the decks into flat pieces that never lie over each other, and finds their outer edges.
//!
//! Where two decks overlap, the planks of the first one go on, and those of the other one stop there.
//! So what the player sees and what the bike rides on are the same, and no two faces lie in each other.

use super::{Deck, DeckKind, Decks, Point};
use crate::{
    map::Lot,
    water::{Waters, course::length},
};

/// A smaller piece is a mistake of rounding, in square metres.
const SMALLEST: f64 = 1e-3;
/// About the length of one part of an edge, in metres.
const PART: f32 = 2.0;
/// The ground this far outside an edge says whether the edge lies on land, in metres.
const OUTSIDE: f32 = 0.4;
/// Where the ground there is lower than this, the deck ends over the water.
const ON_LAND: f32 = -0.12;
/// Nobody sees a shorter edge, in metres.
const SHORTEST: f32 = 0.05;

/// Numbers of 64 bits, so that two neighbours are cut at one place.
type Corner = (f64, f64);

/// A flat convex piece of a deck.
#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    /// Seen from above, with `x` to the right and `z` down, they follow each other counter-clockwise.
    pub corners: Vec<Point>,
    /// The direction of the boardwalk, or of the front of the house. The planks lie across it.
    pub ahead: Point,
    /// What its deck is for.
    pub kind: DeckKind,
}

/// A straight part of the outer edge of the decks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
    /// Where it starts. Outside is on the right of who goes to its end.
    pub from: Point,
    /// Where it ends.
    pub to: Point,
    /// The direction to the outside, with the length 1.
    pub out: Point,
    /// Whether ground lies beside it, so that people walk up to the deck there.
    pub is_on_land: bool,
}

/// The four corners of a lot, counter-clockwise from above.
fn around(lot: &Lot) -> Vec<Corner> {
    lot.corners().map(|(x, z)| (f64::from(x), f64::from(z))).to_vec()
}

/// Twice the size of a piece, more than 0 when its corners go around counter-clockwise.
fn twice(piece: &[Corner]) -> f64 {
    let next = piece.iter().cycle().skip(1);
    piece.iter().zip(next).map(|(one, other)| other.0 * one.1 - one.0 * other.1).sum()
}

/// The parts of a piece on the left and on the right of the line through two points.
fn split(piece: &[Corner], from: Corner, to: Corner) -> [Vec<Corner>; 2] {
    const ON_IT: f64 = 1e-6;
    let long = (to.0 - from.0).hypot(to.1 - from.1);
    let side = |at: &Corner| {
        ((to.1 - from.1) * (at.0 - from.0) - (to.0 - from.0) * (at.1 - from.1)) / long
    };
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for (corner, next) in piece.iter().zip(piece.iter().cycle().skip(1)) {
        let (here, there) = (side(corner), side(next));
        if here >= -ON_IT {
            left.push(*corner);
        }
        if here <= ON_IT {
            right.push(*corner);
        }
        if (here > ON_IT && there < -ON_IT) || (here < -ON_IT && there > ON_IT) {
            let share = here / (here - there);
            let at =
                (corner.0 + (next.0 - corner.0) * share, corner.1 + (next.1 - corner.1) * share);
            left.push(at);
            right.push(at);
        }
    }
    [left, right].map(|part| if twice(&part) > 2.0 * SMALLEST { part } else { Vec::new() })
}

/// What is left of these pieces outside of a lot.
fn without(pieces: Vec<Vec<Corner>>, lot: &Lot) -> Vec<Vec<Corner>> {
    let lines = around(lot);
    let mut left = Vec::new();
    for piece in pieces {
        let mut inside = piece;
        for (from, to) in lines.iter().zip(lines.iter().cycle().skip(1)) {
            if inside.is_empty() {
                break;
            }
            let [within, outside] = split(&inside, *from, *to);
            if !outside.is_empty() {
                left.push(outside);
            }
            inside = within;
        }
    }
    left
}

/// The parts of a line, as shares of its length, that are outside of a lot.
fn uncovered(parts: Vec<(f32, f32)>, (from, to): (Point, Point), lot: &Lot) -> Vec<(f32, f32)> {
    let ((x, z), (ahead_x, ahead_z), (long, wide)) = (lot.middle(), lot.ahead(), lot.size());
    let place = |at: Point| {
        let (dx, dz) = (at.0 - x, at.1 - z);
        (dx * ahead_x + dz * ahead_z, dz * ahead_x - dx * ahead_z)
    };
    let (start, end) = (place(from), place(to));
    // An edge that lies on the edge of the other deck is inside too.
    const TOUCHES: f32 = 0.01;
    let mut inside = (0.0_f32, 1.0_f32);
    for (from, to, half) in [(start.0, end.0, long / 2.0), (start.1, end.1, wide / 2.0)] {
        let (half, way) = (half + TOUCHES, to - from);
        if way.abs() < 1e-5 {
            if from.abs() > half {
                return parts;
            }
            continue;
        }
        let (one, other) = ((-half - from) / way, (half - from) / way);
        inside = (inside.0.max(one.min(other)), inside.1.min(one.max(other)));
    }
    if inside.0 >= inside.1 {
        return parts;
    }
    let rest = |(from, to): (f32, f32)| [(from, to.min(inside.0)), (from.max(inside.1), to)];
    parts.into_iter().flat_map(rest).filter(|(from, to)| to - from > 1e-3).collect()
}

impl Decks {
    /// The planks of one deck that no deck before it covers.
    fn boards(&self, number: usize) -> impl Iterator<Item = Board> + use<> {
        let Deck { area, kind } = self.all()[number];
        let before = self.over(&area).into_iter().take_while(|&it| it < number);
        let pieces =
            before.fold(vec![around(&area)], |left, it| without(left, &self.all()[it].area));
        pieces.into_iter().map(move |piece| Board {
            corners: piece.into_iter().map(|(x, z)| (x as f32, z as f32)).collect(),
            ahead: area.ahead(),
            kind,
        })
    }

    /// The parts of the edge of one deck that no other deck covers.
    fn edges(&self, number: usize) -> Vec<(Point, Point)> {
        let area = self.all()[number].area;
        let others: Vec<Lot> = self
            .over(&area.grown(0.05))
            .into_iter()
            .filter(|&it| it != number)
            .map(|it| self.all()[it].area)
            .collect();
        let corners = area.corners();
        let mut edges = Vec::new();
        for (from, to) in corners.into_iter().zip(corners.into_iter().cycle().skip(1)) {
            let parts =
                others.iter().fold(vec![(0.0, 1.0)], |left, lot| uncovered(left, (from, to), lot));
            let at =
                |share: f32| (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share);
            let ends = parts.into_iter().map(|(start, end)| (at(start), at(end)));
            edges.extend(ends.filter(|(from, to)| length(*from, *to) > SHORTEST));
        }
        edges
    }
}

impl Waters {
    /// The planks of all decks, as pieces that never lie over each other.
    #[must_use]
    pub fn boards(&self) -> Vec<Board> {
        (0..self.decks().len()).flat_map(|it| self.decks.boards(it)).collect()
    }

    /// The outer edges of all decks, in short parts.
    #[must_use]
    pub fn deck_edges(&self) -> Vec<Edge> {
        let mut edges: Vec<Edge> = Vec::new();
        for (from, to) in (0..self.decks().len()).flat_map(|it| self.decks.edges(it)) {
            let (dx, dz) = (to.0 - from.0, to.1 - from.1);
            let long = dx.hypot(dz);
            // The corners go around counter-clockwise from above.
            let out = (-dz / long, dx / long);
            let count = (long / PART).ceil().max(1.0) as u16;
            let at = |step: u16| {
                let share = f32::from(step) / f32::from(count);
                (from.0 + dx * share, from.1 + dz * share)
            };
            let mut last: Option<Edge> = None;
            for step in 0..count {
                let (from, to) = (at(step), at(step + 1));
                let middle = (f32::midpoint(from.0, to.0), f32::midpoint(from.1, to.1));
                let ground = self.bed(middle.0 + out.0 * OUTSIDE, middle.1 + out.1 * OUTSIDE);
                let is_on_land = ground > ON_LAND;
                match &mut last {
                    Some(edge) if edge.is_on_land == is_on_land => edge.to = to,
                    _ => edges.extend(last.replace(Edge { from, to, out, is_on_land })),
                }
            }
            edges.extend(last);
        }
        edges
    }
}
