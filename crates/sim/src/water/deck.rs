//! Decks of planks on posts over a lake: the boardwalks between the houses, and the ground that each
//! house stands on. They are as high over the land as a bridge.

use std::{collections::HashMap, sync::Arc};

use super::{Waters, course::Point, lake::Lake};
use crate::map::{Building, Life, Lot, Street};

mod boards;

pub use boards::{Board, Edge};

/// A boardwalk and the porch of a house touch, or are at most this far apart, in metres.
const PORCH: f32 = 2.2;
/// How far a yard goes under the porch towards its boardwalk and beside its house, in metres.
const YARD: (f32, f32) = (2.4, 0.45);
/// A boardwalk goes on over dry land for so many metres, up to the level ground.
const ASHORE: f32 = 3.0;
/// Lower than this, the ground beside a boardwalk needs planks over it.
const TOO_LOW: f32 = -0.02;
/// Lower than this, a road on firm land goes down the bank of the lake.
const DOWN_THE_BANK: f32 = -0.15;
/// Between two places over water, a boardwalk stays a deck over so much dry land, in metres.
const SHORT: f32 = 5.0;
/// Half the size of the landing stage at the end of a boardwalk: enough to turn a bike around.
const LANDING: f32 = 2.6;
/// Side of a square of the list of decks, in metres.
const SQUARE: f32 = 10.0;
/// Two ends this close to each other are one corner, in metres.
const SAME: f32 = 0.05;

/// What a deck is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeckKind {
    /// People walk and ride there.
    Walk,
    /// A house stands on it, with its porch.
    Yard,
}

/// A level rectangle of planks. Its first side follows its boardwalk, or the front of its house.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deck {
    /// The ground under it.
    pub area: Lot,
    /// What it is for.
    pub kind: DeckKind,
}

/// The decks of a map, by where they are.
#[derive(Debug, Clone, Default)]
pub(super) struct Decks(Arc<Known>);

#[derive(Debug, Default)]
struct Known {
    all: Vec<Deck>,
    /// The numbers of those that have a part of each square.
    squares: HashMap<(i32, i32), Vec<usize>>,
}

impl PartialEq for Decks {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.all == other.0.all
    }
}

fn square((x, z): Point) -> (i32, i32) {
    ((x / SQUARE).floor() as i32, (z / SQUARE).floor() as i32)
}

impl Decks {
    fn new(all: Vec<Deck>) -> Self {
        let mut squares: HashMap<_, Vec<usize>> = HashMap::new();
        for (number, deck) in all.iter().enumerate() {
            let bounds = deck.area.bounds();
            let ((left, top), (right, bottom)) = (square(bounds.low), square(bounds.high));
            for at in (left..=right).flat_map(|x| (top..=bottom).map(move |z| (x, z))) {
                squares.entry(at).or_default().push(number);
            }
        }
        Self(Arc::new(Known { all, squares }))
    }

    pub(super) fn all(&self) -> &[Deck] {
        &self.0.all
    }

    /// The deck at a place. Where two lie over each other, the first one.
    pub(super) fn at(&self, x: f32, z: f32) -> Option<&Deck> {
        let near = self.0.squares.get(&square((x, z)))?;
        near.iter().map(|&it| &self.0.all[it]).find(|deck| deck.area.contains(x, z))
    }

    /// The numbers of the decks that overlap this lot, each once and in order.
    fn over(&self, lot: &Lot) -> Vec<usize> {
        let bounds = lot.bounds();
        let ((left, top), (right, bottom)) = (square(bounds.low), square(bounds.high));
        let squares = (left..=right).flat_map(|x| (top..=bottom).map(move |z| (x, z)));
        let near = squares.filter_map(|at| self.0.squares.get(&at)).flatten().copied();
        let mut near: Vec<_> = near.filter(|&it| self.0.all[it].area.overlaps(lot)).collect();
        near.sort_unstable();
        near.dedup();
        near
    }
}

/// Whether a street gets planks where it leads over the lake: each one of the houses on stilts, and one of
/// the firm land whose road goes down the bank. Beside the planks of another one, a low road is a step.
fn needs_planks(lake: &Lake, street: &Street) -> bool {
    let steps = street.length().ceil() as u16;
    let is_low = |step| {
        let (x, z) = street.point(f32::from(step).min(street.length()), 0.0);
        lake.height(x, z) < DOWN_THE_BANK
    };
    street.life == Life::Stilts || (0..=steps).any(is_low)
}

/// The parts of a street over the lake, from where to where along it.
fn over_the_lake(lake: &Lake, street: &Street) -> Vec<(f32, f32)> {
    let steps = street.length().ceil().max(1.0) as u16;
    let mut parts: Vec<(f32, f32)> = Vec::new();
    for along in (0..=steps).map(|step| street.length() * f32::from(step) / f32::from(steps)) {
        let is_low = [-1.0, 0.0, 1.0].into_iter().any(|side| {
            let (x, z) = street.point(along, side * street.half_width);
            lake.height(x, z) < TOO_LOW
        });
        match parts.last_mut() {
            Some(last) if is_low && along - last.1 < SHORT => last.1 = along,
            _ if is_low => parts.push((along, along)),
            _ => {}
        }
    }
    parts
}

/// The boardwalk of one street. It goes on past its ends, so that no hole stays open in a bend.
fn walk<'a>(lake: &'a Lake, street: &'a Street) -> impl Iterator<Item = Deck> + 'a {
    over_the_lake(lake, street).into_iter().map(|(from, to)| {
        let past = 0.9 * street.half_width;
        let start = if from <= 0.0 { -past } else { (from - ASHORE).max(-past) };
        let length = street.length();
        let end = if to >= length { length + past } else { (to + ASHORE).min(length + past) };
        let middle = street.point(f32::midpoint(start, end), 0.0);
        let area = Lot::around(middle, ((end - start) / 2.0, street.half_width), street.ahead());
        Deck { area, kind: DeckKind::Walk }
    })
}

/// The landing stages: where a boardwalk ends over the water and no other one goes on.
fn landings(lake: &Lake, streets: &[Street]) -> Vec<Deck> {
    let ends = |it: &Street| [(it.from, it.ahead()), (it.to, it.ahead())];
    let is_alone = |at: Point| {
        streets
            .iter()
            .filter(|it| it.passes(at) || super::course::length(it.from, at) < SAME)
            .count()
            == 1
    };
    let walks = streets.iter().filter(|it| needs_planks(lake, it));
    let ends = walks.flat_map(ends).filter(|(at, _)| lake.out(at.0, at.1) > 0.0 && is_alone(*at));
    let deck = |(at, ahead)| Deck {
        area: Lot::around(at, (LANDING, LANDING), ahead),
        kind: DeckKind::Walk,
    };
    ends.map(deck).collect()
}

/// The planks under a house and in front of it.
fn yard(house: &Building) -> Lot {
    let ((x, z), (width, depth)) = (house.area.middle(), house.area.size());
    let ((ahead_x, ahead_z), (front, beside)) = (house.towards, YARD);
    let by = (front - beside) / 2.0;
    let half = (width / 2.0 + beside, (depth + front + beside) / 2.0);
    Lot::around((x + by * ahead_x, z + by * ahead_z), half, (ahead_z, -ahead_x))
}

impl Waters {
    /// The same waters with a boardwalk wherever a street leads over the lake.
    pub(crate) fn with_boardwalks(self, streets: &[Street]) -> Self {
        let Some(lake) = &self.lake else { return self };
        let streets_over_it = streets.iter().filter(|it| needs_planks(lake, it));
        let mut walks: Vec<Deck> = streets_over_it.flat_map(|street| walk(lake, street)).collect();
        // The large ones come first: their planks go on through each crossing.
        walks.sort_by(|one, other| other.area.size().1.total_cmp(&one.area.size().1));
        walks.extend(landings(lake, streets));
        Self { decks: Decks::new(walks), ..self }
    }

    /// The same waters with a deck under each of these buildings that stands over the lake.
    pub(crate) fn with_yards(self, buildings: &[Building]) -> Self {
        let Some(lake) = &self.lake else { return self };
        let is_over = |it: &&Building| lake.is_in(&it.area) && self.is_beside_a_boardwalk(&it.area);
        let yards = buildings.iter().filter(is_over).map(yard);
        let walks = self.decks.all().iter().filter(|it| it.kind == DeckKind::Walk).copied();
        let decks = walks.chain(yards.map(|area| Deck { area, kind: DeckKind::Yard })).collect();
        Self { decks: Decks::new(decks), ..self }
    }

    /// The decks over the lake: the boardwalks first.
    #[must_use]
    pub fn decks(&self) -> &[Deck] {
        self.decks.all()
    }

    /// Whether this place is on a deck.
    #[must_use]
    pub fn has_a_deck_at(&self, x: f32, z: f32) -> bool {
        self.decks.at(x, z).is_some()
    }

    /// Whether no deck has a part in this lot.
    pub(crate) fn is_free_of_decks(&self, lot: &Lot) -> bool {
        self.decks.over(lot).is_empty()
    }

    /// Whether a house here has its porch on a boardwalk.
    fn is_beside_a_boardwalk(&self, lot: &Lot) -> bool {
        let near = self.decks.over(&lot.grown(PORCH));
        near.into_iter().any(|it| self.decks.all()[it].kind == DeckKind::Walk)
    }

    /// Whether a house can stand here: on level ground, or on stilts beside a boardwalk.
    #[must_use]
    pub fn carries(&self, lot: &Lot) -> bool {
        self.leaves(lot) || self.is_beside_a_boardwalk(lot)
    }

    /// Whether all of this lot lies on level ground or on decks.
    #[must_use]
    pub fn holds_up(&self, lot: &Lot) -> bool {
        let planks = || {
            let (x, z) = lot.middle();
            self.has_a_deck_at(x, z) && lot.corners().iter().all(|&(x, z)| self.has_a_deck_at(x, z))
        };
        self.leaves(lot) || planks()
    }

    /// Whether someone who needs this much room can stand here: no bank and no water is so near, or
    /// they stand on a deck.
    #[must_use]
    pub fn has_a_stand(&self, x: f32, z: f32, room: f32) -> bool {
        !self.is_near(x, z, room) || self.has_planks_around(x, z, room)
    }

    /// Whether a deck lies here and this far around, in metres.
    #[must_use]
    pub fn has_planks_around(&self, x: f32, z: f32, room: f32) -> bool {
        let sides = [(0.0, 0.0), (room, 0.0), (-room, 0.0), (0.0, room), (0.0, -room)];
        !self.decks.all().is_empty()
            && sides.iter().all(|(dx, dz)| self.has_a_deck_at(x + dx, z + dz))
    }
}

#[cfg(test)]
mod tests;
