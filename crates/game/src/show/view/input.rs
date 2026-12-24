//! What the player presses, from any device.

use benskin_sim::on_foot::{Push, WALKS_UP_TO};
use bevy::{
    input::{gamepad::Gamepad, mouse::AccumulatedMouseMotion, touch::Touches},
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    bike::Controls,
    look::{Captured, Device, LookInput, Pad},
    on_foot::{OnFoot, Steps},
    touch::{self, Halves, OnButtons},
};

/// Held with the throttle, it rides slowly.
pub(super) const SLOW_KEY: KeyCode = KeyCode::ShiftLeft;
/// Slowly enough for a bump, a crowd or a police check: 18 km/h.
pub(super) const SLOW_THROTTLE: f32 = 0.36;
/// Keys that ride, which make the keyboard the device in use.
const RIDING_KEYS: [KeyCode; 8] = [
    KeyCode::ArrowUp,
    KeyCode::ArrowDown,
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
    KeyCode::KeyW,
    KeyCode::KeyS,
    KeyCode::KeyA,
    KeyCode::KeyD,
];
/// What the pad sends, so a new push is told apart from a stick at rest that drifts.
const PAD_STEP: f32 = 0.02;

/// Which devices were used the previous frame, so a new push or key press is seen.
#[derive(Resource, Default)]
pub(super) struct WasUsed {
    pad: Pad,
    keys: bool,
    touch: bool,
}

/// Whether the sticks or triggers moved enough to be the player using the pad.
fn pad_moved(pad: &Pad, before: &Pad) -> bool {
    let far = |now: f32, then: f32| (now - then).abs() > PAD_STEP;
    far(pad.left_stick.x, before.left_stick.x)
        || far(pad.left_stick.y, before.left_stick.y)
        || far(pad.right_stick.x, before.right_stick.x)
        || far(pad.right_stick.y, before.right_stick.y)
        || far(pad.right_trigger, before.right_trigger)
        || far(pad.left_trigger, before.left_trigger)
        || pad.look_back != before.look_back
}

#[allow(clippy::too_many_arguments)]
pub(super) fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    touches: Res<Touches>,
    gamepads: Query<&Gamepad>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
    (halves, on_buttons): (Option<Res<Halves>>, Option<Res<OnButtons>>),
    mut controls: ResMut<Controls>,
    look_input: Option<ResMut<LookInput>>,
    (steps, walkers): (Option<ResMut<Steps>>, Query<(), With<OnFoot>>),
    device: Option<ResMut<Device>>,
    captured: Option<ResMut<Captured>>,
    was_used: Option<ResMut<WasUsed>>,
) {
    let keyboard = keyboard_controls(&keys);
    let halves = halves.map_or_else(Halves::default, |halves| *halves);
    let touching = touches.iter().next().is_some();
    let on_buttons = on_buttons.map(|on_buttons| on_buttons.clone()).unwrap_or_default();
    let fingers = || {
        let riding = touches.iter().filter(|touch| !on_buttons.fingers.contains(&touch.id()));
        riding.map(|touch| {
            let shift = halves.shift(touch.start_position(), window.width());
            (touch.id(), touch.start_position() + shift, touch.position() + shift)
        })
    };
    // A pad with a resting stick that drifts must not take over from the keyboard.
    let pad = gamepads.iter().map(Pad::read).find(Pad::used).unwrap_or_default();
    let pad_active = pad.used();
    let keys_active = keys.any_pressed(RIDING_KEYS);

    let mut captured_now = captured.as_ref().is_some_and(|it| it.0);
    let clicked = window.focused && buttons.just_pressed(MouseButton::Left) && !on_buttons.mouse;
    if captured_now && (keys.just_pressed(KeyCode::Escape) || !window.focused) {
        captured_now = false;
        if let Ok(mut options) = cursor.single_mut() {
            options.grab_mode = CursorGrabMode::None;
            options.visible = true;
        }
    } else if clicked {
        captured_now = true;
        if let Ok(mut options) = cursor.single_mut() {
            options.grab_mode = CursorGrabMode::Locked;
            options.visible = false;
        }
    }
    if let Some(mut captured) = captured {
        captured.0 = captured_now;
    }

    let prev_pad = was_used.as_ref().map_or(pad, |it| it.pad);
    let prev_keys = was_used.as_ref().is_some_and(|it| it.keys);
    let prev_touch = was_used.as_ref().is_some_and(|it| it.touch);
    let pad_new = pad_active && pad_moved(&pad, &prev_pad);
    let keys_new = keys_active && !prev_keys;
    let mouse_moved = captured_now && motion.delta != Vec2::ZERO;
    let current = device.as_ref().map_or(Device::Touch, |device| **device);
    let next = if touching {
        Device::Touch
    } else if pad_new {
        Device::Gamepad
    } else if keys_new || clicked || mouse_moved {
        Device::Keys
    } else if current == Device::Touch && prev_touch && pad_active && !keys_active {
        Device::Gamepad
    } else if keys_active
        && !pad_active
        && (current == Device::Gamepad || (current == Device::Touch && prev_touch))
    {
        Device::Keys
    } else {
        current
    };
    if let Some(mut device) = device
        && *device != next
    {
        *device = next;
    }
    if let Some(mut was_used) = was_used {
        was_used.pad = pad;
        was_used.keys = keys_active;
        was_used.touch = touching;
    }

    let on_foot = !walkers.is_empty();
    if let Some(mut steps) = steps {
        let push = if !on_foot {
            Push::default()
        } else if touching {
            touch::steps(fingers(), window.size())
        } else if next == Device::Gamepad {
            pad.steps()
        } else {
            keyboard_steps(&keys)
        };
        steps.set_if_neq(Steps(push));
    }
    *controls = if on_foot {
        Controls::default()
    } else if touching {
        touch::controls(fingers(), window.size()).unwrap_or(keyboard)
    } else if next == Device::Gamepad {
        pad.controls()
    } else {
        keyboard
    };

    let mouse = if captured_now && motion.delta.is_finite() { motion.delta } else { Vec2::ZERO };
    let pad_looks = next == Device::Gamepad;
    let back =
        (captured_now && buttons.pressed(MouseButton::Middle)) || (pad_looks && pad.look_back);
    if let Some(mut input) = look_input {
        let stick = if pad_looks { pad.right_stick } else { Vec2::ZERO };
        *input = LookInput { mouse, stick, back };
    }
}

pub(super) fn keyboard_controls(keys: &ButtonInput<KeyCode>) -> Controls {
    let axis = |positive: [KeyCode; 2], negative: [KeyCode; 2]| {
        f32::from(i8::from(keys.any_pressed(positive)) - i8::from(keys.any_pressed(negative)))
    };
    let throttle = axis([KeyCode::ArrowUp, KeyCode::KeyW], [KeyCode::ArrowDown, KeyCode::KeyS]);
    let slowly = throttle > 0.0 && keys.pressed(SLOW_KEY);
    Controls {
        throttle: if slowly { SLOW_THROTTLE } else { throttle },
        steer: axis([KeyCode::ArrowLeft, KeyCode::KeyA], [KeyCode::ArrowRight, KeyCode::KeyD]),
    }
}

/// The same keys walk. Shift, which rides slowly, also keeps him from running.
fn keyboard_steps(keys: &ButtonInput<KeyCode>) -> Push {
    let Controls { throttle, steer } = keyboard_controls(keys);
    let push = Vec2::new(-steer, if throttle > 0.0 { 1.0 } else { throttle });
    let most = if keys.pressed(SLOW_KEY) { WALKS_UP_TO } else { 1.0 };
    let push = push.normalize_or_zero() * most;
    Push { right: push.x, ahead: push.y }
}
