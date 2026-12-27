//! The page where the player changes the keys and the buttons. It opens from [the overview](super::overview)
//! and goes back to it. The ride goes on behind it, as behind the settings.

use bevy::prelude::*;

use super::{Press, input::drive};
use crate::bindings::Action;

mod editor;
mod layout;

use editor::{Editor, edit, learn};
use layout::{build, fit, write};

/// The actions of each part of the page. The lowest phone has room for five rows.
const PARTS: [&[Action]; 4] = {
    use Action::{
        Accelerate, Brake, Camera, ChangeSeat, Guard, Horn, Kick, Lamp, LookBack, Map, Mend,
        Overview, Photo, Settings, Sleep, Slowly, SteerLeft, SteerRight, Turbo,
    };
    [
        &[Accelerate, Brake, SteerLeft, SteerRight, Slowly],
        &[Horn, LookBack, Lamp, Turbo],
        &[Kick, ChangeSeat, Mend, Guard, Sleep],
        &[Camera, Map, Photo, Settings, Overview],
    ]
};

/// The first part for a player who shifts the gears. No phone has it, so there is room for more rows.
const WITH_GEARS: &[Action] = {
    use Action::{Accelerate, Brake, GearDown, GearUp, Slowly, SteerLeft, SteerRight};
    &[Accelerate, Brake, SteerLeft, SteerRight, Slowly, GearUp, GearDown]
};

/// The second part with the one action that is not in [`Action::ALL`].
const WITH_STANDING: &[Action] = {
    use Action::{Horn, Lamp, LookBack, Stand, Turbo};
    &[Horn, LookBack, Lamp, Turbo, Stand]
};

/// The actions of this part, for a player who shifts the gears or not.
fn part_of(part: usize, gears: bool) -> &'static [Action] {
    match part {
        0 if gears => WITH_GEARS,
        1 => WITH_STANDING,
        _ => PARTS[part],
    }
}

/// A press that this page answers, or [the choice of a game](super::title).
#[derive(Message, Debug, Clone, Copy)]
pub(super) struct OnControls(pub(super) Press);

pub(super) fn add(app: &mut App) {
    app.init_resource::<Editor>()
        .add_message::<OnControls>()
        .add_systems(Startup, build)
        // The key that the player gives to an action does nothing else in this frame.
        .add_systems(PreUpdate, (learn, edit).chain().in_set(super::PageInput).after(drive))
        .add_systems(Update, (fit, write));
}

#[cfg(test)]
mod tests;
