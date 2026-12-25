//! The parts of the map whose far looks are one mesh.

use std::collections::{BTreeMap, HashMap};

use benskin_sim::{
    map::{Map, STRIP},
    quality::Level,
};
use bevy::{camera::visibility::VisibilityRange, prelude::*};

use super::{
    OUT_OF_SIGHT,
    built::{BuiltThing, boxed},
    making::{FAR, PLAIN},
};
use crate::{soup::Soup, town_look::Look};

/// How far away the middle of such a part shows on the light levels, in metres. `town.rs` lets things
/// go at about the same distance.
pub(super) const FAR_WHEN_LIGHT: f32 = 185.0;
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

/// One mesh for each region: everything in it that shows from far, as simple as that allows.
pub(super) fn regions(
    built: &[BuiltThing],
    soups: &HashMap<Look, [Soup; 3]>,
) -> Vec<(Region, Mesh)> {
    let mut regions: BTreeMap<Region, Soup> = BTreeMap::new();
    for BuiltThing { look, place, region, coat } in built {
        if let Some([_, _, far]) = soups.get(look)
            && look.shows_from_afar()
        {
            let place = place.with_translation(place.translation - middle_of(*region));
            let painted = coat.map(|coat| {
                let mut boxes = look.frame();
                coat.paint(&mut boxes);
                boxed(&boxes, PLAIN.to_linear().to_f32_array())
                    .simpler_inside(look.most_from_afar()[1], FAR)
            });
            regions.entry(*region).or_default().add(painted.as_ref().unwrap_or(far), place);
        }
    }
    regions.iter().map(|(&region, soup)| (region, soup.mesh())).collect()
}
