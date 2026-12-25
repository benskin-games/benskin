//! What is solid at the house with a veranda, where a bike rides along the wall.

use avian3d::prelude::Collider;
use bevy::prelude::*;

use super::FOOT;

/// The walls, the floor, the ramps and the posts of the house with a veranda, where the model has
/// them. A bike goes up one ramp, along the wall behind the posts, and down the other ramp.
pub(super) fn solids() -> Vec<(Vec3, Quat, Collider)> {
    /// Half the length of the house, and where its front wall and the edge of its floor are.
    const HOUSE: (f32, f32, f32) = (5.0, 1.3, 3.87);
    const FLOOR: f32 = 0.16;
    /// Where the ramps end.
    const RAMP: f32 = 6.1;
    const POSTS: ([f32; 4], f32, f32) = ([-4.85, -1.62, 1.62, 4.85], 3.73, 0.26);
    let boxed = |low: Vec3, high: Vec3| {
        let size = high - low;
        ((low + high) / 2.0, Quat::IDENTITY, Collider::cuboid(size.x, size.y, size.z))
    };
    let (half, wall, edge) = HOUSE;
    let mut parts = vec![
        boxed(Vec3::new(-half, -FOOT, -3.82), Vec3::new(half, 4.0, wall)),
        boxed(Vec3::new(-half, -FOOT, wall), Vec3::new(half, FLOOR, edge)),
    ];
    parts.extend(POSTS.0.map(|x| {
        let (z, thick) = (POSTS.1, POSTS.2 / 2.0);
        boxed(Vec3::new(x - thick, 0.0, z - thick), Vec3::new(x + thick, 2.6, z + thick))
    }));
    for side in [-1.0, 1.0] {
        let corners = [wall, edge].into_iter().flat_map(|z| {
            [(half, FLOOR), (half, -FOOT), (RAMP, -FOOT), (RAMP, 0.0)]
                .map(|(x, y)| Vec3::new(side * x, y, z))
        });
        let ramp = Collider::convex_hull(&corners.collect::<Vec<_>>());
        parts.extend(ramp.map(|ramp| (Vec3::ZERO, Quat::IDENTITY, ramp)));
    }
    parts
}
