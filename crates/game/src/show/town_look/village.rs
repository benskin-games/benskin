//! What the things of a fishing village look like: their files, which all wear the picture
//! `fishing-village` without holding it, and the boxes that stand in for them from far.

use benskin_sim::{clutter::Clutter, map::BuildingKind, quality::Level};
use bevy::prelude::*;

use super::{Look, Reach};

const BOARDS: Color = Color::srgb_u8(0x60, 0x5b, 0x53);
const SHEETS: Color = Color::srgb_u8(0x66, 0x5b, 0x53);
const PLASTER: Color = Color::srgb_u8(0x80, 0x78, 0x6a);
const BLUE: Color = Color::srgb_u8(0x47, 0x56, 0x5d);
const TABLES: Color = Color::srgb_u8(0x74, 0x6a, 0x60);
const SMOKED: Color = Color::srgb_u8(0x5f, 0x4f, 0x40);
const TOWER: Color = Color::srgb_u8(0xcf, 0xc2, 0xa9);
const LAMP_ROOM: Color = Color::srgb_u8(0xa8, 0x4c, 0x40);
const TAR: Color = Color::srgb_u8(0x5a, 0x55, 0x48);
const PAINTED: Color = Color::srgb_u8(0x8a, 0x82, 0x70);
const NETS: Color = Color::srgb_u8(0x4d, 0x5b, 0x4b);

/// The files of its model, if it belongs to the village: the whole one and its light copy.
pub(super) fn models(look: Look) -> Option<[&'static str; 2]> {
    Some(match look {
        Look::Building(BuildingKind::BoardHouse, _) => {
            ["building-fisher-house", "building-fisher-house-simple"]
        }
        Look::Building(BuildingKind::BlockHouse, _) => {
            ["building-fisher-house-2", "building-fisher-house-2-simple"]
        }
        Look::Building(BuildingKind::FishersBar, _) => {
            ["building-beach-bar", "building-beach-bar-simple"]
        }
        Look::Building(BuildingKind::FishShelter, _) => {
            ["building-fish-shelter", "building-fish-shelter-simple"]
        }
        Look::Building(BuildingKind::Smokehouse, _) => {
            ["building-smokehouse", "building-smokehouse-simple"]
        }
        Look::Building(BuildingKind::Lighthouse, _) => {
            ["building-lighthouse", "building-lighthouse-simple"]
        }
        Look::Beside(Clutter::Nets) => ["prop-net-heap", "prop-net-heap-simple"],
        Look::Beside(Clutter::Boat) => ["prop-fishing-boat", "prop-fishing-boat-simple"],
        Look::Beside(Clutter::BlueBoat) => ["prop-fishing-boat-2", "prop-fishing-boat-2-simple"],
        Look::Beside(Clutter::OldBoat) => {
            ["prop-fishing-boat-upturned", "prop-fishing-boat-upturned-simple"]
        }
        _ => return None,
    })
}

/// Whether its far look shows by itself and not in the mesh of its part of the map. That mesh is
/// always there, and in something open or low a rider would see it.
pub(super) fn stands_alone(look: Look) -> bool {
    use BuildingKind::{FishShelter, Smokehouse};
    match look {
        Look::Building(FishShelter | Smokehouse, _) => true,
        Look::Beside(kind) => kind.is_boat(),
        _ => false,
    }
}

/// The most triangles that its light copy takes, and its boxes.
pub(super) fn most_from_afar(look: Look) -> [usize; 2] {
    match look {
        Look::Building(BuildingKind::BoardHouse, _) => [2_100, 36],
        Look::Building(BuildingKind::FishShelter, _) => [1_900, 96],
        Look::Building(BuildingKind::Smokehouse, _) => [900, 96],
        Look::Building(BuildingKind::Lighthouse, _) => [1_000, 60],
        Look::Building(..) => [1_600, 36],
        _ => [1_000, 36],
    }
}

/// From how far each of its looks shows. The light copy wears the same picture, so a light level
/// never needs more.
pub(super) fn reach(look: Look, level: Level) -> Reach {
    let [whole, middle] = match (look, level) {
        (Look::Beside(Clutter::Nets), Level::Least) => [0.1, 25.0],
        (Look::Beside(Clutter::Nets), Level::Light) => [0.2, 35.0],
        (Look::Beside(Clutter::Nets), Level::Medium) => [15.0, 70.0],
        (Look::Beside(Clutter::Nets), Level::Strong) => [30.0, 90.0],
        (Look::Beside(Clutter::Nets), Level::Full) => [60.0, 100.0],
        (_, Level::Least) => [0.1, 24.0],
        (_, Level::Light) => [0.2, 30.0],
        // On a lake nothing stands in front of the houses, so many show at once.
        (Look::Building(BuildingKind::BoardHouse, _), Level::Medium) => [25.0, 90.0],
        (_, Level::Medium) => [25.0, 130.0],
        (_, Level::Strong) => [50.0, 250.0],
        (_, Level::Full) => [90.0, 500.0],
    };
    Reach { whole, middle }
}

/// The boxes that stand in for it from far. Those of a closed building lie inside its walls and under
/// its roof.
pub(super) fn frame(look: Look) -> Vec<(Vec3, Vec3, Option<Color>)> {
    let part = |low: [f32; 3], high: [f32; 3], color| {
        let (low, high) = (Vec3::from(low), Vec3::from(high));
        ((low + high) / 2.0, high - low, Some(color))
    };
    // Something on four posts: half its width and depth, and the heights of its edge and its ridge.
    let on_posts = |(x, z): (f32, f32), (edge, ridge): (f32, f32), color| {
        let posts = [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)].map(|(right, front)| {
            let (x, z) = (right * (x - 0.4), front * (z - 0.4));
            part([x - 0.06, 0.0, z - 0.06], [x + 0.06, edge, z + 0.06], color)
        });
        let middle = f32::midpoint(edge, ridge);
        let roof = [
            part([-x, edge, -z], [x, middle, z], SHEETS),
            part([-x, middle, -z / 2.0], [x, ridge, z / 2.0], SHEETS),
        ];
        posts.into_iter().chain(roof)
    };
    match look {
        Look::Building(BuildingKind::BoardHouse, _) => vec![
            part([-4.25, 0.0, -2.3], [4.0, 2.05, 1.9], BOARDS),
            part([-4.25, 2.05, -1.9], [4.0, 2.4, 1.6], SHEETS),
            part([-4.25, 2.4, -1.2], [4.0, 2.85, 0.6], SHEETS),
        ],
        Look::Building(BuildingKind::BlockHouse, _) => vec![
            part([-3.3, 0.0, -1.95], [3.3, 2.05, 1.85], PLASTER),
            part([-3.3, 2.05, -1.6], [3.3, 2.35, 1.5], SHEETS),
            part([-3.3, 2.35, -0.9], [3.3, 2.7, 0.7], SHEETS),
        ],
        // Its right half is open, up to the shelves.
        Look::Building(BuildingKind::FishersBar, _) => vec![
            part([-3.8, 0.0, -2.35], [0.3, 2.15, 0.9], BLUE),
            part([0.3, 0.0, -2.35], [3.8, 2.15, -0.1], BLUE),
            part([-3.8, 2.15, -1.8], [3.8, 2.6, -0.1], SHEETS),
        ],
        Look::Building(BuildingKind::FishShelter, _) => on_posts((4.6, 2.7), (2.3, 3.05), BOARDS)
            .chain([
                part([-3.9, 0.7, 0.7], [3.95, 0.8, 1.5], TABLES),
                part([-2.9, 0.7, -1.5], [3.5, 0.8, -0.7], TABLES),
            ])
            .collect(),
        Look::Building(BuildingKind::Smokehouse, _) => on_posts((2.6, 1.75), (2.2, 2.7), SMOKED)
            .chain([part([-2.0, 0.0, -0.5], [2.0, 0.88, 0.05], SMOKED)])
            .collect(),
        Look::Building(BuildingKind::Lighthouse, _) => vec![
            part([-0.9, 0.0, -1.2], [0.9, 5.0, 0.6], TOWER),
            part([-0.66, 5.0, -0.96], [0.66, 10.6, 0.36], TOWER),
            part([-0.6, 10.6, -0.9], [0.6, 13.0, 0.3], LAMP_ROOM),
        ],
        Look::Beside(kind @ (Clutter::Boat | Clutter::BlueBoat)) => {
            let color = if kind == Clutter::Boat { TAR } else { PAINTED };
            // Its front is at +z, higher than the rest.
            vec![
                part([-1.3, 0.1, -4.3], [-0.1, 0.75, 2.9], color),
                part([-1.0, 0.35, 2.9], [-0.4, 1.0, 4.3], color),
            ]
        }
        Look::Beside(Clutter::OldBoat) => vec![part([-0.6, 0.5, -4.2], [0.6, 1.35, 3.6], BOARDS)],
        Look::Beside(Clutter::Nets) => vec![part([-1.4, 0.0, -0.6], [1.3, 0.5, 0.9], NETS)],
        _ => Vec::new(),
    }
}
