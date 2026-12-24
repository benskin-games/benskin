//! The parts of a gamepad that the player can choose.

use benskin_sim::story::Language;
use bevy::prelude::*;

use crate::{
    look::{deadzone, trigger},
    settings_page::in_language,
};

/// One of the two sticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs, reason = "each name says it")]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub(crate) fn stick(self, pad: &Gamepad) -> Vec2 {
        let stick = match self {
            Self::Left => pad.left_stick(),
            Self::Right => pad.right_stick(),
        };
        if stick.is_finite() { stick } else { Vec2::ZERO }
    }
}

/// Where a stick is pushed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs, reason = "each name says it")]
pub enum Toward {
    Up,
    Down,
    Left,
    Right,
}

/// A button or a trigger, or one direction of a stick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs, reason = "each name says it")]
pub enum PadPart {
    Button(GamepadButton),
    Stick(Side, Toward),
}

/// A stick pushed this far is down, as a button is.
const DOWN: f32 = 0.5;

impl PadPart {
    /// Every part but Start, which always opens the settings.
    pub(crate) const ALL: [Self; 23] = {
        use GamepadButton::*;
        [
            Self::Button(South),
            Self::Button(East),
            Self::Button(West),
            Self::Button(North),
            Self::Button(LeftTrigger),
            Self::Button(RightTrigger),
            Self::Button(LeftTrigger2),
            Self::Button(RightTrigger2),
            Self::Button(Select),
            Self::Button(LeftThumb),
            Self::Button(RightThumb),
            Self::Button(DPadUp),
            Self::Button(DPadDown),
            Self::Button(DPadLeft),
            Self::Button(DPadRight),
            Self::Stick(Side::Left, Toward::Up),
            Self::Stick(Side::Left, Toward::Down),
            Self::Stick(Side::Left, Toward::Left),
            Self::Stick(Side::Left, Toward::Right),
            Self::Stick(Side::Right, Toward::Up),
            Self::Stick(Side::Right, Toward::Down),
            Self::Stick(Side::Right, Toward::Left),
            Self::Stick(Side::Right, Toward::Right),
        ]
    };

    /// How far it is pushed, from 0 at rest to 1.
    pub(crate) fn push(self, pad: &Gamepad) -> f32 {
        match self {
            Self::Button(button) => trigger(pad.get(button).unwrap_or(0.0)),
            Self::Stick(side, toward) => {
                let Vec2 { x, y } = deadzone(side.stick(pad));
                match toward {
                    Toward::Up => y,
                    Toward::Down => -y,
                    Toward::Left => -x,
                    Toward::Right => x,
                }
                .clamp(0.0, 1.0)
            }
        }
    }

    pub(crate) fn is_down(self, pad: &Gamepad) -> bool {
        match self {
            Self::Button(button) => pad.pressed(button),
            Self::Stick(..) => self.push(pad) > DOWN,
        }
    }

    pub(super) fn stick(self) -> Option<Side> {
        match self {
            Self::Button(_) => None,
            Self::Stick(side, _) => Some(side),
        }
    }

    /// Its name in the saved text, which must never change.
    pub(super) fn saved_name(self) -> String {
        match self {
            Self::Button(button) => format!("{button:?}"),
            Self::Stick(side, toward) => format!("{side:?}Stick{toward:?}"),
        }
    }

    pub(super) fn from_saved(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|part| part.saved_name() == name)
    }

    /// Its name. The four buttons are named by their place, because each maker prints other signs.
    pub(crate) fn name(self, language: Language) -> &'static str {
        use GamepadButton::*;
        let (french, english) = match self {
            Self::Button(South) => ("Bouton bas", "Lower button"),
            Self::Button(East) => ("Bouton droit", "Right button"),
            Self::Button(West) => ("Bouton gauche", "Left button"),
            Self::Button(North) => ("Bouton haut", "Upper button"),
            Self::Button(LeftTrigger) => ("LB / L1", "LB / L1"),
            Self::Button(RightTrigger) => ("RB / R1", "RB / R1"),
            Self::Button(LeftTrigger2) => ("LT / L2", "LT / L2"),
            Self::Button(RightTrigger2) => ("RT / R2", "RT / R2"),
            Self::Button(Select) => ("Select", "Select"),
            Self::Button(LeftThumb) => ("Clic stick G", "L stick press"),
            Self::Button(RightThumb) => ("Clic stick D", "R stick press"),
            Self::Button(DPadUp) => ("Croix haut", "Cross up"),
            Self::Button(DPadDown) => ("Croix bas", "Cross down"),
            Self::Button(DPadLeft) => ("Croix gauche", "Cross left"),
            Self::Button(DPadRight) => ("Croix droite", "Cross right"),
            Self::Button(_) => ("?", "?"),
            Self::Stick(Side::Left, Toward::Up) => ("Stick G haut", "L stick up"),
            Self::Stick(Side::Left, Toward::Down) => ("Stick G bas", "L stick down"),
            Self::Stick(Side::Left, Toward::Left) => ("Stick G gauche", "L stick left"),
            Self::Stick(Side::Left, Toward::Right) => ("Stick G droite", "L stick right"),
            Self::Stick(Side::Right, Toward::Up) => ("Stick D haut", "R stick up"),
            Self::Stick(Side::Right, Toward::Down) => ("Stick D bas", "R stick down"),
            Self::Stick(Side::Right, Toward::Left) => ("Stick D gauche", "R stick left"),
            Self::Stick(Side::Right, Toward::Right) => ("Stick D droite", "R stick right"),
        };
        in_language(language, french, english)
    }
}
