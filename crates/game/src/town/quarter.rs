//! What is solid in the quarter of the mosque, where a bike rides through the gate, under the roof
//! of the washing place, and between the two homes of a passage house. The places are those of the
//! models in `benskin-assets`.

use avian3d::prelude::Collider;
use bevy::prelude::*;

use super::arena::solid;

/// The two sides of the gate, each with its barred arch and its room. The wall beside them is thin.
pub(super) fn mosque_gate() -> Vec<(Vec3, Quat, Collider)> {
    let sides = [-1.0f32, 1.0].map(|side| {
        let across = |near: f32, far: f32, (back, front): (f32, f32), top: f32| {
            let (one, other) = (side * near, side * far);
            solid((one.min(other), back), (one.max(other), front), top)
        };
        [
            across(2.2, 6.7, (-0.7, 0.9), 5.0),
            across(6.7, 11.1, (-1.8, 1.4), 3.4),
            across(11.1, 13.6, (-0.4, 0.4), 2.4),
        ]
    });
    sides.into_iter().flatten().collect()
}

/// The posts of the washing place, and its basin.
pub(super) fn mosque_wash() -> Vec<(Vec3, Quat, Collider)> {
    let posts = [-2.6f32, 0.0, 2.6].into_iter().flat_map(|x| [-2.6f32, 0.0, 2.6].map(|z| (x, z)));
    let posts = posts.filter(|at| *at != (0.0, 0.0));
    let mut parts: Vec<_> =
        posts.map(|(x, z)| solid((x - 0.3, z - 0.3), (x + 0.3, z + 0.3), 3.2)).collect();
    parts.push(solid((-0.9, -0.9), (0.9, 0.9), 1.2));
    parts
}

/// Its two homes. The way between them is 2.2 metres wide.
pub(super) fn passage_house() -> Vec<(Vec3, Quat, Collider)> {
    vec![solid((-4.4, -2.95), (-0.15, 2.95), 4.2), solid((2.05, -2.95), (4.4, 2.95), 4.2)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether something this wide gets from the front to the back at this `x`.
    fn lets_through(parts: &[(Vec3, Quat, Collider)], x: f32, wide: f32) -> bool {
        parts.iter().all(|(middle, _, solid)| {
            let half = solid.shape_scaled().compute_local_aabb().half_extents().x;
            (middle.x - x).abs() >= half + wide / 2.0
        })
    }

    #[test]
    fn a_bike_rides_through_the_gate_and_the_passage_and_not_through_their_walls() {
        let (gate, passage) = (mosque_gate(), passage_house());
        assert!(lets_through(&gate, 0.0, 4.0) && lets_through(&passage, 0.95, 2.0));
        assert!(!lets_through(&gate, 4.8, 0.2) && !lets_through(&passage, -2.0, 0.2));
    }

    #[test]
    fn the_basin_stands_in_the_middle_of_the_washing_place() {
        let parts = mosque_wash();
        assert!(!lets_through(&parts, 0.0, 0.2) && lets_through(&parts, 1.6, 1.2));
    }
}
