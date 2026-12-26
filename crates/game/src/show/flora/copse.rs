//! The trees and bushes of the groves. There are hundreds of them around a rider, so each kind grows
//! once for each step of detail, and every tree of a grove is a turned copy of one of these.

use std::{collections::HashMap, f32::consts::TAU};

use benskin_sim::{grove, map::ObjectKind, quality::Level};
use bevy::prelude::*;
use fastrand::Rng;

use super::{
    Detail, grown,
    plant::{Paint, Plant},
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
    /// A few flat pictures that cross each other.
    Afar,
    /// One flat picture that looks at the middle of the plants. Only for a tree so far away that it
    /// makes no difference where near the middle the camera is.
    Flat,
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
            let plant = match seen {
                Seen::Near(detail) => grown(look, detail),
                Seen::Afar => Some(from_afar(look, false)),
                Seen::Flat => Some(from_afar(look, true)),
            };
            Some(((look, seen), plant?))
        };
        Self { level, plants: plants.filter_map(grow).collect() }
    }
}

/// Plants that are one mesh.
#[derive(Default)]
pub(crate) struct Copse(Plant);

impl Copse {
    pub(crate) fn add(
        &mut self,
        plant: &grove::Plant,
        foot: Vec3,
        (span, seen): (Span, Seen),
        from: &Nursery,
    ) {
        let look = look_of(plant, from.level);
        let Some(grown) = look.and_then(|look| from.plants.get(&(look, seen))) else { return };
        let turn = match seen {
            Seen::Flat => foot.x.atan2(foot.z),
            Seen::Near(_) | Seen::Afar => plant.turn * TAU,
        };
        let turn = Quat::from_rotation_y(turn);
        let first = self.0.corners();
        self.0.copy(grown, foot + Vec3::Y * FOOT, turn, plant.size);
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
                    first + (f32::from(picture) + 0.5 * rng.f32()) * TAU / f32::from(pictures);
                let (sin, cos) = turn.sin_cos();
                let (out, aside) = (Vec3::new(cos, 0.0, sin), Vec3::new(-sin, 0.0, cos));
                // Every third one stands nearly upright and fills the middle.
                let leans = if picture % 3 == 2 { 0.15 } else { 0.4 + 0.35 * rng.f32() };
                // Ears hang over less, or they would lie in the grass.
                let leans = if cell == Cell::Ears { leans * 0.6 } else { leans };
                let long = high * (0.85 + 0.3 * rng.f32());
                let place = |up: f32, away: f32| foot + (Vec3::Y * up + out * away * leans) * long;
                let foot = foot - Vec3::Y * SINKS + out * 0.04;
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
    #[cfg(test)]
    pub(crate) fn bytes(&self) -> usize {
        // Place, normal, colour, picture and wind of each corner, then the triangles.
        self.0.corners() * 56 + self.triangles() * 12
    }

    /// The corners of its triangles.
    #[cfg(test)]
    pub(crate) fn corners(&self) -> Vec<Vec3> {
        self.0.faces().into_iter().flatten().collect()
    }

    /// Its mesh, if anything grows.
    pub(crate) fn mesh(self) -> Option<Mesh> {
        (!self.0.is_empty()).then(|| self.0.mesh())
    }
}

/// A tree of which only the outline and the colour are left. A flat one stands across the way from the
/// middle of the plants, along `x`.
fn from_afar(look: Look, is_flat: bool) -> Plant {
    let mut plant = Plant::default();
    let mut rng = Rng::with_seed(5);
    let leaves =
        |cell, [red, green, blue]: [f32; 3]| Paint { cell, color: Vec3::new(red, green, blue) };
    // Its leaves, their lowest and highest place, and how wide the crown is.
    let (paint, [low, high, wide]) = match look {
        Look::Tree(Tree::Mango) => (leaves(Cell::Long, [0.8, 0.9, 0.8]), [1.3, 5.6, 5.8]),
        Look::Tree(Tree::Almond) => (leaves(Cell::Round, [1.0, 1.05, 0.9]), [1.7, 6.8, 4.8]),
        Look::Tree(Tree::Flamboyant) => (leaves(Cell::Blossom, [1.3, 0.95, 0.85]), [2.4, 5.0, 7.4]),
        Look::Tree(Tree::Eucalyptus) => (leaves(Cell::Narrow, [0.95, 1.05, 1.1]), [3.8, 9.4, 3.4]),
        Look::Tree(Tree::Papaya) => (leaves(Cell::Hand, [1.0, 1.1, 0.9]), [2.2, 3.9, 2.4]),
        Look::Object(ObjectKind::SmallTree) => {
            (leaves(Cell::Small, [1.0, 1.05, 0.85]), [1.6, 3.9, 2.4])
        }
        Look::Object(ObjectKind::Palm) | Look::Tree(Tree::Coconut) => {
            (leaves(Cell::Palm, [0.95, 1.05, 0.85]), [4.2, 5.4, 2.6])
        }
        Look::Object(ObjectKind::BananaPlant) | Look::Tree(Tree::Raffia | Tree::Bamboo) => {
            (leaves(Cell::Banana, [0.95, 1.05, 0.85]), [0.3, 2.9, 1.7])
        }
        Look::Object(ObjectKind::Bush) | Look::Tree(Tree::Cocoyam) => {
            (leaves(Cell::Small, [0.95, 1.0, 0.82]), [0.0, 1.1, 1.8])
        }
        _ => (leaves(Cell::Small, [0.88, 0.94, 0.8]), [1.6, 6.2, 5.2]),
    };
    let is_open = matches!(paint.cell, Cell::Palm | Cell::Banana);
    if low > 1.0 {
        let bark = leaves(Cell::Bark, [0.8, 0.75, 0.7]);
        let path = [(Vec3::Y * -0.1, 0.14), (Vec3::Y * f32::midpoint(low, high), 0.1)];
        if is_flat {
            let trunk = (path[0].0, path[1].0);
            let wide = 0.24 / (trunk.1.y - trunk.0.y) * Cell::Bark.height();
            plant.broad_twig(trunk, Vec3::X * wide, [Vec3::Y; 2], bark, [0.7, 0.8], &mut rng);
        } else {
            plant.stem(&path, 2, bark);
        }
    }
    if is_open {
        let is_high = low > 1.0;
        let foot = Vec3::Y * if is_high { high - 0.5 } else { low };
        let rise = if is_high { 0.3 } else { high - low };
        // The leaves of a flat one lie in its picture: two on each side, one over the other.
        let ways = if is_flat { 4 } else { 5u8 };
        for leaf in 0..ways {
            let (out, up) = if is_flat {
                let side = if leaf % 2 == 0 { 1.0 } else { -1.0 };
                (Vec3::X * side, if leaf < 2 { 0.0 } else { wide * 0.4 })
            } else {
                let turn = Vec2::from_angle(f32::from(leaf) * TAU / f32::from(ways));
                (Vec3::new(turn.x, 0.0, turn.y), 0.0)
            };
            let tip = foot + out * wide * 0.9 + Vec3::Y * (rise + up);
            let aside = if is_flat { Vec3::Y } else { out.cross(Vec3::Y) };
            let normals = [Vec3::Y + out * 0.4; 2];
            plant.twig((foot, tip), aside, normals, paint, [0.6, 1.0], &mut rng);
        }
        return plant;
    }
    for picture in 0..if is_flat { 1 } else { 3u8 } {
        let turn = Vec2::from_angle(f32::from(picture) * TAU / 6.0);
        let aside = Vec3::new(turn.x, 0.0, turn.y);
        // The picture leaves its edges empty.
        let (foot, tip) = (Vec3::Y * (low - 0.3), Vec3::Y * (high + 0.3));
        let share = 1.12 * wide / (tip.y - foot.y) * paint.cell.height();
        plant.broad_twig(
            (foot, tip),
            aside * share,
            [Vec3::Y * 0.5 + aside.cross(Vec3::Y) * 0.3, Vec3::Y],
            paint,
            [0.5, 0.95],
            &mut rng,
        );
    }
    plant
}
