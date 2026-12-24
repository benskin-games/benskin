//! How far the camera is turned away from the back of the bike.

use bevy::prelude::*;

use super::{
    LookSettings, MOUSE_TURN, PITCH_DOWN, PITCH_UP, RETURN_TURN, STICK_TURN, STILL_SECONDS,
    deadzone,
};

/// Seconds the camera takes to reach that speed.
const RETURN_START: f32 = 0.5;
/// How fast the camera slows down near its place behind the bike, per second.
const RETURN_STIFFNESS: f32 = 3.0;
/// The camera is behind the bike when it is this close, in radians.
const BEHIND: f32 = 0.002;

/// What the player asks the camera to do this frame.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct LookInput {
    /// Mouse movement in logical pixels: x to the right, y down.
    pub mouse: Vec2,
    /// Right stick: x to the right, y up.
    pub stick: Vec2,
    /// Whether the look-back button is held.
    pub back: bool,
}

/// How the camera is turned away from behind the bike.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Look {
    pub(super) yaw: f32,
    pub(super) pitch: f32,
    pub(super) quiet: f32,
    pub(super) back: bool,
}

impl Look {
    /// Yaw in radians: positive looks to the right of the bike.
    #[must_use]
    pub fn yaw(&self) -> f32 {
        if self.back { std::f32::consts::PI } else { self.yaw }
    }

    /// The same without a glance back: what is ahead for someone on foot.
    pub(crate) fn aside(&self) -> f32 {
        self.yaw
    }

    /// Pitch in radians: positive looks up.
    #[must_use]
    pub fn pitch(&self) -> f32 {
        if self.back { 0.0 } else { self.pitch }
    }

    /// Whether the look-back button is held.
    #[must_use]
    pub fn back(&self) -> bool {
        self.back
    }

    /// Seconds since the player last looked around.
    #[must_use]
    pub fn quiet(&self) -> f32 {
        self.quiet
    }
}

/// A single frame never turns the camera by more than this many seconds of turning.
const LONGEST_STEP: f32 = 0.25;

/// Turns the camera by what the player asks, in `seconds` since the previous frame.
pub fn step(
    look: Look,
    input: LookInput,
    settings: LookSettings,
    moving: bool,
    seconds: f32,
) -> Look {
    if !seconds.is_finite() || seconds < 0.0 {
        return look;
    }
    let seconds = seconds.min(LONGEST_STEP);
    let speed = settings.valid_speed();
    let mouse = if input.mouse.is_finite() { input.mouse } else { Vec2::ZERO };
    let stick = deadzone(input.stick);
    let up = if settings.invert_vertical { -1.0 } else { 1.0 };
    let mouse_turn = Vec2::new(mouse.x, -mouse.y) * MOUSE_TURN * speed;
    let stick_turn = Vec2::new(stick.x, stick.y) * STICK_TURN * seconds * speed;
    let turn = mouse_turn + stick_turn;
    let turn = if turn.is_finite() { turn } else { Vec2::ZERO };
    if input.back {
        return Look { yaw: look.yaw, pitch: look.pitch, quiet: 0.0, back: true };
    }
    let looking = turn != Vec2::ZERO;
    if looking {
        return Look {
            yaw: wrap_half_turn(look.yaw + turn.x),
            pitch: (look.pitch + turn.y * up).clamp(-PITCH_DOWN, PITCH_UP),
            quiet: 0.0,
            back: false,
        };
    }
    let quiet = look.quiet + seconds;
    let away = Vec2::new(look.yaw, look.pitch);
    let left = if moving && quiet >= STILL_SECONDS {
        drift_back(away, quiet - STILL_SECONDS, seconds * speed)
    } else {
        away
    };
    Look { yaw: left.x, pitch: left.y, quiet, back: false }
}

/// Yaw within half a turn of straight ahead.
pub(crate) fn wrap_half_turn(yaw: f32) -> f32 {
    let half = std::f32::consts::PI;
    (yaw + half).rem_euclid(2.0 * half) - half
}

/// What is left of a look `away` from behind the bike, `waited` seconds after the camera could come
/// back: it starts gently and slows down at the end.
fn drift_back(away: Vec2, waited: f32, seconds: f32) -> Vec2 {
    let distance = away.length();
    if distance <= BEHIND {
        return Vec2::ZERO;
    }
    let start = (waited / RETURN_START).min(1.0);
    let turn = (distance * RETURN_STIFFNESS).min(RETURN_TURN) * start * seconds;
    away * (1.0 - (turn / distance).min(1.0))
}
