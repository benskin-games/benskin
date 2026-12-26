//! How an arm or a leg bends to reach a place: two bones with a hinge between them.

use bevy::prelude::*;

/// Turns the two bones of a limb, from the hip over the knee to the ankle, or from the shoulder over the
/// elbow to the hand. It goes `from_to` these two ends, and its hinge points to `points` where it
/// pointed to `bent` before; both are square to the way between the ends. Returns the turn of each bone.
///
/// Both bones turn with the hinge, or the cloth around it would wring.
pub(crate) fn bend(
    [hip, knee, ankle]: [Vec3; 3],
    bent: Vec3,
    [from, to]: [Vec3; 2],
    points: Vec3,
) -> [Quat; 2] {
    let (upper, lower) = (hip.distance(knee), knee.distance(ankle));
    let reach = to - from;
    let far = reach.length();
    let along = (far * far + upper * upper - lower * lower) / (2.0 * far);
    let out = (upper * upper - along * along).max(0.0).sqrt();
    let new_knee = from + reach / far * along + points * out;
    let (hinge, new_hinge) = ((ankle - hip).cross(bent), reach.cross(points));
    let turn = |from: Vec3, to: Vec3| facing(to, new_hinge) * facing(from, hinge).inverse();
    [turn(knee - hip, new_knee - from), turn(ankle - knee, to - new_knee)]
}

/// The turn that brings `y` along a bone, and `x` along the hinge.
fn facing(bone: Vec3, hinge: Vec3) -> Quat {
    let y = bone.normalize();
    let x = hinge.reject_from_normalized(y).normalize();
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}
