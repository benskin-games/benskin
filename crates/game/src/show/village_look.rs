//! What the houses of the forest village look like: their files, whose texture shows cracked earth and
//! raffia, and the boxes that stand in for them from far.

use benskin_sim::{map::BuildingKind, quality::Level};
use bevy::prelude::*;

use crate::town_look::{Look, Reach};

/// The files of its model: the whole one, and a light copy that shows the same texture. `None` for
/// a building of another kind.
pub(crate) fn models(kind: BuildingKind, edition: u8) -> Option<[&'static str; 2]> {
    Some(match (kind, edition) {
        (BuildingKind::EarthHouse, 0) => ["building-forest-house", "building-forest-house-light"],
        (BuildingKind::EarthHouse, _) => {
            ["building-forest-house-2", "building-forest-house-2-light"]
        }
        (BuildingKind::OpenHut, _) => ["building-abaa", "building-abaa-light"],
        _ => return None,
    })
}

/// Up to nine houses stand around a yard, and each light copy has 3,000 triangles. So a light level
/// shows it only for the nearest ones.
pub(crate) fn reach(level: Level) -> Reach {
    match level {
        Level::Least => Reach { whole: 0.1, middle: 45.0 },
        Level::Light => Reach { whole: 0.2, middle: 60.0 },
        Level::Medium => Reach { whole: 40.0, middle: 140.0 },
        Level::Strong => Reach { whole: 80.0, middle: 300.0 },
        Level::Full => Reach { whole: 140.0, middle: 600.0 },
    }
}

/// The most triangles that its light copy takes, and its boxes.
pub(crate) const MOST_FROM_AFAR: [usize; 2] = [3_000, 100];

/// Its walls or its posts, under a roof in steps. Those of a house lie inside the model, for both show
/// at once up close. Those of the open hut only show when its files are missing: see
/// [`Look::shows_from_afar`].
pub(crate) fn frame(look: Look) -> Vec<(Vec3, Vec3, Option<Color>)> {
    const EARTH: Color = Color::srgb_u8(0x8a, 0x55, 0x3b);
    const RAFFIA: Color = Color::srgb_u8(0x7d, 0x6a, 0x4a);
    const WOOD: Color = Color::srgb_u8(0x74, 0x5c, 0x44);
    // Where its middle is, half its sides, and from its lowest to its highest point.
    let part = |at: Vec2, half: Vec2, (low, high): (f32, f32), color| {
        let middle = Vec3::new(at.x, low.midpoint(high), at.y);
        (middle, Vec3::new(2.0 * half.x, high - low, 2.0 * half.y), Some(color))
    };
    match look {
        Look::Building(BuildingKind::EarthHouse, edition) => {
            let half = if edition == 0 { Vec2::new(3.1, 2.0) } else { Vec2::new(3.3, 1.8) };
            // Each step ends under the slope of the roof.
            let steps = [((2.1, 2.5), 1.39), ((2.5, 2.9), 0.83), ((2.9, 3.3), 0.28)];
            let roof =
                steps.map(|(high, deep)| part(Vec2::ZERO, Vec2::new(half.x, deep), high, RAFFIA));
            let mut all = vec![part(Vec2::ZERO, half, (0.0, 2.1), EARTH)];
            all.extend(roof);
            all
        }
        Look::Building(BuildingKind::OpenHut, _) => {
            let sides = [-1.0, 1.0];
            let posts = sides.into_iter().flat_map(|x| {
                sides
                    .map(|z| part(Vec2::new(3.1 * x, 2.1 * z), Vec2::splat(0.05), (0.0, 1.7), WOOD))
            });
            let roof = [((1.7, 2.3), 1.4), ((2.3, 2.9), 0.5)]
                .map(|(high, deep)| part(Vec2::ZERO, Vec2::new(3.4, deep), high, RAFFIA));
            posts.chain(roof).collect()
        }
        _ => Vec::new(),
    }
}
