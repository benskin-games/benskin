//! The statues of the market town from far. Their shapes lean and narrow in the middle, so a box around
//! a part of them would show beside the statue. These lie inside it.

use bevy::prelude::*;

use benskin_sim::map::BuildingKind;

const RED: Color = Color::srgb_u8(0xb8, 0x3c, 0x2b);
const BLUE: Color = Color::srgb_u8(0x2a, 0x4d, 0x80);
const YELLOW: Color = Color::srgb_u8(0xe8, 0xbe, 0x4b);
const ORANGE: Color = Color::srgb_u8(0xc2, 0x7a, 0x2b);
const GREEN: Color = Color::srgb_u8(0x3c, 0x78, 0x50);
const BROWN: Color = Color::srgb_u8(0x65, 0x33, 0x1f);
const CREAM: Color = Color::srgb_u8(0xe3, 0xce, 0xb3);

/// Up to eight boxes: their middles, their sizes and their colours.
pub(super) fn boxes(kind: BuildingKind) -> Vec<(Vec3, Vec3, Option<Color>)> {
    let boxes: &[([f32; 3], [f32; 3], Color)] = match kind {
        BuildingKind::RiderMonument => &[
            ([0.0, 0.26, 0.0], [5.0, 0.5, 5.0], GREEN),
            // The post under the high end of the road.
            ([-2.75, 1.4, 0.0], [0.3, 1.8, 0.3], GREEN),
            // The rider, his luggage and the basket on top of it.
            ([0.82, 3.6, 0.0], [0.36, 0.9, 0.36], YELLOW),
            ([1.69, 2.93, 0.0], [0.6, 0.4, 1.2], RED),
            ([1.92, 3.46, 0.0], [0.5, 0.36, 1.0], BLUE),
            ([2.15, 3.97, 0.0], [0.6, 0.38, 0.8], ORANGE),
            ([2.37, 4.46, 0.0], [0.45, 0.32, 0.75], GREEN),
            ([2.7, 5.2, 0.0], [0.5, 0.14, 0.6], YELLOW),
        ],
        BuildingKind::DrumMonument => &[
            ([0.0, 0.26, 0.0], [5.1, 0.46, 5.1], ORANGE),
            // The great drum: its narrow waist, its bowl and its skin.
            ([0.0, 3.0, -0.35], [1.05, 4.1, 1.05], RED),
            ([0.0, 6.2, -0.35], [2.4, 2.2, 2.4], RED),
            ([0.0, 7.36, -0.35], [2.6, 0.12, 2.6], CREAM),
            // Two of the small ones, which lean a little.
            ([2.55, 1.4, 1.1], [0.4, 1.8, 0.4], GREEN),
            ([2.8, 3.1, 1.1], [0.95, 1.2, 0.95], GREEN),
            ([-2.55, 1.2, 1.2], [0.35, 1.4, 0.35], BROWN),
            ([-2.72, 2.6, 1.2], [0.8, 1.0, 0.8], BROWN),
        ],
        _ => &[],
    };
    boxes.iter().map(|&(at, size, color)| (at.into(), size.into(), Some(color))).collect()
}
