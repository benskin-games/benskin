//! How the boats of a fishing village lie.

use benskin_sim::{map::Lot, water::LEVEL};
use bevy::prelude::*;

use super::facing;
use crate::ground::Shape;

/// How deep a boat goes into the water, in metres.
const DRAUGHT: f32 = 0.22;
/// The height of the keel of a boat that floats.
pub(crate) const AFLOAT: f32 = LEVEL - DRAUGHT;

/// Where a boat of this length lies: along the slope of the beach, or as deep in the water as it floats.
pub(super) fn moored(area: &Lot, towards: (f32, f32), length: f32, shape: &Shape) -> Transform {
    let (middle, ahead) = (Vec2::from(area.middle()), Vec2::from(towards));
    let under = |along: f32| {
        let at = middle + ahead * along * length;
        shape.0.height(at.x, at.y).max(AFLOAT)
    };
    // It rests on these two places of its keel. The ends are higher.
    let (front, back) = (under(0.3), under(-0.3));
    let up = (under(0.0) - f32::midpoint(front, back)).max(0.0);
    let pitch = -((front - back) / (0.6 * length)).atan();
    let place = Vec3::new(middle.x, f32::midpoint(front, back) + up, middle.y);
    Transform::from_translation(place).with_rotation(facing(towards) * Quat::from_rotation_x(pitch))
}

#[cfg(test)]
mod tests {
    use benskin_sim::{
        clutter::{Kept, clutter},
        map::Map,
        relief::Relief,
    };

    use super::*;

    #[test]
    fn a_boat_lies_on_the_slope_or_floats_level() {
        let map = Map::first(21);
        let shape = Shape(Relief::of(&map));
        let (mut dry, mut afloat) = (0, 0);
        for Kept { kind, area, towards } in clutter(&map).iter().filter(|it| it.kind.floats()) {
            let (length, (x, z)) = (kind.size().1, area.middle());
            let place = moored(area, *towards, length, &shape);
            let end = |side: f32| place * (Vec3::Z * side * 0.3 * length);
            if map.waters.depth(x, z) > 0.0 {
                afloat += 1;
                assert!((end(1.0).y - end(-1.0).y).abs() < 0.01 && place.translation.y < LEVEL);
            } else {
                dry += 1;
                assert!(end(1.0).y > end(-1.0).y + 0.1, "its front is up on the beach");
                let land = |at: Vec3| shape.0.height(at.x, at.z);
                assert!([end(1.0), end(-1.0)].iter().all(|it| it.y > land(*it) - 0.05));
            }
        }
        assert!(dry >= 8 && afloat >= 5, "{dry} on the beach, {afloat} afloat");
    }
}
