//! The parts of the map whose far looks are one mesh.

use benskin_sim::{
    map::{Map, STRIP},
    quality::Level,
};
use bevy::{camera::visibility::VisibilityRange, prelude::*};

use super::OUT_OF_SIGHT;

/// How far away the middle of such a part shows on the light levels, in metres. `town.rs` lets things
/// go at about the same distance.
pub(super) const FAR_WHEN_LIGHT: f32 = 220.0;
/// The same on the lowest level of a computer, in metres. From here, the haze of a dry day takes nine
/// tenths of what one sees, and each part costs a draw call.
const FAR_IN_THE_HAZE: f32 = 700.0;
/// Side of a part of the map whose far looks are one mesh, in metres.
const REGION: f32 = 130.0;

/// The far looks of all that people built in one part of the map.
#[derive(Component)]
pub struct FarTown(pub(crate) Region);

/// A part of the map: a square, or all of the road out of the centre, where little stands.
pub(crate) type Region = Option<(i32, i32)>;

pub(super) fn region(map: &Map, at: Vec3) -> Region {
    let part = (at.xz() / REGION).round().as_ivec2();
    let is_beside_the_road_out = at.x.abs() <= STRIP && !map.is_in_a_zone(at.x, at.z);
    (!is_beside_the_road_out).then_some((part.x, part.y))
}

/// Where the mesh of a part of the map has its origin.
pub(super) fn middle_of(region: Region) -> Vec3 {
    region.map_or(Vec3::ZERO, |(x, z)| Vec3::new(x as f32, 0.0, z as f32) * REGION)
}

/// Up to how far the far looks of a part of the map show. The road out of it is too long to hide.
pub(super) fn far_range(far: &FarTown, level: Level) -> VisibilityRange {
    let until = match level {
        _ if far.0.is_none() => OUT_OF_SIGHT,
        Level::Least | Level::Light => FAR_WHEN_LIGHT,
        Level::Medium => FAR_IN_THE_HAZE,
        Level::Strong | Level::Full => OUT_OF_SIGHT,
    };
    VisibilityRange::abrupt(0.0, until)
}
