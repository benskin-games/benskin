//! What the tests of the light share.

use benskin::bike;
use benskin_sim::relief::Relief;
use bevy::prelude::*;

/// The share of the sky's light that a matte surface gives back. Bevy 0.20.1,
/// `bevy_pbr/src/render/pbr_ambient.wesl`, multiplies the ambient light by
/// `EnvBRDFApprox(diffuse_color, F_AB(1.0, NdotV))`. Without the `dfg_lut` feature, which the game
/// leaves off, the factor of the colour in it is this constant.
pub const SKY_SHARE: f32 = 0.452;

/// Riding out, towards -z, and riding back.
pub const WAYS: [(&str, f32); 2] = [("out", 1.0), ("back", -1.0)];

/// Bevy 0.20.1, `bevy_pbr/src/render/pbr_lighting.wesl`, `Fd_Burley`, without its `1 / PI`.
pub fn burley(roughness: f32, n_v: f32, n_l: f32, l_h: f32) -> f32 {
    let f90 = 0.5 + 2.0 * roughness * l_h * l_h;
    let schlick = |cosine: f32| 1.0 + (f90 - 1.0) * (1.0 - cosine).powi(5);
    schlick(n_l) * schlick(n_v)
}

/// Where the camera of the player is when the bike, in the middle of the street, is `before`
/// metres before `z`, on the way whose sign is `way`.
pub fn camera_before(relief: &Relief, z: f32, before: f32, way: f32) -> Vec3 {
    let z = z + way * before;
    let bike = Vec3::new(0.0, relief.height(0.0, z) + bike::SIZE.y / 2.0, z);
    bike + Vec3::new(0.0, 4.0, way * 8.0)
}
