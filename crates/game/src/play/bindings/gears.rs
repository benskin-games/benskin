//! The buttons of a player who shifts the gears. Every button of a gamepad already does something, so the
//! gears take two from actions that rarely matter during a ride.

use bevy::prelude::*;

use super::{Action, Bindings, PadPart};

/// What a gamepad does at the first start of a player who shifts, where it differs from
/// [the usual](Action::first).
const WITH_GEARS: [(Action, Option<GamepadButton>); 6] = [
    (Action::GearUp, Some(GamepadButton::RightTrigger)),
    (Action::GearDown, Some(GamepadButton::LeftTrigger)),
    (Action::Kick, Some(GamepadButton::DPadRight)),
    (Action::Sleep, Some(GamepadButton::DPadDown)),
    // The settings open this one too.
    (Action::Overview, None),
    (Action::Photo, None),
];

impl Bindings {
    /// The controls with the gamepad of a player who shifts, or who no longer does. `None` when nothing
    /// changes: a gamepad that the player arranged stays as it is.
    pub(crate) fn suited_to_gears(&self, manual: bool) -> Option<Self> {
        let usual = Self::default().pads;
        let mut with_gears = usual;
        for (action, button) in WITH_GEARS {
            with_gears[action as usize] = button.map(PadPart::Button);
        }
        let (from, to) = if manual { (usual, with_gears) } else { (with_gears, usual) };
        (self.pads == from).then(|| Self { pads: to, ..self.clone() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::{Column, Input};

    #[test]
    fn a_gamepad_that_the_player_arranged_stays_as_it_is() {
        let mut arranged = Bindings::default();
        assert!(arranged.suited_to_gears(true).is_some());
        let button = Input::Pad(PadPart::Button(GamepadButton::DPadUp));
        arranged.put(Action::Kick, Column::Pad, button);
        assert!(arranged.suited_to_gears(true).is_none());
        assert!(arranged.suited_to_gears(false).is_none());
    }
}
