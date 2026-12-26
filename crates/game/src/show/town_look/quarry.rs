//! The rock walls and the machines of the quarry. All of them wear one picture.

use benskin_sim::{map::BuildingKind, quality::Level};
use bevy::prelude::*;

use super::Reach;

/// From one side to the other, and the colour. First along `x`, then along `z`, then up.
type Block = ((f32, f32), (f32, f32), (f32, f32), Color);

const ROCK: Color = Color::srgb_u8(0x9a, 0x9a, 0x99);
const EARTH: Color = Color::srgb_u8(0xb0, 0x58, 0x34);
const GRASS: Color = Color::srgb_u8(0x68, 0x80, 0x3a);
const GRAVEL: Color = Color::srgb_u8(0xa6, 0xa5, 0xa2);
const SAND: Color = Color::srgb_u8(0xc9, 0xab, 0x7b);
const YELLOW: Color = Color::srgb_u8(0xc8, 0x94, 0x1c);
const BLUE: Color = Color::srgb_u8(0x2a, 0x55, 0x94);
const CONCRETE: Color = Color::srgb_u8(0x8e, 0x88, 0x7e);
const GLASS: Color = Color::srgb_u8(0x4a, 0x55, 0x5c);

/// The whole model and its light copy.
pub(super) fn models(kind: BuildingKind) -> Option<[&'static str; 2]> {
    use BuildingKind::{
        Boulders, Conveyor, Digger, GravelHeap, QuarryCorner, QuarryFace, SandHeap, StoneBreakers,
        StoneCrusher, StoneScreen, Weighbridge, WheelLoader,
    };
    Some(match kind {
        QuarryFace => ["building-quarry-face", "building-quarry-face-simple"],
        QuarryCorner => ["building-quarry-corner", "building-quarry-corner-simple"],
        StoneCrusher => ["building-quarry-crusher", "building-quarry-crusher-simple"],
        StoneScreen => ["building-quarry-screen", "building-quarry-screen-simple"],
        Conveyor => ["building-quarry-conveyor", "building-quarry-conveyor-simple"],
        Weighbridge => ["building-quarry-weighbridge", "building-quarry-weighbridge-simple"],
        StoneBreakers => ["building-quarry-breakers", "building-quarry-breakers-simple"],
        GravelHeap => ["prop-quarry-gravel", "prop-quarry-gravel-simple"],
        SandHeap => ["prop-quarry-sand", "prop-quarry-sand-simple"],
        Boulders => ["prop-quarry-boulders", "prop-quarry-boulders-simple"],
        Digger => ["prop-digger", "prop-digger-simple"],
        WheelLoader => ["prop-wheel-loader", "prop-wheel-loader-simple"],
        _ => return None,
    })
}

/// What shows from far. The blocks lie inside both models, for they are drawn up close too.
fn blocks(kind: BuildingKind) -> &'static [Block] {
    use BuildingKind::{
        Boulders, Conveyor, Digger, GravelHeap, QuarryCorner, QuarryFace, SandHeap, StoneBreakers,
        StoneCrusher, StoneScreen, Weighbridge, WheelLoader,
    };
    match kind {
        QuarryFace => &[
            ((-12.5, 12.5), (-4.0, 5.0), (0.0, 4.8), ROCK),
            ((-11.0, 11.5), (-2.4, 2.2), (4.8, 10.0), ROCK),
            ((-8.5, 11.0), (-1.0, 1.5), (10.0, 11.4), EARTH),
            ((-12.0, 12.5), (-6.2, -4.0), (0.0, 5.2), GRASS),
        ],
        QuarryCorner => &[
            ((-19.5, -14.5), (0.5, 5.5), (0.0, 6.2), ROCK),
            ((14.5, 19.5), (0.5, 5.5), (0.0, 6.2), ROCK),
            ((-11.0, 11.0), (-4.7, -1.9), (0.0, 7.2), ROCK),
            ((-8.0, 8.0), (-5.5, -3.0), (7.2, 9.2), EARTH),
        ],
        StoneCrusher => &[
            ((-6.7, -1.55), (-2.0, 5.0), (0.0, 2.9), CONCRETE),
            ((-6.7, -1.55), (-7.9, -2.0), (0.0, 1.2), CONCRETE),
            ((-4.9, -3.5), (6.95, 7.8), (0.6, 2.2), YELLOW),
            ((0.5, 1.8), (10.6, 11.9), (2.4, 4.3), BLUE),
        ],
        StoneScreen => &[
            ((3.4, 6.9), (-6.2, -3.4), (0.0, 1.3), GRAVEL),
            ((4.3, 6.0), (-5.6, -4.1), (1.3, 2.3), GRAVEL),
            ((-6.9, -4.0), (4.0, 6.3), (0.0, 1.0), SAND),
            ((-6.0, -4.9), (4.6, 5.7), (1.0, 1.9), SAND),
        ],
        Conveyor => &[
            ((4.0, 8.4), (-1.7, 1.7), (0.0, 2.0), GRAVEL),
            ((5.0, 7.4), (-0.9, 0.9), (2.0, 3.4), GRAVEL),
        ],
        Weighbridge => &[((-1.8, 2.0), (-3.3, -1.0), (0.2, 2.95), CONCRETE)],
        StoneBreakers => &[((0.25, 0.75), (2.3, 2.8), (0.0, 0.35), GRAVEL)],
        GravelHeap => &[
            ((-2.1, 0.9), (-1.0, 1.2), (0.0, 1.3), GRAVEL),
            ((-1.2, 0.2), (-0.5, 0.7), (1.3, 2.0), GRAVEL),
        ],
        SandHeap => &[
            ((-2.1, 0.9), (-1.0, 1.2), (0.0, 1.3), SAND),
            ((-1.2, 0.2), (-0.5, 0.7), (1.3, 2.0), SAND),
        ],
        Boulders => &[((-0.4, 0.4), (-0.2, 0.4), (0.0, 0.3), ROCK)],
        Digger => &[
            ((3.45, 4.6), (-1.2, 1.2), (1.3, 2.1), YELLOW),
            ((1.2, 2.5), (0.47, 1.2), (1.3, 2.7), GLASS),
        ],
        WheelLoader => &[
            ((1.6, 3.7), (-0.6, 0.6), (1.2, 1.85), YELLOW),
            ((0.2, 1.4), (-0.62, 0.62), (1.45, 2.95), GLASS),
        ],
        _ => &[],
    }
}

/// The same blocks by their middle and their size.
pub(super) fn frame(kind: BuildingKind) -> Vec<(Vec3, Vec3, Option<Color>)> {
    let blocks = blocks(kind).iter().map(|&(x, z, up, color)| {
        let (low, high) = (Vec3::new(x.0, up.0, z.0), Vec3::new(x.1, up.1, z.1));
        (low.midpoint(high), high - low, Some(color))
    });
    blocks.collect()
}

/// Rock and large machines, which show from further than a heap or a digger.
fn is_large(kind: BuildingKind) -> bool {
    kind.size().1 > 8.5
}

/// The most triangles of its light copy, and of its blocks.
pub(super) fn most_from_afar(kind: BuildingKind) -> [usize; 2] {
    [if is_large(kind) { 2_400 } else { 1_700 }, 48]
}

/// The light copy keeps the picture, so a light level never needs more, as for a vehicle.
pub(super) fn reach(kind: BuildingKind, level: Level) -> Reach {
    let (whole, middle) = match (level, is_large(kind)) {
        (Level::Least, true) => (0.1, 90.0),
        (Level::Least, false) => (0.1, 50.0),
        (Level::Light, true) => (0.2, 100.0),
        (Level::Light, false) => (0.2, 60.0),
        (Level::Medium, true) => (40.0, 180.0),
        (Level::Medium, false) => (25.0, 110.0),
        (Level::Strong, true) => (100.0, 440.0),
        (Level::Strong, false) => (60.0, 250.0),
        (Level::Full, true) => (200.0, 880.0),
        (Level::Full, false) => (120.0, 500.0),
    };
    Reach { whole, middle }
}
