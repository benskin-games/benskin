//! The trees and bushes of the groves. There are hundreds of them around a rider, so each kind grows
//! once for each step of detail, and every tree of a grove is a turned copy of one of these.

use std::{collections::HashMap, f32::consts::TAU};

use benskin_sim::{grove, map::ObjectKind, quality::Level};
use bevy::prelude::*;
use fastrand::Rng;

use super::{
    Detail, grown,
    plant::{Paint, Plant},
    portrait::frame,
    sheet::Cell,
    span::Span,
};
use crate::town_look::{Look, Tree};

/// How far a trunk reaches into the ground, in metres: the ground is uneven.
const FOOT: f32 = -0.06;
/// The same for a tuft of grass.
const SINKS: f32 = 0.05;
/// With so many pictures or more, those of a tuft also bend, which takes twice as many triangles.
const BENDS_FROM: u8 = 6;

/// How much of a plant shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Seen {
    /// Its stems and leaves.
    Near(Detail),
    /// A picture of it, which turns to the camera. It has a material of its own.
    Portrait,
}

/// What grows wild, and how often. Trees that people plant in rows, or for their flowers, are rare.
fn wild(kind: ObjectKind) -> &'static [(Look, u8)] {
    use ObjectKind::{BananaPlant, Bush, LargeTree, Palm, SmallTree};
    match kind {
        LargeTree => &[
            (Look::Object(LargeTree), 8),
            (Look::Tree(Tree::Mango), 8),
            (Look::Tree(Tree::Almond), 3),
            (Look::Tree(Tree::Flamboyant), 1),
        ],
        SmallTree => &[
            (Look::Object(SmallTree), 6),
            (Look::Tree(Tree::Eucalyptus), 2),
            (Look::Tree(Tree::Papaya), 1),
        ],
        Palm => &[(Look::Object(Palm), 5), (Look::Tree(Tree::Coconut), 2)],
        BananaPlant => &[
            (Look::Object(BananaPlant), 6),
            (Look::Tree(Tree::Raffia), 2),
            (Look::Tree(Tree::Bamboo), 1),
        ],
        Bush => &[(Look::Object(Bush), 6), (Look::Tree(Tree::Cocoyam), 1)],
        _ => &[],
    }
}

/// The look of this plant. It always stays the same.
fn look_of(plant: &grove::Plant, level: Level) -> Option<Look> {
    let looks = wild(plant.kind);
    let all: u8 = looks.iter().map(|it| it.1).sum();
    let mut number = ((plant.turn * 911.0).fract() * f32::from(all)) as u8;
    let look = looks.iter().find(|(_, share)| {
        let is_it = number < *share;
        number = number.saturating_sub(*share);
        is_it
    });
    Some(look?.0.on(level))
}

/// One plant of each look, as it shows from each distance.
pub(crate) struct Nursery {
    level: Level,
    plants: HashMap<(Look, Seen), Plant>,
}

impl Nursery {
    pub(crate) fn of(level: Level, all: impl Iterator<Item = Seen> + Clone) -> Self {
        use ObjectKind::{BananaPlant, Bush, LargeTree, Palm, SmallTree};
        let kinds = [LargeTree, SmallTree, Palm, BananaPlant, Bush];
        let looks = kinds.into_iter().flat_map(wild).map(|(look, _)| look.on(level));
        let plants = looks.flat_map(|look| all.clone().map(move |seen| (look, seen)));
        let grow = |(look, seen): (Look, Seen)| {
            let Seen::Near(detail) = seen else { return None };
            Some(((look, seen), grown(look, detail)?))
        };
        Self { level, plants: plants.filter_map(grow).collect() }
    }
}

/// Plants that are one mesh. For each of them: how far it stands from the middle of the mesh, and its
/// first triangle.
#[derive(Default)]
pub(crate) struct Copse(Plant, Vec<(f32, usize)>);

impl Copse {
    pub(crate) fn add(
        &mut self,
        plant: &grove::Plant,
        foot: Vec3,
        (span, seen): (Span, Seen),
        from: &Nursery,
    ) {
        let Some(look) = look_of(plant, from.level) else { return };
        let turn = Quat::from_rotation_y(plant.turn * TAU);
        self.1.push((foot.xz().length(), self.0.triangles()));
        let (first, foot) = (self.0.corners(), foot + Vec3::Y * FOOT);
        if seen == Seen::Portrait {
            let Some(frame) = frame(look) else { return };
            self.0.portrait(frame, foot, turn, plant.size);
        } else if let Some(grown) = from.plants.get(&(look, seen)) {
            self.0.copy(grown, foot, turn, plant.size);
        }
        self.0.shows(first, span);
    }

    pub(crate) fn triangles(&self) -> usize {
        self.0.triangles()
    }

    /// A tuft of high grass: its height, how many times as wide as usual it is, and its pictures.
    /// Several pictures open outwards from its foot to all sides, like a cone, so that it is as full
    /// from above.
    pub(crate) fn grass(
        &mut self,
        (foot, high): (Vec3, f32),
        (wide, pictures): (f32, u8),
        span: Span,
        seed: u64,
    ) {
        self.1.push((foot.xz().length(), self.0.triangles()));
        let start = self.0.corners();
        let mut rng = Rng::with_seed(seed);
        let cell = if rng.f32() < 0.4 { Cell::Ears } else { Cell::Grass };
        let high = high * (0.7 + 0.45 * rng.f32());
        // The sun dries some of it.
        let dry = Vec3::new(1.0 + 0.4 * rng.f32() * rng.f32(), 1.0, 0.8);
        let paint = Paint { cell, color: dry * (0.75 + 0.35 * rng.f32()) };
        let first = rng.f32() * TAU;
        if pictures == 1 {
            let turn = Vec2::from_angle(first);
            let aside = Vec3::new(turn.x, 0.0, turn.y);
            let over = Vec3::new(-turn.y, 0.0, turn.x) * (rng.f32() - 0.5) * 0.35;
            let path = (foot - Vec3::Y * SINKS, foot + (Vec3::Y + over) * high);
            self.0.broad_twig(path, aside * wide, [Vec3::Y; 2], paint, [0.45, 1.05], &mut rng);
        } else {
            for picture in 0..pictures {
                let turn =
                    first + (f32::from(picture) + 0.7 * rng.f32()) * TAU / f32::from(pictures);
                let (sin, cos) = turn.sin_cos();
                let (out, aside) = (Vec3::new(cos, 0.0, sin), Vec3::new(-sin, 0.0, cos));
                // Every third one stands nearly upright and fills the middle.
                let leans = if picture % 3 == 2 { 0.15 } else { 0.4 + 0.35 * rng.f32() };
                // Ears hang over less, or they would lie in the grass.
                let leans = if cell == Cell::Ears { leans * 0.6 } else { leans };
                let long = high * (0.85 + 0.3 * rng.f32());
                let place = |up: f32, away: f32| foot + (Vec3::Y * up + out * away * leans) * long;
                // Each has a foot of its own, or all of them would cross in one point.
                let away = out * 0.08 * rng.f32() + aside * 0.16 * (rng.f32() - 0.5);
                let foot = foot - Vec3::Y * SINKS + away * wide;
                let tip = place(1.0 - 0.25 * leans, 1.0);
                if pictures < BENDS_FROM {
                    self.0.fan(&[foot, tip], aside * wide, paint, &mut rng);
                } else {
                    self.0.fan(&[foot, place(0.53, 0.4), tip], aside * wide, paint, &mut rng);
                }
            }
        }
        self.0.shows(start, span);
    }

    /// What its mesh takes, in bytes.
    pub(crate) fn bytes(&self) -> usize {
        // Place, normal, colour, picture and wind of each corner, then the triangles.
        self.0.corners() * 56 + self.triangles() * 12
    }

    /// The corners of its triangles.
    #[cfg(test)]
    pub(crate) fn corners(&self) -> Vec<Vec3> {
        self.0.faces().into_iter().flatten().collect()
    }

    /// Its mesh, if anything grows. The plants near its middle, where the camera is, come first: the
    /// graphics chip paints nothing that lies behind what is already there.
    pub(crate) fn mesh(mut self) -> Option<Mesh> {
        self.0.reorder(&self.1);
        (!self.0.is_empty()).then(|| self.0.mesh())
    }
}
