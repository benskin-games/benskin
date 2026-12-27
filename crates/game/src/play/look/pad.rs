//! What the player does with a gamepad.

use benskin_sim::on_foot::{Push, WALKS_UP_TO};
use bevy::prelude::*;

use super::STICK_DEADZONE;
use crate::{
    bike::Controls,
    bindings::{Action, Bindings, SLOW_THROTTLE, Side},
};

/// What a gamepad sends, so a new push is told apart from a stick at rest that drifts.
const PAD_STEP: f32 = 0.02;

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

/// What the player does with a gamepad, as numbers.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pad {
    /// How far the player accelerates, 0 to 1.
    pub accelerate: f32,
    /// How far the player brakes, 0 to 1.
    pub brake: f32,
    /// How far the player steers to the left, 0 to 1.
    pub left: f32,
    /// How far the player steers to the right, 0 to 1.
    pub right: f32,
    /// Whether the player rides or walks slowly.
    pub slowly: bool,
    /// Whether the player holds the turbo.
    pub turbo: bool,
    /// Whether the player makes the driver stand on the footrests.
    pub stand: bool,
    /// The stick that walks: x to the right, y up, -1 to 1.
    pub walk: Vec2,
    /// The stick that looks around, the same way.
    pub look: Vec2,
    /// Whether the player looks back.
    pub look_back: bool,
}

impl Pad {
    /// Reads what one gamepad does with these controls.
    #[must_use]
    pub fn read(gamepad: &Gamepad, bindings: &Bindings) -> Self {
        let push = |action| bindings.push(gamepad, action);
        let stick = |side: Option<Side>| side.map_or(Vec2::ZERO, |side| side.stick(gamepad));
        let mut pad = Self {
            accelerate: push(Action::Accelerate),
            brake: push(Action::Brake),
            left: push(Action::SteerLeft),
            right: push(Action::SteerRight),
            slowly: bindings.pushes(gamepad, Action::Slowly),
            turbo: bindings.pushes(gamepad, Action::Turbo),
            stand: bindings.pushes(gamepad, Action::Stand),
            walk: stick(bindings.steers_with()),
            look: stick(bindings.looks_with()),
            look_back: bindings.pushes(gamepad, Action::LookBack),
        };
        if bindings.steers_with().is_none() {
            // Buttons that ride also walk, as the keys do.
            pad.walk = Vec2::new(pad.right - pad.left, pad.accelerate - pad.brake);
        }
        pad
    }

    /// The bike controls that the gamepad asks for.
    #[must_use]
    pub fn controls(&self) -> Controls {
        let throttle = self.accelerate - self.brake;
        let most = if self.slowly { SLOW_THROTTLE } else { 1.0 };
        Controls { throttle: throttle.min(most), steer: self.left - self.right }
    }

    /// Where the gamepad asks the driver to walk.
    #[must_use]
    pub fn steps(&self) -> Push {
        let most = if self.slowly { WALKS_UP_TO } else { 1.0 };
        let Vec2 { x, y } = deadzone(self.walk).clamp_length_max(most);
        Push { right: x, ahead: y }
    }

    /// Whether the player touches the gamepad at all.
    #[must_use]
    pub fn used(&self) -> bool {
        self.pushes().into_iter().any(|push| push > 0.0)
            || deadzone(self.walk) != Vec2::ZERO
            || deadzone(self.look) != Vec2::ZERO
            || self.slowly
            || self.turbo
            || self.stand
            || self.look_back
    }

    /// Whether the player moved something since `before`, further than a stick at rest drifts.
    #[must_use]
    pub fn moved(&self, before: &Self) -> bool {
        let far = |now: f32, then: f32| (now - then).abs() > PAD_STEP;
        let turned = |now: Vec2, then: Vec2| far(now.x, then.x) || far(now.y, then.y);
        self.pushes().into_iter().zip(before.pushes()).any(|(now, then)| far(now, then))
            || turned(self.walk, before.walk)
            || turned(self.look, before.look)
            || self.held() != before.held()
    }

    fn held(&self) -> [bool; 4] {
        [self.slowly, self.turbo, self.stand, self.look_back]
    }

    fn pushes(&self) -> [f32; 4] {
        [self.accelerate, self.brake, self.left, self.right]
    }
}

/// A trigger at rest stretched back to 0..1.
pub(crate) fn trigger(value: f32) -> f32 {
    if !value.is_finite() {
        return 0.0;
    }
    ((value - TRIGGER_DEADZONE) / (1.0 - TRIGGER_DEADZONE)).clamp(0.0, 1.0)
}
