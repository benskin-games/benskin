//! The houses, the mast and the market of the hill from far. The game shows these boxes together with
//! the models, so each box lies inside its model.

use benskin_sim::floors::Slab;
use bevy::prelude::*;

use super::floor::slab;

const RUST: Color = Color::srgb_u8(0x94, 0x5a, 0x45);
const STONES: Color = Color::srgb_u8(0x80, 0x6d, 0x5e);
const CONCRETE: Color = Color::srgb_u8(0x8c, 0x86, 0x7a);
const POST: Color = Color::srgb_u8(0x7a, 0x55, 0x3a);
const RED: Color = Color::srgb_u8(0xb5, 0x32, 0x2a);
const WHITE: Color = Color::srgb_u8(0xe4, 0xde, 0xd0);
/// A box that stands on the ground starts this much above it, or its underside flickers with that of
/// the model, in metres.
const UNDER: f32 = 0.03;

/// The middle and the size of a box, and its colour.
type Filled = (Vec3, Vec3, Option<Color>);

/// A box as wide on both sides of the middle, between these heights and from its back to its front.
fn filled(wide: f32, up: (f32, f32), deep: (f32, f32), color: Color) -> Filled {
    let middle = Vec3::new(0.0, up.0.midpoint(up.1), deep.0.midpoint(deep.1));
    (middle, Vec3::new(2.0 * wide, up.1 - up.0, deep.1 - deep.0), Some(color))
}

/// The way up the stairs of a house, over its terrace and through its door, as `Look::door` says.
pub(super) fn door(edition: u8) -> &'static [(f32, f32)] {
    match edition {
        0 => &[(-3.8, 0.6), (-1.35, 0.6), (-0.93, 0.6), (-0.93, 2.9)],
        1 => &[(0.0, 0.2), (0.0, 1.8), (0.0, 2.9)],
        _ => &[(-0.35, 0.5), (3.5, 0.5), (3.5, 1.25), (1.5, 1.25), (1.5, 3.7)],
    }
}

/// The stairs and the terrace of a house, as `Look::floor` says.
pub(super) fn floor(edition: u8) -> &'static [Slab] {
    match edition {
        // From the left up to a landing.
        0 => {
            &const {
                [
                    slab((-3.58, -3.27), (2.72, 3.6), 0.16),
                    slab((-3.27, -2.94), (2.72, 3.6), 0.33),
                    slab((-2.94, -2.61), (2.72, 3.6), 0.49),
                    slab((-2.61, -2.29), (2.72, 3.6), 0.66),
                    slab((-2.29, -1.96), (2.72, 3.6), 0.82),
                    slab((-1.96, -1.64), (2.72, 3.6), 0.99),
                    slab((-1.64, -0.45), (2.62, 3.6), 1.15),
                    slab((-3.75, 3.75), (-3.3, 2.65), 1.15),
                ]
            }
        }
        // Straight up, between the two parts of the terrace.
        1 => {
            &const {
                [
                    slab((-0.58, 0.58), (1.95, 3.13), 0.19),
                    slab((-0.58, 0.58), (1.95, 2.88), 0.38),
                    slab((-0.58, 0.58), (1.95, 2.62), 0.57),
                    slab((-0.58, 0.58), (1.95, 2.36), 0.76),
                    slab((-3.7, 3.7), (-2.9, 1.85), 0.95),
                    slab((-3.7, -0.65), (1.8, 3.15), 0.95),
                    slab((0.65, 3.7), (1.8, 3.15), 0.95),
                ]
            }
        }
        // To the right, along the front.
        _ => {
            &const {
                [
                    slab((0.02, 0.41), (2.77, 3.59), 0.23),
                    slab((0.41, 0.83), (2.77, 3.59), 0.47),
                    slab((0.83, 1.24), (2.77, 3.59), 0.71),
                    slab((1.24, 1.67), (2.77, 3.59), 0.94),
                    slab((1.67, 2.08), (2.77, 3.59), 1.18),
                    slab((2.08, 2.5), (2.77, 3.59), 1.41),
                    slab((2.5, 2.93), (2.77, 3.59), 1.65),
                    slab((2.93, 3.35), (2.77, 3.59), 1.88),
                    slab((3.35, 3.76), (2.68, 3.59), 2.12),
                    slab((-3.7, 3.7), (-3.27, 2.68), 2.35),
                ]
            }
        }
    }
}

/// The base with its foundation, the walls, and a step for the slopes of the roof, between the
/// gables.
pub(super) fn house(edition: u8) -> Vec<Filled> {
    let (floor, roof, base, wide, walls, ridge, paint) = match edition {
        0 => {
            let paint = Color::srgb_u8(0xd4, 0x98, 0x80);
            (1.05, 3.6, (-3.15, 2.5), 3.3, (-3.05, 1.3), (-1.8, 0.1), paint)
        }
        1 => {
            let paint = Color::srgb_u8(0xa9, 0xa2, 0x96);
            (0.85, 3.4, (-2.8, 1.75), 3.2, (-2.65, 1.5), (-1.6, 0.1), paint)
        }
        _ => {
            let paint = Color::srgb_u8(0xdc, 0xd3, 0xba);
            (2.2, 4.6, (-3.1, 2.45), 3.1, (-3.0, 0.7), (-2.1, -0.2), paint)
        }
    };
    let half_way = (f32::midpoint(walls.0, ridge.0), f32::midpoint(walls.1, ridge.1));
    vec![
        filled(3.6, (-0.85, floor), base, STONES),
        filled(wide, (floor, roof), walls, paint),
        filled(wide, (roof, roof + 0.4), half_way, RUST),
    ]
}

/// The wall of the yard, and the duct in the middle of the mast in the colours of its legs.
pub(super) fn mast() -> Vec<Filled> {
    let duct = |from, to, color| filled(0.13, (from, to), (-0.53, -0.27), color);
    vec![
        filled(4.4, (UNDER, 2.4), (-4.1, 3.3), CONCRETE),
        duct(2.4, 8.0, RED),
        duct(8.0, 13.5, WHITE),
        duct(13.5, 19.0, RED),
        duct(19.0, 25.0, WHITE),
        duct(25.0, 31.0, RED),
        filled(0.08, (31.0, 37.8), (-0.48, -0.32), WHITE),
    ]
}

/// The four corner posts, the floor and the roof of a small market.
pub(super) fn market_shed() -> Vec<Filled> {
    let post = |x, z| (Vec3::new(x, 1.5, z), Vec3::new(0.12, 2.6, 0.12), Some(POST));
    vec![
        post(-4.2, -2.42),
        post(4.2, -2.42),
        post(-4.2, 2.42),
        post(4.2, 2.42),
        filled(4.7, (UNDER, 0.15), (-2.9, 2.9), CONCRETE),
        filled(4.7, (2.82, 3.05), (-2.0, 2.0), RUST),
        filled(4.7, (3.05, 3.42), (-0.9, 0.9), RUST),
    ]
}
