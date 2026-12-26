//! The trees and the undergrowth of the forest. There are thousands of them around a rider, so each
//! kind grows a few times, and every tree of the forest is a copy of one of these.

use std::{collections::HashMap, f32::consts::TAU};

use benskin_sim::forest::{Tree, TreeKind};
use bevy::prelude::*;
use fastrand::Rng;

use super::{
    Detail,
    crown::{Cloud, Crown},
    palms,
    plant::{Paint, Plant},
    portrait::frame_of_wild,
    sheet::Cell,
    span::Span,
};

/// How many different trees of each kind there are.
const EDITIONS: u8 = 3;
/// How far a trunk reaches into the ground, in metres: the ground beside a path is uneven.
const FOOT: f32 = -0.4;

/// Every kind of tree in every edition.
pub(super) fn editions() -> impl Iterator<Item = (TreeKind, u8)> {
    TreeKind::ALL.into_iter().flat_map(|kind| (0..EDITIONS).map(move |it| (kind, it)))
}

/// One tree of an edition.
pub(super) fn wild(kind: TreeKind, edition: u8, detail: Detail) -> Plant {
    let mut plant = Plant::default();
    let mut rng = Rng::with_seed(31 + u64::from(edition));
    match kind {
        TreeKind::Giant => giant(&mut plant, detail, &mut rng),
        TreeKind::Tall => tall(&mut plant, detail, &mut rng),
        TreeKind::Umbrella => umbrella(&mut plant, detail, &mut rng),
        TreeKind::Palm => palms::palm(&mut plant, detail, &mut rng),
    }
    plant
}

fn edition_of(tree: &Tree) -> u8 {
    (tree.turn * 997.0) as u8 % EDITIONS
}

/// One tree of each edition, in each step of detail that a level shows.
pub(crate) struct Stand {
    trees: HashMap<(TreeKind, u8, Detail), Plant>,
}

impl Stand {
    /// `Detail::Far` has no trees: from there, their portraits show.
    pub(crate) fn grown(details: impl Iterator<Item = Detail>) -> Self {
        let details = details.filter(|it| *it != Detail::Far);
        let all = details.flat_map(|detail| editions().map(move |(kind, it)| (kind, it, detail)));
        Self { trees: all.map(|it| (it, wild(it.0, it.1, it.2))).collect() }
    }
}

/// What grows on one square of the forest.
#[derive(Default)]
pub(crate) struct Thicket(Plant);

impl Thicket {
    /// Puts a tree here, as it shows from these distances.
    pub(crate) fn tree(
        &mut self,
        tree: &Tree,
        foot: Vec3,
        stand: &Stand,
        (span, detail): (Span, Detail),
    ) {
        let kind = (tree.kind, edition_of(tree), detail);
        let Some(plant) = stand.trees.get(&kind) else { return };
        let first = self.0.corners();
        self.0.copy(plant, foot, Quat::from_rotation_y(tree.turn * TAU), tree.size);
        self.0.shows(first, span);
    }

    /// Puts the picture of a tree here.
    pub(crate) fn portrait(&mut self, tree: &Tree, foot: Vec3, span: Span) {
        let Some(frame) = frame_of_wild(tree.kind, edition_of(tree)) else { return };
        let first = self.0.corners();
        self.0.portrait(frame, foot, Quat::from_rotation_y(tree.turn * TAU), tree.size);
        self.0.shows(first, span);
    }

    /// High grass where light falls on the ground, and broad leaves where it does not.
    pub(crate) fn undergrowth(
        &mut self,
        foot: Vec3,
        (thick, light): (f32, f32),
        (span, detail): (Span, Detail),
        rng: &mut Rng,
    ) {
        let start = self.0.corners();
        let is_far = detail == Detail::Far;
        // From far, one picture stands for several.
        let (wider, pictures): (f32, u8) = match detail {
            Detail::Best => (1.0, 3),
            Detail::Good => (1.0, 2),
            Detail::Some => (1.7, 2),
            Detail::Far => (2.3, 1),
        };
        let kind = rng.f32();
        let (cell, high, color) = if rng.f32() < light {
            // It gets higher step by step, so that nobody rides between two walls.
            let high = (0.45 + 1.25 * thick * light.max(0.5)) * (0.7 + 0.5 * rng.f32());
            let dry = Vec3::new(1.0 + 0.35 * rng.f32() * rng.f32(), 1.0, 0.85);
            (if kind < 0.35 { Cell::Ears } else { Cell::Grass }, high, dry)
        } else {
            let high = 0.5 + 0.9 * rng.f32() * thick;
            let cell = match kind {
                ..0.3 => Cell::Heart,
                0.3..0.5 => Cell::Feather,
                0.5..0.7 => Cell::Round,
                _ => Cell::Small,
            };
            (cell, high, Vec3::new(0.72, 0.8, 0.66))
        };
        let high = high * if is_far { 1.15 } else { 1.0 };
        let paint = Paint { cell, color: color * (0.8 + 0.35 * rng.f32()) };
        let is_grass = matches!(cell, Cell::Ears | Cell::Grass);
        let (first, around) = (rng.f32() * TAU, f32::from(pictures));
        for picture in 0..pictures {
            let turn = Vec2::from_angle(first + f32::from(picture) / around * TAU / 2.0);
            let aside = Vec3::new(turn.x, 0.0, turn.y);
            let over = Vec3::new(-turn.y, 0.0, turn.x) * (rng.f32() - 0.5);
            let tip = foot + Vec3::Y * high + over * high * if is_grass { 0.35 } else { 0.9 };
            let low = foot - Vec3::Y * 0.05;
            self.0.broad_twig((low, tip), aside * wider, [Vec3::Y; 2], paint, [0.45, 1.05], rng);
        }
        self.0.shows(start, span);
    }

    /// A young tree, higher than a rider. Many of them close the view into the deep forest.
    pub(crate) fn sapling(&mut self, foot: Vec3, (span, detail): (Span, Detail), rng: &mut Rng) {
        let start = self.0.corners();
        let high = 2.6 + 2.8 * rng.f32();
        let cell = [Cell::Small, Cell::Long, Cell::Small, Cell::Hand][rng.usize(0..4)];
        let color = Vec3::new(0.62, 0.74, 0.56) * (0.75 + 0.35 * rng.f32());
        let first = rng.f32() * TAU;
        // The number of pictures comes last, so that the same tree stands there from any distance.
        let (pictures, wide) = if detail == Detail::Far { (1u8, 1.5) } else { (3, 1.1) };
        for picture in 0..pictures {
            let turn = Vec2::from_angle(first + f32::from(picture) * TAU / 6.0);
            let aside = Vec3::new(turn.x, 0.0, turn.y);
            let over = Vec3::new(-turn.y, 0.0, turn.x) * (rng.f32() - 0.5) * 0.4 * high;
            let ends = (foot - Vec3::Y * 0.1, foot + Vec3::Y * high + over);
            let paint = Paint { cell, color };
            self.0.broad_twig(ends, aside * wide, [Vec3::Y; 2], paint, [0.35, 1.0], rng);
        }
        self.0.shows(start, span);
    }

    pub(crate) fn mesh(self) -> Option<Mesh> {
        (!self.0.is_empty()).then(|| self.0.mesh())
    }

    #[cfg(test)]
    pub(crate) fn triangles(&self) -> usize {
        self.0.triangles()
    }
}

/// A trunk that hardly bends, with a wide foot.
fn trunk(high: f32, radius: f32, foot: f32, rng: &mut Rng) -> Vec<(Vec3, f32)> {
    let steps = (high / 2.6).ceil() as u8;
    let mut lean = || (rng.f32() - 0.5) * 0.3;
    let mut path = vec![(Vec3::Y * FOOT, radius * foot), (Vec3::Y * 0.5, radius * 1.18)];
    path.extend((1..=steps).map(|step| {
        let along = f32::from(step) / f32::from(steps);
        let at = Vec3::new(lean(), 0.5 + (high - 0.5) * along, lean());
        (at, radius * (1.05 - 0.45 * along))
    }));
    path
}

/// Parts of a crown around the top of a trunk.
fn clouds(count: u8, out: f32, up: f32, half: Vec3, rng: &mut Rng) -> Vec<Cloud> {
    let first = rng.f32() * TAU;
    let ring = (0..count).map(|number| {
        let turn = first + f32::from(number) * TAU / f32::from(count);
        let out = Vec2::from_angle(turn) * out * (0.8 + 0.4 * rng.f32());
        let at = Vec3::new(out.x, up + (rng.f32() - 0.5) * 1.6, out.y);
        (at, half * (0.85 + 0.3 * rng.f32()))
    });
    ring.collect()
}

/// It stands above all others. Its roots leave the trunk high above the ground.
fn giant(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let high = 19.0;
    let bark = Paint { cell: Cell::PaleBark, color: Vec3::new(0.74, 0.7, 0.66) };
    let trunk = trunk(high, 0.5, 1.5, rng);
    let mut crown = clouds(5, 3.2, high + 0.6, Vec3::new(2.6, 1.3, 2.6), rng);
    crown.push((Vec3::Y * (high + 2.4), Vec3::new(2.8, 1.4, 2.8)));
    if detail != Detail::Far {
        for root in 0..5u8 {
            let turn = Vec2::from_angle((f32::from(root) + 0.6 * rng.f32()) / 5.0 * TAU);
            let out = Vec3::new(turn.x, 0.0, turn.y);
            let path = [
                (out * 1.45 + Vec3::Y * FOOT, 0.16),
                (out * 0.85 + Vec3::Y * 0.55, 0.15),
                (out * 0.4 + Vec3::Y * 2.0, 0.13),
            ];
            plant.stem(&path, 5, bark);
        }
    }
    Crown {
        trunk: &trunk,
        bark,
        branches_from: trunk.len() - 2,
        clouds: &crown,
        leaves: Paint { cell: Cell::Small, color: Vec3::new(0.86, 0.95, 0.78) },
        flowers: None,
        twig: 1.7,
        thick: 0.42,
        hangs: 0.1,
    }
    .grow(plant, detail, rng);
}

/// A straight trunk with leaves only at its top, where the light is.
fn tall(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let high = 9.5 + 3.5 * rng.f32();
    let trunk = trunk(high, 0.21, 1.5, rng);
    let mut crown = clouds(4, 1.7, high, Vec3::new(1.75, 1.15, 1.75), rng);
    crown.push((Vec3::Y * (high + 1.4), Vec3::new(1.7, 1.2, 1.7)));
    let cell = if rng.bool() { Cell::Long } else { Cell::Small };
    Crown {
        trunk: &trunk,
        bark: Paint { cell: Cell::Bark, color: Vec3::new(0.95, 0.92, 0.86) },
        branches_from: trunk.len() - 2,
        clouds: &crown,
        leaves: Paint { cell, color: Vec3::new(0.8, 0.92, 0.74) },
        flowers: None,
        twig: 1.35,
        thick: 0.62,
        hangs: 0.15,
    }
    .grow(plant, detail, rng);
}

/// It stands on roots like stilts, and its leaves are as large as an umbrella.
fn umbrella(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let high = 7.0 + 2.0 * rng.f32();
    let bark = Paint { cell: Cell::PaleBark, color: Vec3::new(0.88, 0.86, 0.8) };
    let trunk = trunk(high, 0.13, 1.1, rng);
    if detail != Detail::Far {
        for root in 0..6u8 {
            let turn = Vec2::from_angle((f32::from(root) + 0.5 * rng.f32()) / 6.0 * TAU);
            let out = Vec3::new(turn.x, 0.0, turn.y);
            let path = [
                (out * 0.75 + Vec3::Y * FOOT, 0.045),
                (out * 0.42 + Vec3::Y * 0.6, 0.05),
                (Vec3::Y * 1.25, 0.06),
            ];
            plant.stem(&path, 4, bark);
        }
    }
    let mut crown = clouds(6, 1.9, high + 0.3, Vec3::new(1.05, 0.35, 1.05), rng);
    crown.push((Vec3::Y * (high + 0.9), Vec3::new(1.1, 0.4, 1.1)));
    Crown {
        trunk: &trunk,
        bark,
        branches_from: trunk.len() - 2,
        clouds: &crown,
        leaves: Paint { cell: Cell::Hand, color: Vec3::new(0.95, 1.05, 0.82) },
        flowers: None,
        twig: 1.15,
        thick: 1.1,
        hangs: 0.2,
    }
    .grow(plant, detail, rng);
}
