//! Palms, banana plants, and all others whose leaves are long: each leaf is one strip that bends.

use std::f32::consts::TAU;

use bevy::prelude::*;
use fastrand::Rng;

use super::{
    Detail,
    plant::{Paint, Plant, Strip},
    sheet::Cell,
};

/// A leaf that rises and then hangs.
#[derive(Clone, Copy)]
pub(super) struct Arch {
    pub(super) long: f32,
    /// How steep it leaves its foot, in radians: a quarter turn is straight up.
    pub(super) steep: f32,
    /// How far it has turned down at its tip, in radians.
    pub(super) falls: f32,
}

pub(super) fn paint(cell: Cell, red: f32, green: f32, blue: f32) -> Paint {
    Paint { cell, color: Vec3::new(red, green, blue) }
}

/// How many pieces a leaf has, and whether it is folded along its middle.
fn pieces(detail: Detail) -> (u8, bool) {
    match detail {
        Detail::Best => (10, true),
        Detail::Good => (8, true),
        Detail::Some => (4, false),
        Detail::Far => (2, false),
    }
}

/// How many sides a stem has.
pub(super) fn sides(detail: Detail) -> u8 {
    match detail {
        Detail::Best => 14,
        Detail::Good => 10,
        Detail::Some => 6,
        Detail::Far => 3,
    }
}

/// Grows one leaf from `foot`, towards `turn` radians around the stem.
pub(super) fn leaf(
    plant: &mut Plant,
    foot: Vec3,
    turn: f32,
    arch: Arch,
    strip: Strip,
    detail: Detail,
    rng: &mut Rng,
) {
    let (steps, is_folded) = pieces(detail);
    let out = Vec2::from_angle(turn);
    let out = Vec3::new(out.x, 0.0, out.y);
    let way = |along: f32| {
        let angle = arch.steep - arch.falls * along.powf(1.3);
        out * angle.cos() + Vec3::Y * angle.sin()
    };
    let mut at = foot;
    let mut path = vec![at];
    for step in 0..steps {
        let along = (f32::from(step) + 0.5) / f32::from(steps);
        at += way(along) * arch.long / f32::from(steps);
        path.push(at);
    }
    let up = Vec3::Y * arch.steep.cos() - out * arch.steep.sin();
    let strip = Strip { fold: strip.fold.filter(|_| is_folded), ..strip };
    plant.strip(&path, up, strip, rng);
}

/// Leaves all around one place: the oldest ones hang, the young ones stand.
struct Rosette {
    count: u8,
    long: f32,
    wide: f32,
    /// Of the lowest and of the highest leaf.
    steep: (f32, f32),
    falls: (f32, f32),
    leaf: Paint,
    fold: f32,
}

impl Rosette {
    fn grow(&self, plant: &mut Plant, foot: Vec3, detail: Detail, rng: &mut Rng) {
        // Far away, fewer and wider ones. Those that stay keep their place.
        let (every, wider) = match detail {
            Detail::Best | Detail::Good | Detail::Some => (1, 1.0),
            Detail::Far => (2, 1.4),
        };
        let first = rng.f32() * TAU;
        for number in 0..self.count {
            let age = f32::from(number) / f32::from(self.count.max(2) - 1);
            // The golden angle: no leaf hides the one below.
            let turn = first + f32::from(number) * 2.4 + 0.25 * (rng.f32() - 0.5);
            let between = |(old, young): (f32, f32)| old + (young - old) * age;
            let size = 0.88 + 0.2 * rng.f32();
            let arch = Arch {
                long: self.long * size,
                steep: between(self.steep) + 0.16 * (rng.f32() - 0.5),
                falls: between(self.falls) * (0.85 + 0.3 * rng.f32()),
            };
            // Old leaves are dry.
            let dry = Vec3::new(1.35, 1.02, 0.85).lerp(Vec3::ONE, (age * 5.0).min(1.0));
            let color = self.leaf.color * dry * (0.88 + 0.2 * rng.f32()) * (0.8 + 0.25 * age);
            let paint = Paint { color, ..self.leaf };
            let strip = Strip { paint, wide: self.wide * wider * size, fold: Some(self.fold) };
            if number % every == 0 {
                leaf(plant, foot, turn, arch, strip, detail, rng);
            } else {
                // The next ones stay the same.
                rng.f32();
            }
        }
    }
}

/// A trunk that bends as it grows: its height, how far its top leans along `x`, and its radius.
fn bent_trunk(high: f32, leans: f32, radius: f32, steps: u8) -> Vec<(Vec3, f32)> {
    let mut path = vec![(Vec3::NEG_Y * 0.1, radius * 1.7)];
    path.extend((0..=steps).map(|step| {
        let along = f32::from(step) / f32::from(steps);
        let up = 0.3 + (high - 0.3) * along;
        (Vec3::new(leans * along * along, up, 0.0), radius * (1.15 - 0.4 * along))
    }));
    path
}

pub(super) fn trunk_steps(detail: Detail) -> u8 {
    match detail {
        Detail::Best => 10,
        Detail::Good => 8,
        Detail::Some => 3,
        Detail::Far => 1,
    }
}

const PALM_LEAF: Paint = Paint { cell: Cell::Palm, color: Vec3::new(1.02, 1.08, 0.88) };

/// An oil palm.
pub(super) fn palm(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = bent_trunk(4.4, 0.0, 0.17, trunk_steps(detail));
    plant.stem(&trunk, sides(detail), paint(Cell::PalmBark, 0.82, 0.8, 0.78));
    let leaves = Rosette {
        count: 20,
        long: 2.75,
        wide: 0.92,
        steep: (0.05, 1.35),
        falls: (1.3, 0.9),
        leaf: PALM_LEAF,
        fold: 0.3,
    };
    leaves.grow(plant, Vec3::Y * 4.4, detail, rng);
}

/// A palm that leans, with nuts.
pub(super) fn coconut(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = bent_trunk(5.3, 1.5, 0.14, trunk_steps(detail) + 1);
    plant.stem(&trunk, sides(detail), paint(Cell::PalmBark, 1.08, 1.05, 1.02));
    let top = Vec3::new(1.5, 5.3, 0.0);
    let leaves = Rosette {
        count: 19,
        long: 2.7,
        wide: 0.98,
        steep: (-0.15, 1.3),
        falls: (1.15, 1.0),
        leaf: Paint { color: Vec3::new(1.12, 1.12, 0.85), ..PALM_LEAF },
        fold: 0.3,
    };
    leaves.grow(plant, top, detail, rng);
    if matches!(detail, Detail::Best | Detail::Good) {
        for number in 0..9u8 {
            let turn = Vec2::from_angle(f32::from(number) * 2.4);
            let at =
                top + Vec3::new(turn.x * 0.2, -0.16 - 0.07 * f32::from(number % 3), turn.y * 0.2);
            let husk = if number % 3 == 0 { [1.3, 1.0, 0.7] } else { [0.95, 1.05, 0.7] };
            let husk = Paint { cell: Cell::Stem, color: husk.into() };
            plant.ball(at, Vec3::new(0.1, 0.125, 0.1), 9, husk, [0.6, 0.95]);
        }
    }
}

/// A palm without a trunk.
pub(super) fn raffia(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let leaves = Rosette {
        count: 15,
        long: 2.7,
        wide: 0.8,
        steep: (0.75, 1.45),
        falls: (1.5, 1.0),
        leaf: PALM_LEAF,
        fold: 0.35,
    };
    leaves.grow(plant, Vec3::NEG_Y * 0.05, detail, rng);
}

/// Banana plants of different ages.
pub(super) fn banana(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    bananas_at(Vec3::ZERO, plant, detail, rng);
}

/// Four times the same, around the middle. From some way off, only the first keeps its leaves.
pub(super) fn bananas(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    bananas_at(Vec3::new(-2.1, 0.0, -1.9), plant, detail, rng);
    let others = match detail {
        Detail::Best | Detail::Good => detail,
        Detail::Some | Detail::Far => Detail::Far,
    };
    for foot in [Vec3::new(2.0, 0.0, -2.2), Vec3::new(-1.9, 0.0, 2.1), Vec3::new(2.2, 0.0, 1.9)] {
        bananas_at(foot, plant, others, rng);
    }
}

fn bananas_at(middle: Vec3, plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let stems = [(-0.35, 0.1, 1.6, 1.0), (0.5, -0.3, 1.15, 0.8), (0.2, 0.55, 0.7, 0.62)];
    let count = if detail == Detail::Far { 2 } else { 3 };
    for &(x, z, high, size) in &stems[..count] {
        let foot = middle + Vec3::new(x, 0.0, z);
        let path = [
            (foot - Vec3::Y * 0.1, 0.14 * size),
            (foot + Vec3::Y * high * 0.5, 0.11 * size),
            (foot + Vec3::Y * high, 0.075 * size),
        ];
        plant.stem(&path, sides(detail).min(12), paint(Cell::Stem, 1.0, 0.95, 0.85));
        let leaves = Rosette {
            count: 8,
            long: 1.75 * size,
            wide: 0.5 * size,
            steep: (0.35, 1.4),
            falls: (1.35, 0.75),
            leaf: paint(Cell::Banana, 1.0, 1.05, 0.9),
            fold: 0.28,
        };
        leaves.grow(plant, foot + Vec3::Y * high, detail, rng);
    }
}

/// Leaves that stand side by side, like a fan.
pub(super) fn traveller(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let path = [(Vec3::NEG_Y * 0.1, 0.19), (Vec3::Y * 0.45, 0.15), (Vec3::Y * 0.95, 0.13)];
    plant.stem(&path, sides(detail).min(12), paint(Cell::PalmBark, 0.95, 0.9, 0.82));
    let count = if detail == Detail::Far { 9 } else { 15u8 };
    for number in 0..count {
        let share = f32::from(number) / f32::from(count - 1) * 2.0 - 1.0;
        let lean = share * 1.32;
        let way = Vec3::new(lean.sin(), lean.cos(), 0.03 * (rng.f32() - 0.5));
        let foot = Vec3::new(share * 0.12, 0.8 + 0.18 * (1.0 - share.abs()), 0.0);
        let end = foot + way * 1.55;
        let stalk = paint(Cell::Stem, 1.05, 1.05, 0.9);
        plant.stem(&[(foot, 0.045), (end, 0.024)], 3, stalk);
        let color = Vec3::new(1.0, 1.06, 0.92) * (0.9 + 0.2 * rng.f32());
        let blade =
            Strip { paint: Paint { cell: Cell::Banana, color }, wide: 0.46, fold: Some(0.35) };
        // It turns its upper side to the middle of the fan, and hangs a little outwards.
        let steps = pieces(detail).0.min(8);
        let mut at = end;
        let mut places = vec![at];
        for step in 0..steps {
            let bend = lean + share.signum() * 0.55 * (f32::from(step) / f32::from(steps)).powi(2);
            at += Vec3::new(bend.sin(), bend.cos(), 0.0) * 1.7 / f32::from(steps);
            places.push(at);
        }
        // Seen from the street, the fan shows its flat side.
        let fold = blade.fold.filter(|_| pieces(detail).1);
        plant.strip(&places, Vec3::new(0.0, 0.25, 1.0), Strip { fold, ..blade }, rng);
    }
}

/// A bare stem, with leaves like hands at its top and fruit under them.
pub(super) fn papaya(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = bent_trunk(3.0, 0.06, 0.09, trunk_steps(detail));
    plant.stem(&trunk, sides(detail).min(12), paint(Cell::PalmBark, 1.08, 1.12, 0.95));
    let top = Vec3::new(0.06, 3.0, 0.0);
    let count = if detail == Detail::Far { 9 } else { 18u8 };
    for number in 0..count {
        let age = f32::from(number) / f32::from(count - 1);
        let turn = Vec2::from_angle(f32::from(number) * 2.4);
        let out = Vec3::new(turn.x, 0.0, turn.y);
        let steep = -0.25 + 1.5 * age;
        let way = out * steep.cos() + Vec3::Y * steep.sin();
        let long = 0.85 - 0.3 * age;
        let (foot, end) =
            (top + Vec3::Y * (0.35 * age - 0.15), top + way * long + Vec3::Y * 0.2 * age);
        if detail != Detail::Far {
            plant.stem(&[(foot, 0.016), (end, 0.009)], 3, paint(Cell::Stem, 1.1, 1.05, 0.8));
        }
        let ahead = (way + Vec3::NEG_Y * (0.55 - 0.3 * age)).normalize_or(out);
        let size = (0.72 + 0.2 * rng.f32()) * if detail == Detail::Far { 1.5 } else { 1.0 };
        let aside = out.cross(Vec3::Y);
        let own = Paint {
            cell: Cell::Hand,
            color: Vec3::new(1.0, 1.08, 0.88) * (0.88 + 0.24 * rng.f32()),
        };
        let normal = out * 0.35 + Vec3::Y;
        // The stalk ends in the middle of the hand.
        let place = (end - ahead * size * 0.42, end + ahead * size * 0.58);
        plant.twig(place, aside, [normal; 2], own, [0.78, 0.95], rng);
    }
    if matches!(detail, Detail::Best | Detail::Good) {
        for number in 0..10u8 {
            let turn = Vec2::from_angle(f32::from(number) * 2.4);
            let low = 0.18 + 0.055 * f32::from(number);
            let at = top + Vec3::new(turn.x * 0.13, -low, turn.y * 0.13);
            let color = if number > 6 { [1.7, 1.15, 0.5] } else { [0.95, 1.05, 0.75] };
            let skin = Paint { cell: Cell::Stem, color: color.into() };
            plant.ball(at, Vec3::new(0.075, 0.125, 0.075), 9, skin, [0.75, 1.0]);
        }
    }
}
