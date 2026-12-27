//! Turns one bone of a model after its clip has moved it.

use bevy::prelude::*;

/// Turns a bone of `model`. `turned` gets the way in which the bone lies now, seen from the model, and
/// says how it shall lie.
pub(crate) fn turn(
    (model, bone): (Entity, Entity),
    parents: &Query<&ChildOf>,
    places: &mut Query<&mut Transform>,
    turned: impl FnOnce(Quat) -> Quat,
) {
    // The turn of what holds this bone, seen from the model.
    let holder = parents
        .iter_ancestors(bone)
        .take_while(|&part| part != model)
        .filter_map(|part| places.get(part).ok())
        .fold(Quat::IDENTITY, |turn, part| part.rotation * turn)
        .normalize();
    if let Ok(mut bone) = places.get_mut(bone) {
        // The files round their turns. Without this, the bone and all it holds would grow.
        bone.rotation = (holder.inverse() * turned(holder * bone.rotation)).normalize();
    }
}

/// Moves a bone that lies along its own `y` this share of the way to another direction.
pub(crate) fn towards(now: Quat, way: Vec3, share: f32) -> Quat {
    Quat::IDENTITY.slerp(Quat::from_rotation_arc(now * Vec3::Y, way), share) * now
}
