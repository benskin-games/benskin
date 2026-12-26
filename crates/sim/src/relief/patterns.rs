//! What the seed decides at one place: ruts, patches of asphalt and dust.

use crate::map::{WORN, smooth};

/// Distance from the middle of the street to each of the two ruts.
pub(super) const RUT_OFFSET: f32 = 1.0;
const RUT_HALF_WIDTH: f32 = 0.45;
pub(super) const RUT_DEPTH: f32 = 0.045;
/// How far the ruts wander sideways.
const RUT_WANDER: f32 = 0.5;
const RUT_WANDER_LENGTH: f32 = 17.0;
/// From the middle of the groove of a path to its edge, and how far it wanders sideways.
const GROOVE: f32 = 0.55;
const GROOVE_WANDER: f32 = 0.12;
/// Size of the patches of asphalt, and of the areas of dust and red earth.
const PATCH_LENGTH: f32 = 6.0;
/// Noise over which the broken edge of the asphalt climbs to its full height.
pub(super) const ASPHALT_EDGE: f32 = 0.12;
/// Half the width of the strip that was once asphalted.
pub(super) const ASPHALT_HALF_WIDTH: f32 = 5.0;

/// The value for a road of this quality, from those of bare earth, of a worn street and of the
/// best road.
pub(super) fn by_quality([bare, worn, best]: [f32; 3], quality: f32) -> f32 {
    if quality < WORN {
        mix(worn, bare, (WORN - quality) / WORN)
    } else {
        mix(worn, best, (quality - WORN) / (1.0 - WORN))
    }
}

/// Depth of the two ruts that cars left, side by side.
pub(super) fn ruts(seed: u32, x: f32, z: f32) -> f32 {
    if x.abs() > RUT_OFFSET + RUT_WANDER + RUT_HALF_WIDTH {
        return 0.0;
    }
    let middle = RUT_WANDER * noise(seed ^ 0x2b, 0.5, z / RUT_WANDER_LENGTH);
    let from_rut = ((x - middle).abs() - RUT_OFFSET).abs();
    RUT_DEPTH * (1.0 - smooth(0.0, RUT_HALF_WIDTH, from_rut))
}

/// Depth of the one groove of a path, where everyone goes in single file.
pub(super) fn groove(seed: u32, x: f32, z: f32) -> f32 {
    let middle = GROOVE_WANDER * noise(seed ^ 0x2b, 0.5, z / RUT_WANDER_LENGTH);
    RUT_DEPTH * (1.0 - smooth(0.1, GROOVE, (x - middle).abs()))
}

/// How much of the old asphalt remains: 0 for none, 1 for its full height.
pub(super) fn asphalt(seed: u32, from: f32, x: f32, z: f32) -> f32 {
    if x.abs() > ASPHALT_HALF_WIDTH {
        return 0.0;
    }
    asphalt_side(x) * smooth(from, from + ASPHALT_EDGE, patch(seed, x, z))
}

/// How much of the asphalt remains at this distance from the middle of the road, at most.
pub(super) fn asphalt_side(across: f32) -> f32 {
    1.0 - smooth(ASPHALT_HALF_WIDTH - 1.0, ASPHALT_HALF_WIDTH, across.abs())
}

/// The noise that decides where asphalt remains on a road.
pub(super) fn patch(seed: u32, across: f32, along: f32) -> f32 {
    noise(seed ^ 0x3d, across / PATCH_LENGTH, along / PATCH_LENGTH)
}

/// The noise that decides whether bare earth is dust or red.
pub(super) fn dust(seed: u32, x: f32, z: f32) -> f32 {
    noise(seed ^ 0x51, x / PATCH_LENGTH, z / PATCH_LENGTH)
}

/// Smooth noise between -1 and 1, with one random value on each whole number.
pub(crate) fn noise(seed: u32, x: f32, z: f32) -> f32 {
    let (left, back) = (x.floor(), z.floor());
    let (across, along) = (smooth(0.0, 1.0, x - left), smooth(0.0, 1.0, z - back));
    let corner = |dx: f32, dz: f32| random(seed, (left + dx) as i32, (back + dz) as i32);
    mix(
        mix(corner(0.0, 0.0), corner(1.0, 0.0), across),
        mix(corner(0.0, 1.0), corner(1.0, 1.0), across),
        along,
    )
}

/// A value between -1 and 1 that depends only on the seed and the place.
fn random(seed: u32, x: i32, z: i32) -> f32 {
    let mut bits = seed ^ x.cast_unsigned().wrapping_mul(0x9e37_79b1);
    bits = (bits ^ (bits >> 15)).wrapping_mul(0x85eb_ca77) ^ z.cast_unsigned();
    bits = (bits ^ (bits >> 13)).wrapping_mul(0xc2b2_ae3d);
    bits ^= bits >> 16;
    (bits >> 8) as f32 / (1 << 23) as f32 - 1.0
}

pub(super) fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}
