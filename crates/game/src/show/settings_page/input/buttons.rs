//! What the keyboard and the gamepads ask of each page.

use bevy::prelude::*;

use super::{Ask, Press};
use crate::{
    bindings::{Action, Bindings},
    settings_page::{
        Page, bar,
        night::{self, NightAsk},
        page::Shows,
        rows::Row,
        title,
    },
};

/// What the keyboard and the gamepads ask.
pub(super) fn ask_of_buttons(
    page: &Page,
    bindings: &Bindings,
    keys: &ButtonInput<KeyCode>,
    pads: &[&Gamepad],
) -> Option<Ask> {
    use GamepadButton::{
        DPadDown, DPadLeft, DPadRight, DPadUp, East, LeftTrigger, RightTrigger, Select, South,
        Start, West,
    };
    use KeyCode::{
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Enter, Escape, KeyA, KeyB, KeyD, KeyS, KeyW,
        Space, Tab as TabKey,
    };

    let asks = |pressed: &[KeyCode], buttons: &[GamepadButton]| {
        keys.any_just_pressed(pressed.iter().copied())
            || pads.iter().any(|pad| pad.any_just_pressed(buttons.iter().copied()))
    };
    let turn = || {
        if asks(&[ArrowRight, KeyD], &[DPadRight]) {
            Some(Ask::Turn { forward: true })
        } else {
            asks(&[ArrowLeft, KeyA], &[DPadLeft]).then_some(Ask::Turn { forward: false })
        }
    };
    let closes = |pressed, buttons| asks(pressed, buttons).then_some(Ask::Press(Press::Close));
    // Each page looks at its own keys first, so that a key of the player never shuts them in.
    let wants = |action| bindings.asks(action, keys, pads.iter().copied());
    let opens = |action, press| wants(action).then_some(Ask::Press(press));
    match page.shows {
        Shows::FirstStart => closes(&[Enter, Space], &[Start, South])
            .or_else(turn)
            .or_else(|| asks(&[Escape], &[Select]).then_some(Ask::Press(Press::Open)))
            .or_else(|| opens(Action::Settings, Press::Open)),
        Shows::Night => night::ask_of_buttons(asks).map(Ask::Press),
        Shows::Bar => bar::ask_of_buttons(asks).map(Ask::Press),
        Shows::Title => title::ask_of_buttons(asks).map(Ask::Press),
        Shows::Photo if asks(&[Enter], &[South]) => Some(Ask::Press(Press::Shoot)),
        Shows::Photo if asks(&[KeyB], &[West]) => Some(Ask::Press(Press::HideButtons)),
        Shows::Photo => {
            closes(&[Escape], &[East, Start]).or_else(|| opens(Action::Photo, Press::Close))
        }
        Shows::Counter if asks(&[ArrowDown, KeyS, ArrowUp, KeyW], &[DPadDown, DPadUp]) => {
            Some(Ask::OtherPay)
        }
        Shows::Counter if asks(&[Enter], &[South]) => Some(Ask::Pay),
        Shows::Counter => closes(&[Escape], &[Start, East])
            .or_else(turn)
            .or_else(|| opens(Action::Settings, Press::Close)),
        Shows::Ride if wants(Action::Camera) => Some(Ask::NextCamera),
        Shows::Ride => (asks(&[Escape], &[Start]).then_some(Ask::Press(Press::Open)))
            .or_else(|| RIDING.iter().find_map(|(action, press)| opens(*action, *press))),
        Shows::Map if asks(&[], &[Start]) => Some(Ask::Press(Press::Open)),
        Shows::Map => closes(&[Escape, Enter], &[East])
            .or_else(|| opens(Action::Map, Press::Close))
            .or_else(|| opens(Action::Settings, Press::Open))
            .or_else(|| wants(Action::Camera).then_some(Ask::NextCamera)),
        Shows::Overview if asks(&[Enter], &[South]) => Some(Ask::Press(Press::ChangeControls)),
        Shows::Overview if asks(&[ArrowRight, KeyD, TabKey], &[DPadRight, RightTrigger]) => {
            Some(Ask::OtherSheet { forward: true })
        }
        Shows::Overview if asks(&[ArrowLeft, KeyA], &[DPadLeft, LeftTrigger]) => {
            Some(Ask::OtherSheet { forward: false })
        }
        Shows::Overview => closes(&[Escape], &[Start, East])
            .or_else(|| opens(Action::Overview, Press::Close))
            .or_else(|| opens(Action::Settings, Press::Close)),
        Shows::Controls => None, // It reads the keys itself.
        Shows::Settings if asks(&[ArrowDown, KeyS], &[DPadDown]) => Some(Ask::Down(1)),
        Shows::Settings if asks(&[ArrowUp, KeyW], &[DPadUp]) => Some(Ask::Down(Row::ALL.len() - 1)),
        Shows::Settings if asks(&[TabKey], &[RightTrigger]) => {
            Some(Ask::OtherTab { forward: true })
        }
        Shows::Settings if asks(&[], &[LeftTrigger]) => Some(Ask::OtherTab { forward: false }),
        Shows::Settings if Row::ALL[page.chosen] == Row::Controls && asks(&[Enter], &[South]) => {
            Some(Ask::Turn { forward: true })
        }
        Shows::Settings => closes(&[Escape, Enter], &[Start, East])
            .or_else(turn)
            .or_else(|| opens(Action::Settings, Press::Close))
            .or_else(|| wants(Action::Camera).then_some(Ask::NextCamera)),
    }
}

/// What the actions of the ride press.
const RIDING: [(Action, Press); 10] = [
    (Action::Map, Press::OpenMap),
    (Action::Photo, Press::OpenPhoto),
    (Action::Lamp, Press::Lamp),
    (Action::Kick, Press::Kick),
    (Action::ChangeSeat, Press::ChangeSeat),
    (Action::Mend, Press::Mend),
    (Action::Guard, Press::Guard),
    (Action::Sleep, Press::Night(NightAsk::Open)),
    (Action::Settings, Press::Open),
    (Action::Overview, Press::OpenOverview),
];
