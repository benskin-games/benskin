//! What is solid at the quarry. A bike rides under the belts, over the scales, and up the ramp of the
//! crusher as far as its engine can. The places are those of the models in `benskin-assets`.

use avian3d::prelude::Collider;
use benskin_sim::map::BuildingKind;
use bevy::prelude::*;

use super::{FOOT, arena::solid};

/// What rises from one end to the other: these corners as `x`, up and `z`, down to below the ground.
fn sloping(corners: [Vec3; 4]) -> Option<(Vec3, Quat, Collider)> {
    let foot = corners.map(|it| Vec3::new(it.x, -FOOT, it.z));
    let hull = Collider::convex_hull(&[corners, foot].concat())?;
    Some((Vec3::ZERO, Quat::IDENTITY, hull))
}

/// The ramp where trucks tip their stones, up to the wall in front of the hopper.
fn ramp() -> Option<(Vec3, Quat, Collider)> {
    let (left, right, foot, top) = (-7.4, -0.6, -12.4, 1.2);
    sloping([
        Vec3::new(left, 0.0, foot),
        Vec3::new(right, 0.0, foot),
        Vec3::new(right, 4.3, top),
        Vec3::new(left, 4.3, top),
    ])
}

/// The scales, with a slope at each end.
fn scales() -> [Option<(Vec3, Quat, Collider)>; 2] {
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

/// The solid parts of a rock wall or a machine.
pub(super) fn solids(kind: BuildingKind) -> Vec<(Vec3, Quat, Collider)> {
    match kind {
        BuildingKind::QuarryFace => vec![solid((-15.5, -9.5), (15.5, 6.8), 13.0)],
        // The pit inside its arc stays free.
        BuildingKind::QuarryCorner => vec![
            solid((-24.0, -2.0), (-11.8, 9.2), 9.0),
            solid((11.8, -2.0), (24.0, 9.2), 9.0),
            solid((-16.0, -9.5), (16.0, 1.5), 10.0),
        ],
        BuildingKind::StoneCrusher => {
            let mut solids = vec![
                solid((-7.4, 1.2), (-0.6, 5.5), 4.8),
                // The frame of the hopper with the jaws, the foot of the belt, its legs, the cabin.
                solid((-6.0, 5.5), (-1.9, 9.1), 4.5),
                solid((-1.9, 6.9), (1.6, 8.2), 3.0),
                solid((3.5, 6.5), (4.0, 8.5), 5.0),
                solid((0.2, 10.3), (2.5, 12.3), 4.6),
            ];
            solids.extend(ramp());
            solids
        }
        // The tower, and its heaps of gravel and of sand.
        BuildingKind::StoneScreen => vec![
            solid((-7.6, -6.7), (-3.0, -2.8), 6.5),
            solid((1.8, -6.6), (7.6, -2.9), 1.5),
            solid((3.4, -7.9), (6.6, -1.9), 1.5),
            solid((-7.9, 3.4), (-3.0, 6.9), 1.6),
            solid((-6.8, 2.4), (-4.2, 7.8), 1.6),
        ],
        // The heap, the hopper with the low end of the belt, and the two wheels.
        BuildingKind::Conveyor => vec![
            solid((2.2, -2.2), (9.2, 2.2), 3.0),
            solid((3.5, -3.6), (8.0, 3.6), 2.0),
            solid((-11.3, -0.8), (-4.5, 0.8), 2.4),
            solid((-2.9, -2.2), (-1.9, 2.2), 1.2),
        ],
        // The hut, the board and the barrier, which is down.
        BuildingKind::Weighbridge => {
            let mut solids = vec![
                solid((-2.2, -3.6), (2.4, -0.6), 3.3),
                solid((-6.7, -1.5), (-3.8, -1.2), 3.3),
                solid((-7.6, -1.3), (-7.1, 4.0), 1.1),
                solid((-6.0, 0.4), (6.0, 3.75), 0.36),
            ];
            solids.extend(scales().into_iter().flatten());
            solids
        }
        // The two roofs, and what lies in front of them.
        BuildingKind::StoneBreakers => vec![
            solid((-5.2, -1.6), (-1.6, 0.9), 2.1),
            solid((-0.2, -2.0), (2.9, 0.3), 1.9),
            solid((-6.0, 2.0), (1.8, 3.3), 0.6),
            solid((3.9, -3.3), (6.4, -0.9), 0.6),
        ],
        BuildingKind::GravelHeap | BuildingKind::SandHeap => vec![
            solid((-3.6, -2.1), (2.2, 2.2), 1.8),
            solid((2.2, -0.4), (6.0, 2.4), 1.1),
            solid((-5.6, 0.4), (-3.6, 2.9), 0.9),
        ],
        BuildingKind::Boulders => vec![solid((-2.9, -1.6), (3.0, 1.6), 1.6)],
        // Its house on the tracks, and its arm.
        BuildingKind::Digger => {
            vec![solid((0.2, -1.4), (4.8, 1.4), 3.0), solid((-4.7, -0.6), (0.2, 0.6), 3.5)]
        }
        BuildingKind::WheelLoader => vec![solid((-4.0, -1.35), (4.0, 1.35), 2.2)],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use avian3d::prelude::SimpleCollider;

    use super::*;

    #[test]
    fn everything_of_the_quarry_is_solid_and_stays_on_its_ground() {
        for kind in BuildingKind::ALL.into_iter().filter(|it| it.is_of_a_quarry()) {
            let solids = solids(kind);
            assert!(!solids.is_empty(), "{kind:?}");
            let (width, depth, height) = kind.size();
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
