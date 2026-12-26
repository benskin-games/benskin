//! What grows in the moss of an old roof: ferns, mushrooms and grass.

use std::f32::consts::TAU;

use bevy::prelude::*;
use fastrand::Rng;

use super::{
    Detail,
    palms::{Arch, leaf, paint},
    plant::{Plant, Strip},
    sheet::Cell,
    span::Span,
};

/// The plants reach this far into the moss, in metres.
const SINKS: f32 = 0.02;
/// How many different plants of each kind there are.
const EACH: usize = 6;

/// A kind of plant on a roof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OnRoof {
    Fern,
    /// A few mushrooms with their feet together.
    Mushrooms,
    Grass,
}

impl OnRoof {
    const ALL: [Self; 3] = [Self::Fern, Self::Mushrooms, Self::Grass];

    fn grow(self, detail: Detail, rng: &mut Rng) -> Plant {
        let mut plant = Plant::default();
        match self {
            Self::Fern => fern(&mut plant, detail, rng),
            Self::Mushrooms => mushrooms(&mut plant, detail, rng),
            Self::Grass => grass(&mut plant, rng),
        }
        plant
    }
}

/// Leaves around one place. The old ones lie on the roof, and the young ones stand.
fn fern(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let count = 7 + rng.u8(0..4);
    let first = rng.f32() * TAU;
    for number in 0..count {
        let young = f32::from(number) / f32::from(count);
        let long = (0.34 + 0.2 * rng.f32()) * (1.0 - 0.25 * young);
        let arch = Arch { long, steep: 0.55 + 0.7 * young, falls: 1.5 - 0.4 * young };
        let light = 0.85 + 0.3 * rng.f32();
        let color = Vec3::new(1.0 + 0.25 * young, 1.18, 0.75) * light;
        let paint = paint(Cell::Palm, color.x, color.y, color.z);
        let strip = Strip { paint, wide: long * 0.42, fold: Some(0.25) };
        let turn = first + f32::from(number) * 2.4 + 0.3 * rng.f32();
        leaf(plant, Vec3::ZERO, turn, arch, strip, detail, rng);
    }
}

/// The outline of a cap from its middle below to its top: how far from the middle, and how high, in
/// widths of half a cap.
const CAP: [(f32, f32); 6] =
    [(0.15, -0.02), (0.96, -0.14), (1.0, -0.04), (0.84, 0.22), (0.48, 0.42), (0.0, 0.5)];

/// Brown, cream or orange caps, the largest in the middle.
fn mushrooms(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    // The picture of a green stem gives the fibres, so these take its green away.
    let cream = Vec3::new(1.75, 1.32, 2.25);
    let cap = [Vec3::new(1.15, 0.58, 0.72), cream, Vec3::new(1.75, 0.66, 0.55)][rng.usize(0..3)];
    let sides = if detail == Detail::Some { 8 } else { 14 };
    let first = rng.f32() * TAU;
    for number in 0..3 + rng.u8(0..3) {
        let turn = Vec2::from_angle(first + f32::from(number) * 2.4);
        let away = 0.075 * f32::from(number).sqrt();
        let size = (0.05 + 0.03 * rng.f32()) * if number == 0 { 1.5 } else { 0.9 };
        let foot = Vec3::new(turn.x, 0.0, turn.y) * away;
        let top = foot * 1.6 + Vec3::Y * size * (1.2 + 0.7 * rng.f32());
        let light = 0.85 + 0.25 * rng.f32();
        let [cap, stem] =
            [cap, cream].map(|it| paint(Cell::Stem, it.x * light, it.y * light, it.z * light));
        plant.stem(&[(foot - Vec3::Y * SINKS, size * 0.22), (top, size * 0.16)], 4, stem);
        plant.round(top, size, &CAP, sides, cap);
    }
}

fn grass(plant: &mut Plant, rng: &mut Rng) {
    let first = rng.f32() * TAU;
    let cell = if rng.bool() { Cell::Grass } else { Cell::Weed };
    let color = paint(cell, 1.05, 1.0, 0.75);
    for picture in 0..3u8 {
        let turn = Vec2::from_angle(first + f32::from(picture) * TAU / 3.0);
        let (out, aside) = (Vec3::new(turn.x, 0.0, turn.y), Vec3::new(-turn.y, 0.0, turn.x));
        let long = 0.16 + 0.12 * rng.f32();
        let tip = (Vec3::Y * 0.9 + out * 0.45) * long;
        plant.fan(&[out * 0.01 - Vec3::Y * SINKS, tip], aside, color, rng);
    }
}

/// The plants that every roof takes copies of.
pub(crate) struct RoofNursery(Vec<Plant>);

impl RoofNursery {
    pub(crate) fn of(detail: Detail) -> Self {
        let mut rng = Rng::with_seed(29);
        let kinds = OnRoof::ALL.into_iter().flat_map(|kind| [kind; EACH]);
        Self(kinds.map(|kind| kind.grow(detail, &mut rng)).collect())
    }

    fn one(&self, kind: OnRoof, rng: &mut Rng) -> &Plant {
        &self.0[kind as usize * EACH + rng.usize(0..EACH)]
    }
}

/// The plants of some roofs, which are one mesh.
#[derive(Default)]
pub(crate) struct RoofPlants(Plant);

impl RoofPlants {
    /// Puts a plant on a roof that looks this way. It shows up to `until` metres from the camera.
    pub(crate) fn add(
        &mut self,
        kind: OnRoof,
        (foot, normal): (Vec3, Vec3),
        until: f32,
        nursery: &RoofNursery,
        rng: &mut Rng,
    ) {
        let first = self.0.corners();
        // It grows towards the light, and leans a little with the roof.
        let up = Vec3::Y.lerp(normal, 0.35);
        let turn = Quat::from_rotation_arc(Vec3::Y, up.normalize_or(Vec3::Y))
            * Quat::from_rotation_y(rng.f32() * TAU);
        let size = 0.7 + 0.6 * rng.f32();
        self.0.copy(nursery.one(kind, rng), foot, turn, size);
        self.0.shows(first, Span::new(0.0, until));
    }

    #[cfg(test)]
    pub(crate) fn triangles(&self) -> usize {
        self.0.triangles()
    }

    /// Their mesh, if anything grows.
    pub(crate) fn mesh(self) -> Option<Mesh> {
        (!self.0.is_empty()).then(|| self.0.mesh())
    }
}
