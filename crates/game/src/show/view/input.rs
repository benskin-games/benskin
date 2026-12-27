//! What the player presses, from any device.

use benskin_sim::on_foot::{Push, WALKS_UP_TO};
use bevy::{
    input::{gamepad::Gamepad, mouse::AccumulatedMouseMotion, touch::Touches},
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    bike::Controls,
    bindings::{Action, Bindings, SLOW_THROTTLE},
    flight::StandAsked,
    look::{Captured, Device, LookInput, Pad},
    on_foot::{OnFoot, Steps},
    touch::{self, Halves, OnButtons},
    turbo::TurboAsked,
};

/// Which devices were used the previous frame, so a new push or key press is seen.
#[derive(Resource, Default)]
pub(super) struct WasUsed {
    pad: Pad,
    keys: bool,
    touch: bool,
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
    (bindings, mut controls): (Res<Bindings>, ResMut<Controls>),
    (turbo, stand): (Option<ResMut<TurboAsked>>, Option<ResMut<StandAsked>>),
    look_input: Option<ResMut<LookInput>>,
    (steps, walkers): (Option<ResMut<Steps>>, Query<(), With<OnFoot>>),
    device: Option<ResMut<Device>>,
    captured: Option<ResMut<Captured>>,
    was_used: Option<ResMut<WasUsed>>,
) {
    let keyboard = keyboard_controls(&keys, &bindings);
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
    let mut pads = gamepads.iter().map(|pad| Pad::read(pad, &bindings));
    let pad = pads.find(Pad::used).unwrap_or_default();
    let pad_active = pad.used();
    let keys_active = Action::RIDES.into_iter().any(|action| bindings.holds_key(&keys, action));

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
    let pad_new = pad_active && pad.moved(&prev_pad);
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
            keyboard_steps(&keys, &bindings)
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
    let asks_turbo = !on_foot
        && (on_buttons.turbo.is_some()
            || bindings.holds_key(&keys, Action::Turbo)
            || (next == Device::Gamepad && pad.turbo));
    let asks_to_stand = !on_foot
        && (on_buttons.stand.is_some()
            || bindings.holds_key(&keys, Action::Stand)
            || (next == Device::Gamepad && pad.stand));
    // The thumb on one of these buttons is the one that accelerates. The brake is stronger.
    if (asks_turbo || on_buttons.stand.is_some()) && controls.throttle >= 0.0 {
        controls.throttle = 1.0;
    }
    if let Some(mut turbo) = turbo {
        turbo.set_if_neq(TurboAsked(asks_turbo));
    }
    if let Some(mut stand) = stand {
        stand.set_if_neq(StandAsked(asks_to_stand));
    }

    let mouse = if captured_now && motion.delta.is_finite() { motion.delta } else { Vec2::ZERO };
    let pad_looks = next == Device::Gamepad;
    let back = (captured_now && buttons.pressed(MouseButton::Middle))
        || (pad_looks && pad.look_back)
        || bindings.holds_key(&keys, Action::LookBack);
    if let Some(mut input) = look_input {
        let stick = if pad_looks { pad.look } else { Vec2::ZERO };
        *input = LookInput { mouse, stick, back };
    }
}

pub(crate) fn keyboard_controls(keys: &ButtonInput<KeyCode>, bindings: &Bindings) -> Controls {
    let held = |action| i8::from(bindings.holds_key(keys, action));
    let throttle = f32::from(held(Action::Accelerate) - held(Action::Brake));
    let slowly = throttle > 0.0 && bindings.holds_key(keys, Action::Slowly);
    Controls {
        throttle: if slowly { SLOW_THROTTLE } else { throttle },
        steer: f32::from(held(Action::SteerLeft) - held(Action::SteerRight)),
    }
}

/// The same keys walk. The key that rides slowly also keeps him from running.
fn keyboard_steps(keys: &ButtonInput<KeyCode>, bindings: &Bindings) -> Push {
    let Controls { throttle, steer } = keyboard_controls(keys, bindings);
    let push = Vec2::new(-steer, if throttle > 0.0 { 1.0 } else { throttle });
    let most = if bindings.holds_key(keys, Action::Slowly) { WALKS_UP_TO } else { 1.0 };
    let push = push.normalize_or_zero() * most;
    Push { right: push.x, ahead: push.y }
}
