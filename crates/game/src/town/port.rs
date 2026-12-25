//! What is solid at the port, where a bike rides through the gate and under the cranes. The places are
//! those of the models in `benskin-assets`.

use avian3d::prelude::Collider;
use bevy::prelude::*;

use super::arena::solid;

/// The island on the closed side, the booth in the middle, and what is between them: the arm of the
/// barrier is down. The other lane is open.
pub(super) fn gate() -> Vec<(Vec3, Quat, Collider)> {
    vec![solid((-13.2, -5.7), (-6.9, 5.4), 5.5), solid((-1.4, -5.7), (13.2, 5.4), 5.5)]
}

/// The two pairs of legs of the high crane, with their wheels.
pub(super) fn quay_crane() -> Vec<(Vec3, Quat, Collider)> {
    let leg = |x: f32, z: f32| solid((x - 3.15, z - 0.6), (x + 3.15, z + 0.6), 22.0);
    let stairs = solid((7.2, -7.7), (8.3, -1.4), 5.0);
    [(-6.5, -0.9), (6.5, -0.9), (-6.5, -15.9), (6.5, -15.9)]
        .map(|(x, z)| leg(x, z))
        .into_iter()
        .chain([stairs])
        .collect()
}

/// The two sides of the crane of the yard. A truck gets through between them.
pub(super) fn yard_crane() -> Vec<(Vec3, Quat, Collider)> {
    vec![solid((-13.2, -5.9), (-10.6, 5.9), 5.0), solid((11.0, -5.9), (13.2, 5.9), 5.0)]
}
