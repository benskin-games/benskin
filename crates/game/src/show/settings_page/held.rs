//! What holds the buttons of the ride while the other thumb rides on.

use bevy::{input::touch::Touches, prelude::*};

use super::Press;
use crate::touch::{MOUSE, OnButtons};

/// Remembers what holds a button of the ride: the lamp, the turbo, standing or a kick.
pub(super) fn hold(
    on: &mut OnButtons,
    touches: &Touches,
    buttons: &ButtonInput<MouseButton>,
    clicked: Option<Vec2>,
    part_at: impl Fn(Vec2) -> Option<Press>,
) {
    let holds = |id| match id {
        MOUSE => buttons.pressed(MouseButton::Left),
        finger => touches.get_pressed(finger).is_some(),
    };
    on.fingers.retain(|finger| holds(*finger));
    on.turbo = on.turbo.filter(|id| holds(*id));
    on.stand = on.stand.filter(|id| holds(*id));
    on.mouse = false;
    let landed = touches.iter_just_pressed().map(|touch| (touch.id(), touch.position()));
    for (id, at) in landed.chain(clicked.map(|at| (MOUSE, at))) {
        let part = part_at(at);
        if !matches!(part, Some(Press::Lamp | Press::Turbo | Press::Stand | Press::Kick)) {
            continue;
        }
        match id {
            MOUSE => on.mouse = true,
            finger => on.fingers.push(finger),
        }
        match part {
            Some(Press::Turbo) => on.turbo = Some(id),
            Some(Press::Stand) => on.stand = Some(id),
            _ => {}
        }
    }
}
