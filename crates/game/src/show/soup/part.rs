//! One part of a model: triangles that touch.

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use super::{SAME, Spare, TOUCH, dress::Pane, joined};
use crate::finish::Stuff;

/// How much larger one of two parts of one row may be than the other.
const ALIKE: f32 = 1.3;
/// How much of a level face counts beside an upright one: a rider looks at walls, not at floors.
const LEVEL_COUNTS: f32 = 0.35;
/// How much more a part that stands on the ground counts: without its legs, a table floats.
const LEGS_COUNT: f32 = 3.0;
/// A part that starts lower than this stands on the ground, in metres.
const ON_THE_GROUND: f32 = 0.05;
/// A part on the ground that is lower than this and wider than that is a floor or a foundation, in
/// metres. The walls on it count more.
const A_FLOOR: (f32, f32) = (0.8, 1.6);
/// A face counts as an underside when it looks down at least this much: 1 is straight down.
const DOWN: f32 = 0.9;
/// The narrow sides of a part have less than this share of its largest face.
const NARROW: f32 = 0.25;

/// One triangle of one colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Triangle {
    pub(super) corners: [Vec3; 3],
    pub(super) normals: [Vec3; 3],
    /// Linear red, green, blue and opacity.
    pub(super) color: [f32; 4],
    /// The share of the light around that reaches each corner, from 0 to 1.
    pub(super) light: [f32; 3],
    /// What it is made of, and which way its ribs or its grain run.
    pub(super) stuff: Stuff,
    pub(super) along: Vec3,
    /// Whether the game made it, and so knows its light and what it is made of.
    pub(super) is_known: bool,
    /// Whether it is a part of a roof where moss may grow.
    pub(super) is_roof: bool,
    /// Where each corner is on the common sheet of `facades.rs`, if it shows a picture of a whole model.
    pub(super) face: Option<[Vec2; 3]>,
    /// Where the model has its origin. Its places on the surface count from there.
    pub(super) origin: Vec3,
    /// The window or the door that the light levels paint on it.
    pub(super) pane: Option<Pane>,
}

impl Triangle {
    pub(super) fn new(corners: [Vec3; 3], normals: [Vec3; 3], color: [f32; 4]) -> Self {
        Self {
            corners,
            normals,
            color,
            light: [1.0; 3],
            stuff: Stuff::Plain,
            along: Vec3::Y,
            is_known: false,
            is_roof: false,
            face: None,
            origin: Vec3::ZERO,
            pane: None,
        }
    }

    pub(super) fn cross(&self) -> Vec3 {
        let [a, b, c] = self.corners;
        (b - a).cross(c - a) / 2.0
    }

    /// The distance between its longest side and the corner opposite.
    pub(super) fn width(&self) -> f32 {
        let [a, b, c] = self.corners;
        let longest = a.distance(b).max(b.distance(c)).max(c.distance(a));
        2.0 * self.cross().length() / longest.max(SAME)
    }
}

/// A closed part of a model, such as one board.
pub(super) struct Part {
    pub(super) triangles: Vec<Triangle>,
    pub(super) low: Vec3,
    high: Vec3,
    /// How much of it a rider sees, in square metres.
    pub(super) seen: f32,
    /// Which way it slopes: the two sides of a roof differ.
    lean: Vec3,
}

impl Part {
    pub(super) fn new(triangles: Vec<Triangle>) -> Self {
        let corners = || triangles.iter().flat_map(|it| it.corners);
        let (low, high) =
            (corners().fold(Vec3::MAX, Vec3::min), corners().fold(Vec3::MIN, Vec3::max));
        let seen = triangles
            .iter()
            .map(|it| it.cross())
            .map(|cross| Vec2::new(cross.xz().length(), LEVEL_COUNTS * cross.y).length());
        let lean = triangles.iter().map(|it| {
            let (cross, normal) = (it.cross(), it.cross().normalize_or_zero());
            cross * Vec3::new(normal.y, normal.z, normal.x)
        });
        Self { seen: seen.sum(), lean: lean.sum(), triangles, low, high }
    }

    pub(super) fn size(&self) -> Vec3 {
        self.high - self.low
    }

    /// How soon it goes when something is seen from further: the lowest first.
    pub(super) fn weight(&self) -> f32 {
        if self.low.y >= ON_THE_GROUND {
            self.seen
        } else if self.is_a_floor() {
            // Nobody sees what is in the ground.
            self.seen * self.high.y / self.size().y.max(SAME)
        } else {
            LEGS_COUNT * self.seen
        }
    }

    /// Whether it is a floor or a foundation on the ground.
    pub(super) fn is_a_floor(&self) -> bool {
        let (low, wide) = A_FLOOR;
        self.low.y < ON_THE_GROUND
            && (0.0..low).contains(&self.high.y)
            && self.size().xz().min_element() > wide
    }

    /// Whether it stands on this floor, and nowhere beside it.
    pub(super) fn is_on(&self, floor: &Self) -> bool {
        let is_at_its_height = self.low.y > 0.0 && self.low.y < floor.high.y + TOUCH;
        let (low, high) = (self.low.xz() + TOUCH, self.high.xz() - TOUCH);
        is_at_its_height && floor.low.xz().cmple(low).all() && floor.high.xz().cmpge(high).all()
    }

    /// Goes down to the ground, in the place of the floor that it stood on.
    pub(super) fn stand_on_the_ground(&mut self) {
        let low = self.low.y + TOUCH;
        for corner in self.triangles.iter_mut().flat_map(|it| &mut it.corners) {
            if corner.y < low {
                corner.y = 0.0;
            }
        }
    }

    pub(super) fn middle(&self) -> Vec3 {
        self.low.midpoint(self.high)
    }

    fn volume(&self) -> f32 {
        self.size().element_product()
    }

    /// Leaves out the triangles that nobody misses.
    pub(super) fn spare(&mut self, what: Spare) {
        match what {
            Spare::Small => {}
            Spare::Edges { thin, under } => {
                let area = |it: &Triangle| it.cross().length();
                let largest = self.triangles.iter().map(area).fold(0.0, f32::max);
                self.triangles.retain(|it| {
                    let is_edge = it.width() < thin && area(it) < NARROW * largest;
                    let is_under = it.corners.iter().all(|corner| corner.y < under)
                        && it.cross().normalize_or_zero().y < -DOWN;
                    !is_edge && !is_under
                });
            }
            Spare::Curves => self.triangles = self.without_curves(),
        }
    }

    /// Whether it is nearly a box, such as a post: it has a corner in each eighth of its box.
    pub(super) fn is_boxy(&self) -> bool {
        let middle = self.middle();
        let corners = self.triangles.iter().flat_map(|it| it.corners);
        let eighths: HashSet<u32> = corners.map(|it| it.cmpgt(middle).bitmask()).collect();
        eighths.len() == 8
    }

    /// Its triangles once all corners in the same eighth of its box are one: the one nearest to the
    /// corner of the box.
    fn without_curves(&self) -> Vec<Triangle> {
        let (middle, size) = (self.middle(), self.size().max(Vec3::splat(SAME)));
        let eighth = |corner: Vec3| corner.cmpgt(middle).bitmask();
        let outwards = |corner: Vec3| ((corner - middle) / size).abs().element_sum();
        let mut outermost: HashMap<u32, Vec3> = HashMap::new();
        for corner in self.triangles.iter().flat_map(|it| it.corners) {
            let kept = outermost.entry(eighth(corner)).or_insert(corner);
            if outwards(corner) > outwards(*kept) {
                *kept = corner;
            }
        }
        let mut known: HashSet<[u32; 3]> = HashSet::new();
        let mut kept = Vec::new();
        for triangle in &self.triangles {
            let mut names = triangle.corners.map(eighth);
            let corners = names.map(|name| outermost[&name]);
            // The same triangle always starts at its smallest name.
            let first = (0..3).min_by_key(|&at| names[at]).unwrap_or(0);
            names.rotate_left(first);
            let flat = Triangle { corners, ..*triangle };
            let normal = flat.cross().normalize_or_zero();
            if normal != Vec3::ZERO && known.insert(names) {
                kept.push(Triangle { normals: [normal; 3], ..flat });
            }
        }
        kept
    }

    fn is_beside(&self, other: &Self) -> bool {
        let is_alike = |one: f32, other: f32| one <= other * ALIKE && other <= one * ALIKE;
        self.triangles.len() == other.triangles.len()
            && is_alike(self.seen, other.seen)
            && is_alike(self.volume(), other.volume())
            && self.lean.distance(other.lean) < (ALIKE - 1.0) * self.seen
            && (self.low - TOUCH).cmple(other.high).all()
            && (self.high + TOUCH).cmpge(other.low).all()
    }
}

/// Replaces each row of three parts or more that touch and are alike by one part.
pub(super) fn rows(parts: Vec<Part>) -> Vec<Part> {
    let mut rows: Vec<Vec<Part>> = Vec::new();
    for part in parts {
        let (beside, mut others): (Vec<_>, Vec<_>) =
            rows.into_iter().partition(|row| row.iter().any(|it| it.is_beside(&part)));
        let mut row: Vec<Part> = beside.into_iter().flatten().collect();
        row.push(part);
        others.push(row);
        rows = others;
    }
    rows.into_iter().flat_map(|row| joined(&row).map_or(row, |it| vec![it])).collect()
}
