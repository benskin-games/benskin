//! How the cover of one place becomes the bytes of two texels.

use benskin_sim::relief::Cover;

use super::byte;

/// From one dash in the middle of a road to the next, in metres.
const DASHES: f32 = 9.0;
/// How far from the middle of a road a texel still says where that middle is, in metres. A byte has
/// few steps: with a longer reach, the line in the middle would have stairs.
const BESIDE_THE_MIDDLE: f32 = 2.0;

/// `ground.wesl` turns these bytes back into a cover.
pub(super) fn texel(cover: Cover) -> [u8; 4] {
    [
        byte(0.5 + cover.asphalt / (2.0 * Cover::FAR_INSIDE)),
        byte(0.5 + cover.dust / 2.0),
        byte(cover.across / Cover::FAR_ACROSS),
        road(cover),
    ]
}

/// How well a road of asphalt is cared for, in the lower half. Paving stones start in the middle of
/// the upper half, so that a texel next to them still says how far they are.
pub(super) fn road(cover: Cover) -> u8 {
    let stones = 0.75 + 0.25 * cover.paving;
    byte(if cover.paving > -1.0 { stones } else { cover.kept / 2.0 })
}

/// The place in the lane, and the grass. The dashes are a turn of a circle, because the place along
/// the road jumps back after each one: between two texels, a cosine and a sine do not.
pub(super) fn lane(cover: Cover, grass: f32) -> [u8; 4] {
    let (sin, cos) = (cover.along / DASHES * std::f32::consts::TAU).sin_cos();
    [
        byte(0.5 + cover.side / (2.0 * BESIDE_THE_MIDDLE)),
        byte(0.5 + cos / 2.0),
        byte(0.5 + sin / 2.0),
        byte(grass),
    ]
}
