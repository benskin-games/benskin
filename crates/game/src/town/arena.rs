//! What is solid at the stadium, where a bike rides through the gate and into a goal. The places are
//! those of the models in `benskin-assets`.

use avian3d::prelude::Collider;
use bevy::prelude::*;

use super::FOOT;

/// A box from one corner to the other one, seen from above, up to this height.
pub(super) fn solid(low: (f32, f32), high: (f32, f32), top: f32) -> (Vec3, Quat, Collider) {
    let (low, high) = (Vec3::new(low.0, -FOOT, low.1), Vec3::new(high.0, top, high.1));
    let size = high - low;
    ((low + high) / 2.0, Quat::IDENTITY, Collider::cuboid(size.x, size.y, size.z))
}

/// The two booths, and the leaves of the open gate behind them.
pub(super) fn gate() -> Vec<(Vec3, Quat, Collider)> {
    let sides = [-1.0f32, 1.0].map(|side| {
        let across =
            |near: f32, far: f32| ((side * near).min(side * far), (side * near).max(side * far));
        let ((booth, wall), (leaf, hinge)) = (across(3.6, 6.9), across(3.4, 3.6));
        [solid((booth, -0.35), (wall, 2.65), 3.5), solid((leaf, -3.1), (hinge, -0.35), 2.6)]
    });
    sides.into_iter().flatten().collect()
}

/// The net, on both sides and behind. The ball and a bike go in at the front.
pub(super) fn goal() -> Vec<(Vec3, Quat, Collider)> {
    vec![
        solid((-3.8, -1.0), (-3.65, 0.95), 2.3),
        solid((3.65, -1.0), (3.8, 0.95), 2.3),
        solid((-3.65, -1.0), (3.65, -0.7), 1.6),
    ]
}

/// The mast on its block of concrete.
pub(super) fn mast() -> Vec<(Vec3, Quat, Collider)> {
    vec![solid((-0.6, -0.8), (0.6, 0.3), 0.4), solid((-0.3, -0.5), (0.3, 0.1), 22.0)]
}
