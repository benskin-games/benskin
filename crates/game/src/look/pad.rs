//! The sticks and the triggers of a gamepad.

use benskin_sim::on_foot::Push;
use bevy::{
    input::gamepad::{GamepadAxis, GamepadButton},
    prelude::*,
};

use super::STICK_DEADZONE;
use crate::bike::Controls;

pub(super) const TRIGGER_DEADZONE: f32 = 0.05;

/// A stick at rest stretched back to -1..1.
#[must_use]
pub fn deadzone(stick: Vec2) -> Vec2 {
    let rests =
        !stick.is_finite() || (stick.x.abs() <= STICK_DEADZONE && stick.y.abs() <= STICK_DEADZONE);
    if rests {
        return Vec2::ZERO;
    }
    let length = stick.length();
    let stretched = ((length - STICK_DEADZONE) / (1.0 - STICK_DEADZONE)).min(1.0);
    stick / length * stretched
}

/// The sticks and triggers of a gamepad, as numbers.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pad {
    /// Left stick: x to the right, y up, -1 to 1.
    pub left_stick: Vec2,
    /// Right stick: x to the right, y up, -1 to 1.
    pub right_stick: Vec2,
    /// Right trigger, 0 to 1.
    pub right_trigger: f32,
    /// Left trigger, 0 to 1.
    pub left_trigger: f32,
    /// Whether the right stick is pressed.
    pub look_back: bool,
}

impl Pad {
    /// Reads the sticks and triggers of one gamepad.
    #[must_use]
    pub fn read(gamepad: &Gamepad) -> Self {
        let axis =
            |axis: GamepadAxis| gamepad.get(axis).filter(|value| value.is_finite()).unwrap_or(0.0);
        let button = |button: GamepadButton| {
            gamepad.get(button).filter(|value| value.is_finite()).unwrap_or(0.0)
        };
        Self {
            left_stick: Vec2::new(axis(GamepadAxis::LeftStickX), axis(GamepadAxis::LeftStickY)),
            right_stick: Vec2::new(axis(GamepadAxis::RightStickX), axis(GamepadAxis::RightStickY)),
            right_trigger: button(GamepadButton::RightTrigger2),
            left_trigger: button(GamepadButton::LeftTrigger2),
            look_back: gamepad.pressed(GamepadButton::RightThumb),
        }
    }

    /// The bike controls that the left stick and the triggers ask for.
    #[must_use]
    pub fn controls(&self) -> Controls {
        let steer = (-deadzone(self.left_stick).x).clamp(-1.0, 1.0);
        let throttle = (trigger(self.right_trigger) - trigger(self.left_trigger)).clamp(-1.0, 1.0);
        Controls { throttle, steer }
    }

    /// Where the left stick asks the driver to walk.
    #[must_use]
    pub fn steps(&self) -> Push {
        let Vec2 { x, y } = deadzone(self.left_stick);
        Push { right: x, ahead: y }
    }

    /// Whether the player touches the gamepad at all.
    #[must_use]
    pub fn used(&self) -> bool {
        deadzone(self.left_stick) != Vec2::ZERO
            || deadzone(self.right_stick) != Vec2::ZERO
            || trigger(self.right_trigger) > 0.0
            || trigger(self.left_trigger) > 0.0
            || self.look_back
    }
}

/// A trigger at rest stretched back to 0..1.
fn trigger(value: f32) -> f32 {
    if !value.is_finite() {
        return 0.0;
    }
    ((value - TRIGGER_DEADZONE) / (1.0 - TRIGGER_DEADZONE)).clamp(0.0, 1.0)
}
