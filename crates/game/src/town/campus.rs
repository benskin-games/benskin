//! What is solid at the university, where a bike rides through the gate and under the round roofs.
//! The places are those of the models in `benskin-assets`.

use avian3d::prelude::Collider;
use bevy::prelude::*;

use super::FOOT;

/// A box from one corner to the other one.
fn solid(low: (f32, f32), high: (f32, f32), top: f32) -> (Vec3, Quat, Collider) {
    let (low, high) = (Vec3::new(low.0, -FOOT, low.1), Vec3::new(high.0, top, high.1));
    let size = high - low;
    ((low + high) / 2.0, Quat::IDENTITY, Collider::cuboid(size.x, size.y, size.z))
}

/// The gate: the wall in the left, the two legs, and the house of the guard.
pub(super) fn gate() -> Vec<(Vec3, Quat, Collider)> {
    vec![
        solid((-12.3, -0.25), (-6.1, 0.15), 2.9),
        solid((-6.15, -0.8), (-4.0, 0.7), 10.0),
        solid((5.3, -0.8), (7.5, 0.7), 10.0),
        solid((7.55, -2.45), (12.4, 2.35), 3.6),
    ]
}

/// The foot of each round roof, with the bench around it.
pub(super) fn benches() -> Vec<(Vec3, Quat, Collider)> {
    /// Half the width of a bench, and its height.
    const BENCH: (f32, f32) = (1.27, 0.6);
    [(-2.3, 1.0), (2.5, 1.3), (0.7, -2.6)]
        .map(|(x, z)| {
            let bench = Collider::cylinder(BENCH.0, BENCH.1 + FOOT);
            (Vec3::new(x, (BENCH.1 - FOOT) / 2.0, z), Quat::IDENTITY, bench)
        })
        .to_vec()
}
