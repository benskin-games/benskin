//! What is solid at the quarry. A bike rides under the belts, over the scales, and up the ramp of the
//! crusher as far as its engine can. The places are those of the models in `benskin-assets`.

use avian3d::prelude::Collider;
use benskin_sim::map::BuildingKind;
use bevy::prelude::*;

use super::{FOOT, arena::solid, solids::Solid};

/// What rises from one end to the other: these corners as `x`, up and `z`, down to below the ground.
fn sloping(corners: [Vec3; 4]) -> Option<Solid> {
    let foot = corners.map(|it| Vec3::new(it.x, -FOOT, it.z));
    let hull = Collider::convex_hull(&[corners, foot].concat())?;
    Some((Vec3::ZERO, Quat::IDENTITY, hull))
}

/// The ramp where trucks tip their stones, up to the wall in front of the hopper.
fn ramp() -> Option<Solid> {
    let (left, right, foot, top) = (-7.6, -0.8, -12.4, 1.2);
    sloping([
        Vec3::new(left, 0.0, foot),
        Vec3::new(right, 0.0, foot),
        Vec3::new(right, 4.3, top),
        Vec3::new(left, 4.3, top),
    ])
}

/// The scales, with a slope at each end.
fn scales() -> [Option<Solid>; 2] {
    let (near, far, high) = (3.75, 0.4, 0.36);
    [-1.0f32, 1.0].map(|side| {
        sloping([
            Vec3::new(side * 8.6, 0.0, near),
            Vec3::new(side * 8.6, 0.0, far),
            Vec3::new(side * 6.0, high, far),
            Vec3::new(side * 6.0, high, near),
        ])
    })
}

/// What a bike rides up at the quarry, beside what stops it: that is in `solids/plans/quarry.rs`.
pub(super) fn slopes(kind: BuildingKind) -> Vec<Solid> {
    match kind {
        BuildingKind::StoneCrusher => ramp().into_iter().collect(),
        BuildingKind::Weighbridge => {
            let deck = solid((-6.0, 0.4), (6.0, 3.75), 0.36);
            scales().into_iter().flatten().chain([deck]).collect()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use avian3d::prelude::SimpleCollider;

    use super::{super::solids, *};

    #[test]
    fn everything_of_the_quarry_is_solid_and_stays_on_its_ground() {
        for kind in BuildingKind::ALL.into_iter().filter(|it| it.is_of_a_quarry()) {
            let (width, depth, height) = kind.size();
            let solids = solids::of(kind, 0, height);
            assert!(!solids.is_empty(), "{kind:?}");
            let all = Collider::compound(solids).aabb(Vec3::ZERO, Quat::IDENTITY, 0.0);
            assert!(all.max.x <= width / 2.0 && all.min.x >= -width / 2.0, "{kind:?}: {all:?}");
            assert!(all.max.z <= depth / 2.0 && all.min.z >= -depth / 2.0, "{kind:?}: {all:?}");
            assert!(all.max.y <= height, "{kind:?}: {all:?}");
        }
    }

    #[test]
    fn the_ramp_and_the_scales_are_there() {
        assert!(ramp().is_some() && scales().iter().all(Option::is_some));
    }
}
