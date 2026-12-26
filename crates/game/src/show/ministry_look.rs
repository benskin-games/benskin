//! What the large buildings of the ministries look like: their files, whose texture shows worn
//! concrete and rain streaks, and the boxes that stand in for them from far.

use benskin_sim::{map::BuildingKind, quality::Level};
use bevy::prelude::*;

use crate::town_look::Reach;

/// Where each of the carved poles stands, and how high it reaches.
const POLES: [(Vec2, f32); 3] =
    [(Vec2::new(-1.0, 0.6), 8.6), (Vec2::new(1.0, 0.6), 7.0), (Vec2::new(0.0, -1.15), 10.0)];

/// The files of its model: the whole one, and a light copy that shows the same texture. `None` for
/// a building of another kind.
pub(crate) fn models(kind: BuildingKind, edition: u8) -> Option<[&'static str; 2]> {
    Some(match (kind, edition) {
        (BuildingKind::MinistryTower, _) => {
            ["building-ministry-tower", "building-ministry-tower-light"]
        }
        (BuildingKind::MinistrySlab, 0) => {
            ["building-ministry-slab", "building-ministry-slab-light"]
        }
        (BuildingKind::MinistrySlab, _) => {
            ["building-ministry-slab-2", "building-ministry-slab-2-light"]
        }
        (BuildingKind::MinistryOffice, 0) => {
            ["building-ministry-office", "building-ministry-office-light"]
        }
        (BuildingKind::MinistryOffice, _) => {
            ["building-ministry-office-2", "building-ministry-office-2-light"]
        }
        (BuildingKind::CouncilHall, _) => ["building-council-hall", "building-council-hall-light"],
        (BuildingKind::CarvedPoles, _) => ["building-carved-poles", "building-carved-poles-light"],
        _ => return None,
    })
}

/// How far in front of the middle of its ground the middle of its model stands, in metres: the
/// fronts of both long ministries are at the same distance from the road.
pub(crate) fn ahead(kind: BuildingKind, edition: u8) -> f32 {
    if (kind, edition) == (BuildingKind::MinistrySlab, 1) { 1.7 } else { 0.0 }
}

/// Each light copy has up to 3,000 triangles, so a light level shows it until its windows are a few
/// pixels wide, and never shows the whole model.
pub(crate) fn reach(level: Level) -> Reach {
    match level {
        Level::Least => Reach { whole: 0.1, middle: 70.0 },
        Level::Light => Reach { whole: 0.2, middle: 76.0 },
        Level::Medium => Reach { whole: 45.0, middle: 220.0 },
        Level::Strong => Reach { whole: 90.0, middle: 440.0 },
        Level::Full => Reach { whole: 160.0, middle: 880.0 },
    }
}

/// The most triangles that its light copy takes, and its boxes.
pub(crate) const MOST_FROM_AFAR: [usize; 2] = [3_000, 170];

/// Its largest walls, with a layer of glass for each floor. They lie behind the windows of the model,
/// for both show at once near the edge of a part of the map.
pub(crate) fn frame(kind: BuildingKind, edition: u8) -> Vec<(Vec3, Vec3, Option<Color>)> {
    const CONCRETE: Color = Color::srgb_u8(0x9c, 0x94, 0x86);
    const PALE: Color = Color::srgb_u8(0xa2, 0x9e, 0x94);
    const CREAM: Color = Color::srgb_u8(0x93, 0x91, 0x78);
    const OCHRE: Color = Color::srgb_u8(0x93, 0x77, 0x5b);
    const CLAY: Color = Color::srgb_u8(0x94, 0x5c, 0x3f);
    const GLASS: Color = Color::srgb_u8(0x55, 0x60, 0x6c);
    const SHADE: Color = Color::srgb_u8(0x5c, 0x58, 0x4c);
    const IRON: Color = Color::srgb_u8(0x82, 0x87, 0x87);
    const WOOD: Color = Color::srgb_u8(0x80, 0x60, 0x46);
    const LEAVES: Color = Color::srgb_u8(0x5a, 0x60, 0x38);
    // Half its width, from its back to its front, and from its lowest to its highest point.
    let part = |half: f32, (back, front): (f32, f32), (low, high): (f32, f32), color| {
        let middle = Vec3::new(0.0, low.midpoint(high), back.midpoint(front));
        (middle, Vec3::new(2.0 * half, high - low, front - back), Some(color))
    };
    // This many floors from `first` up, each `high`: a layer of wall under a layer of glass.
    let floors = |half: f32, deep: (f32, f32), (first, high): (f32, f32), number: u8, wall| {
        (0..number).flat_map(move |floor| {
            let low = first + high * f32::from(floor);
            let sill = low + 0.4 * high;
            [part(half, deep, (low, sill), wall), part(half, deep, (sill, low + high), GLASS)]
        })
    };
    match (kind, edition) {
        (BuildingKind::MinistryTower, _) => {
            let mut all = vec![part(8.0, (-6.8, 6.8), (0.3, 4.5), GLASS)];
            all.extend(floors(6.4, (-5.2, 5.2), (4.5, 7.2), 6, OCHRE));
            all.push(part(3.3, (-2.5, 2.5), (47.7, 49.5), CONCRETE));
            all
        }
        (BuildingKind::MinistrySlab, 0) => {
            let mut all = vec![part(17.2, (-9.4, 3.2), (0.0, 1.9), CONCRETE)];
            all.extend(floors(16.4, (-8.4, 2.4), (2.2, 3.25), 5, CONCRETE));
            all
        }
        (BuildingKind::MinistrySlab, _) => {
            let mut all = vec![part(14.7, (-6.2, 2.0), (0.2, 4.2), GLASS)];
            all.extend(floors(14.7, (-6.7, 3.5), (4.3, 3.25), 5, PALE));
            all
        }
        (BuildingKind::MinistryOffice, 0) => {
            let mut all = vec![part(11.4, (-7.8, 0.9), (0.3, 3.7), GLASS)];
            all.extend(floors(12.1, (-8.2, 1.7), (4.0, 3.5), 2, CLAY));
            all
        }
        // It has arches all around, with deep shade behind them.
        (BuildingKind::MinistryOffice, _) => vec![
            part(12.2, (-9.4, 0.5), (0.3, 3.6), SHADE),
            part(12.2, (-9.4, 0.5), (3.6, 4.8), CREAM),
            part(12.2, (-9.4, 0.5), (4.8, 8.4), SHADE),
            part(10.0, (-6.5, -2.6), (9.2, 11.0), IRON),
        ],
        // It is round: two boxes make each layer.
        (BuildingKind::CouncilHall, _) => [
            (4.3, (0.8, 3.7), GLASS),
            (5.2, (4.7, 6.0), CONCRETE),
            (5.1, (6.2, 11.6), GLASS),
            (4.8, (11.6, 12.6), CLAY),
        ]
        .into_iter()
        .flat_map(|(wide, high, color)| {
            [(wide, 0.5 * wide), (0.5 * wide, wide)]
                .map(|(half, deep)| part(half, (-deep, deep), high, color))
        })
        .collect(),
        (BuildingKind::CarvedPoles, _) => {
            let mut all = vec![part(2.9, (-2.9, 2.9), (0.0, 0.3), LEAVES)];
            all.extend(POLES.map(|(at, high)| {
                (Vec3::new(at.x, high / 2.0, at.y), Vec3::new(0.3, high, 0.3), Some(WOOD))
            }));
            all
        }
        _ => Vec::new(),
    }
}
