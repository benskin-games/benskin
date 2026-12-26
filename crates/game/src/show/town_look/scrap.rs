//! What stands in a scrapyard looks like this: its files, from how far each look shows, and the boxes
//! that stand in for it from far. All of them wear one picture, whose name is in the files.

use benskin_sim::{map::BuildingKind, quality::Level};
use bevy::prelude::*;

use super::{Look, Reach};

const YELLOW: Color = Color::srgb_u8(0xa8, 0x74, 0x28);
const BLUE: Color = Color::srgb_u8(0x3c, 0x58, 0x84);
const RED: Color = Color::srgb_u8(0x86, 0x32, 0x2a);
const WHITE: Color = Color::srgb_u8(0xa0, 0x92, 0x84);
const RUST: Color = Color::srgb_u8(0x6a, 0x42, 0x2c);
const SHEETS: Color = Color::srgb_u8(0x80, 0x70, 0x66);
const STEEL: Color = Color::srgb_u8(0x44, 0x70, 0x72);
const IRON: Color = Color::srgb_u8(0x66, 0x60, 0x5a);
const WOOD: Color = Color::srgb_u8(0x62, 0x54, 0x46);

/// The files of its model, if it belongs to a scrapyard: the whole one and its light copy.
pub(super) fn models(look: Look) -> Option<[&'static str; 2]> {
    let Look::Building(kind, _) = look else { return None };
    Some(match kind {
        BuildingKind::WreckCar => ["prop-wreck-car", "prop-wreck-car-simple"],
        BuildingKind::WreckHatchback => ["prop-wreck-hatchback", "prop-wreck-hatchback-simple"],
        BuildingKind::WreckMinibus => ["prop-wreck-minibus", "prop-wreck-minibus-simple"],
        BuildingKind::WreckStack => ["building-wreck-stack", "building-wreck-stack-simple"],
        BuildingKind::EngineRow => ["prop-engine-row", "prop-engine-row-simple"],
        BuildingKind::PanelRack => ["prop-panel-rack", "prop-panel-rack-simple"],
        BuildingKind::ScrapHeap => ["prop-scrap-heap", "prop-scrap-heap-simple"],
        BuildingKind::ScrapFence => ["building-scrap-fence", "building-scrap-fence-simple"],
        BuildingKind::ScrapGate => ["building-scrap-gate", "building-scrap-gate-simple"],
        BuildingKind::PartsShop => ["building-parts-shop", "building-parts-shop-simple"],
        BuildingKind::MechanicShed => ["building-mechanic-shed", "building-mechanic-shed-simple"],
        _ => return None,
    })
}

/// The most triangles that its light copy takes, and its boxes.
pub(super) fn most_from_afar(look: Look) -> Option<[usize; 2]> {
    let Look::Building(kind, _) = look else { return None };
    Some(match kind {
        BuildingKind::ScrapFence => [1_200, 12],
        BuildingKind::ScrapGate => [2_600, 72],
        BuildingKind::MechanicShed => [2_300, 72],
        BuildingKind::PartsShop => [1_700, 60],
        BuildingKind::WreckStack => [2_800, 36],
        BuildingKind::WreckCar
        | BuildingKind::WreckHatchback
        | BuildingKind::WreckMinibus
        | BuildingKind::EngineRow
        | BuildingKind::PanelRack
        | BuildingKind::ScrapHeap => [1_500, 24],
        _ => return None,
    })
}

/// From how far each of its looks shows. The light copy wears the same picture, so a light level never
/// needs more.
pub(super) fn reach(look: Look, level: Level) -> Option<Reach> {
    models(look)?;
    // Twenty pieces of a fence stand around one yard. The gate shows the way from the road.
    let is_fence = matches!(look, Look::Building(BuildingKind::ScrapFence, _));
    let is_gate = matches!(look, Look::Building(BuildingKind::ScrapGate, _));
    let [whole, middle] = match level {
        Level::Least if is_fence => [0.1, 13.0],
        Level::Light if is_fence => [0.2, 15.0],
        Level::Least if is_gate => [0.1, 40.0],
        Level::Light if is_gate => [0.2, 48.0],
        Level::Least => [0.1, 22.0],
        Level::Light => [0.2, 26.0],
        Level::Medium => [18.0, 110.0],
        Level::Strong => [40.0, 250.0],
        Level::Full => [80.0, 500.0],
    };
    Some(Reach { whole, middle })
}

/// The boxes that stand in for it from far.
pub(super) fn frame(look: Look) -> Vec<(Vec3, Vec3, Option<Color>)> {
    let Look::Building(kind, _) = look else { return Vec::new() };
    let part = |low: [f32; 3], high: [f32; 3], color| {
        let (low, high) = (Vec3::from(low), Vec3::from(high));
        ((low + high) / 2.0, high - low, Some(color))
    };
    match kind {
        BuildingKind::WreckCar => vec![
            part([-2.1, 0.25, -0.75], [2.1, 0.85, 0.75], YELLOW),
            part([-0.8, 0.85, -0.6], [1.3, 1.33, 0.6], YELLOW),
        ],
        BuildingKind::WreckHatchback => vec![
            part([-1.65, 0.05, -0.75], [1.65, 0.7, 0.75], BLUE),
            part([-0.5, 0.7, -0.6], [1.5, 1.1, 0.6], BLUE),
        ],
        BuildingKind::WreckMinibus => vec![
            part([-2.05, 0.3, -0.78], [2.1, 1.1, 0.78], RUST),
            part([-1.4, 1.1, -0.68], [2.0, 1.95, 0.68], WHITE),
        ],
        BuildingKind::WreckStack => vec![
            part([-2.1, 0.1, -0.75], [2.1, 0.75, 0.75], WHITE),
            part([-2.0, 0.95, -0.75], [2.0, 1.6, 0.75], RED),
            part([-1.7, 1.75, -0.7], [1.7, 2.45, 0.7], BLUE),
        ],
        BuildingKind::EngineRow => vec![
            part([-1.5, 0.05, -0.7], [1.4, 0.7, -0.2], IRON),
            part([-0.9, 0.05, 0.2], [1.1, 0.6, 0.75], IRON),
        ],
        BuildingKind::PanelRack => vec![part([-1.5, 0.2, -0.4], [1.5, 1.3, 0.4], RED)],
        BuildingKind::ScrapHeap => vec![part([-1.2, 0.0, -0.8], [1.2, 0.5, 0.8], RUST)],
        BuildingKind::ScrapFence => vec![part([-3.1, 0.05, -0.13], [3.1, 2.1, -0.05], SHEETS)],
        BuildingKind::ScrapGate => vec![
            part([-3.6, 0.0, -0.25], [-3.1, 4.4, 0.25], RUST),
            part([3.1, 0.0, -0.25], [3.6, 4.4, 0.25], RUST),
            part([-3.9, 4.45, -0.38], [3.9, 4.6, 0.38], RUST),
            part([-2.2, 4.8, -0.7], [1.9, 5.35, 0.7], RED),
            part([-0.9, 5.35, -0.55], [1.1, 5.85, 0.55], RED),
            part([-1.6, 3.65, 0.42], [1.6, 4.45, 0.52], YELLOW),
        ],
        BuildingKind::PartsShop => vec![
            part([-3.0, 0.2, -2.25], [3.0, 2.7, 0.1], STEEL),
            part([-3.2, 2.42, 0.1], [3.2, 2.5, 1.9], SHEETS),
            part([-3.0, 0.0, 1.75], [-2.9, 2.42, 1.85], WOOD),
            part([2.9, 0.0, 1.75], [3.0, 2.42, 1.85], WOOD),
            part([-1.9, 2.95, 0.0], [1.1, 3.7, 0.08], WHITE),
        ],
        BuildingKind::MechanicShed => vec![
            part([-4.1, 0.0, -3.08], [4.1, 2.3, -3.0], SHEETS),
            part([-4.5, 2.85, -3.4], [4.5, 2.95, 0.0], SHEETS),
            part([-4.5, 3.25, 0.0], [4.5, 3.35, 3.4], SHEETS),
            part([-4.05, 0.0, 2.8], [-3.95, 3.25, 2.9], WOOD),
            part([3.95, 0.0, 2.8], [4.05, 3.25, 2.9], WOOD),
            part([-1.4, 2.75, 3.4], [1.4, 3.45, 3.46], BLUE),
        ],
        _ => Vec::new(),
    }
}
