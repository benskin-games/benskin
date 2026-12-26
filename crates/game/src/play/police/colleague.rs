//! Where the colleague stands who warns the player about a check, seen from its line.

use benskin_sim::{
    checkpoint::WARNED,
    spots::{COLLEAGUE_BESIDE, Places, Spot},
};
use bevy::prelude::*;

/// Beside a straight road, looking at the player. `side` is that of the officer.
pub(super) fn beside(side: f32) -> Transform {
    let place = Vec3::new(-COLLEAGUE_BESIDE * side, 0.0, WARNED);
    Transform::from_translation(place).looking_to(Vec3::Z, Vec3::Y)
}

/// The same beside the lane of this spot, which may bend. `line` is the line of the check.
pub(super) fn of(places: &Places, spot: &Spot, line: &Transform) -> Transform {
    let Some(((x, z), (right, back))) = places.colleague(spot) else { return beside(spot.side) };
    let to_line = line.rotation.inverse();
    let place = to_line * (Vec3::new(x, 0.0, z) - line.translation.with_y(0.0));
    let way = to_line * Vec3::new(right, 0.0, back);
    Transform::from_translation(place).looking_to(way, Vec3::Y)
}
