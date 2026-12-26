//! The statues of the towns and the great trees: their files, which wear the pictures
//! `materials/statues` and `materials/great-trees`, and the boxes that stand in for them from far.

use benskin_sim::{map::BuildingKind, quality::Level};
use bevy::prelude::*;

use crate::town_look::{Look, Reach, Tree};

/// The files of its model: the whole one, and a light copy that shows the same picture. `None` for
/// a building of another kind.
pub(crate) fn models(kind: BuildingKind) -> Option<[&'static str; 2]> {
    Some(match kind {
        BuildingKind::FisherStatue => {
            ["building-statue-fisherman", "building-statue-fisherman-simple"]
        }
        BuildingKind::RailwayStatue => {
            ["building-statue-railway", "building-statue-railway-simple"]
        }
        BuildingKind::TraderStatue => {
            ["building-statue-market-mother", "building-statue-market-mother-simple"]
        }
        BuildingKind::RunnerStatue => ["building-statue-runner", "building-statue-runner-simple"],
        BuildingKind::OldBaobab => ["prop-tree-old-baobab", "prop-tree-old-baobab-simple"],
        BuildingKind::KapokTree => ["prop-tree-kapok-foot", "prop-tree-kapok-foot-simple"],
        BuildingKind::CocoaTree => ["prop-tree-cocoa", "prop-tree-cocoa-simple"],
        BuildingKind::BananaTree => ["prop-plant-banana", "prop-plant-banana-simple"],
        _ => return None,
    })
}

/// The crown that the game grows over the model of this look: the file of the kapok tree ends where
/// its branches start.
pub(crate) fn crown(look: Look) -> Option<Look> {
    matches!(look, Look::Building(BuildingKind::KapokTree, _)).then_some(Look::Tree(Tree::Kapok))
}

/// Few of them stand on a map, and boxes do not look like branches or arms. So their light copies,
/// with 3,000 triangles at most, show from further than those of a house.
pub(crate) fn reach(level: Level) -> Reach {
    match level {
        Level::Least => Reach { whole: 0.1, middle: 90.0 },
        Level::Light => Reach { whole: 0.2, middle: 110.0 },
        Level::Medium => Reach { whole: 30.0, middle: 440.0 },
        Level::Strong => Reach { whole: 70.0, middle: 880.0 },
        Level::Full => Reach { whole: 140.0, middle: 1_500.0 },
    }
}

/// The most triangles that its light copy takes, and its boxes.
pub(crate) const MOST_FROM_AFAR: [usize; 2] = [3_000, 72];

/// Up to four boxes that lie inside the model, because they are always there: their middles, their
/// sizes and their colours.
pub(crate) fn frame(kind: BuildingKind) -> Vec<(Vec3, Vec3, Option<Color>)> {
    const BRONZE: Color = Color::srgb_u8(0x4a, 0x52, 0x46);
    const STONE: Color = Color::srgb_u8(0x63, 0x55, 0x48);
    const BARK: Color = Color::srgb_u8(0x62, 0x5e, 0x57);
    const PALE_BARK: Color = Color::srgb_u8(0x70, 0x67, 0x5a);
    const WOOD: Color = Color::srgb_u8(0x57, 0x4a, 0x2c);
    let boxes: &[([f32; 3], [f32; 3], Color)] = match kind {
        BuildingKind::FisherStatue => &[
            ([-0.53, 0.4, 0.01], [2.3, 0.77, 2.39], STONE),
            ([-0.53, 0.22, -0.03], [3.56, 0.41, 1.4], STONE),
            ([-0.89, 1.12, 0.01], [1.04, 2.21, 1.13], BRONZE),
        ],
        BuildingKind::RailwayStatue => &[
            ([0.02, 0.22, 0.0], [1.96, 0.42, 1.56], STONE),
            ([0.02, 3.01, -0.19], [0.52, 1.36, 0.38], BRONZE),
            ([0.02, 3.55, -0.29], [0.68, 0.36, 0.22], BRONZE),
        ],
        BuildingKind::TraderStatue => &[
            ([0.0, 0.28, 0.01], [1.5, 0.52, 1.5], STONE),
            ([0.33, 2.08, -0.13], [0.28, 1.36, 0.26], BRONZE),
            ([0.42, 2.76, 0.01], [0.38, 1.43, 0.52], BRONZE),
            ([0.33, 4.75, -0.17], [0.62, 0.26, 0.3], BRONZE),
        ],
        BuildingKind::RunnerStatue => &[
            ([0.2, 0.43, 0.0], [2.5, 0.76, 1.0], STONE),
            ([-1.15, 1.1, 0.0], [0.86, 0.74, 0.6], STONE),
            ([0.01, 3.83, -0.08], [0.26, 0.42, 0.24], BRONZE),
        ],
        BuildingKind::OldBaobab => {
            &[([0.4, 2.7, -0.1], [2.8, 5.3, 2.8], BARK), ([0.4, 6.4, -0.1], [1.9, 2.2, 1.9], BARK)]
        }
        BuildingKind::KapokTree => &[
            ([-0.05, 2.76, -0.02], [1.3, 3.6, 0.9], PALE_BARK),
            ([-0.06, 4.32, 0.03], [0.8, 8.6, 1.16], PALE_BARK),
        ],
        BuildingKind::CocoaTree => &[([0.0, 0.73, 0.02], [0.16, 1.31, 0.11], WOOD)],
        BuildingKind::BananaTree => &[([-0.1, 1.45, 0.0], [0.07, 0.36, 0.09], WOOD)],
        _ => &[],
    };
    boxes.iter().map(|&(at, size, color)| (at.into(), size.into(), Some(color))).collect()
}
