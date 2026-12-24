//! The gamepad, and the device that the hints speak of.

use super::*;

#[test]
fn the_left_stick_steers_and_the_triggers_drive() {
    assert!(!Pad::default().used());
    let rest = Pad {
        left_stick: Vec2::new(0.1, 0.0),
        right_stick: Vec2::new(0.0, 0.12),
        right_trigger: 0.02,
        left_trigger: 0.01,
        look_back: false,
    };
    assert!(!rest.used());
    assert_eq!(rest.controls(), Controls::default());

    let left = Pad { left_stick: Vec2::new(-1.0, 0.0), ..default() };
    assert_eq!(left.controls(), Controls { throttle: 0.0, steer: 1.0 });
    let right = Pad { left_stick: Vec2::new(1.0, 0.0), ..default() };
    assert_eq!(right.controls(), Controls { throttle: 0.0, steer: -1.0 });
    assert!(left.used());

    let go = Pad { right_trigger: 1.0, ..default() };
    assert_eq!(go.controls(), Controls { throttle: 1.0, steer: 0.0 });
    let brake = Pad { left_trigger: 1.0, ..default() };
    assert_eq!(brake.controls(), Controls { throttle: -1.0, steer: 0.0 });
    let half = Pad { right_trigger: 0.5, ..default() };
    assert!(close(half.controls().throttle, (0.5 - TRIGGER_DEADZONE) / (1.0 - TRIGGER_DEADZONE)));
    let both = Pad { right_trigger: 1.0, left_trigger: 1.0, ..default() };
    assert_eq!(both.controls().throttle, 0.0);
    let mostly_brake = Pad { right_trigger: 0.2, left_trigger: 1.0, ..default() };
    assert!(mostly_brake.controls().throttle < 0.0);
    let back = Pad { look_back: true, ..default() };
    assert!(back.used());
}

#[test]
fn pad_reads_the_bevy_axes_and_buttons() {
    use bevy::input::gamepad::{GamepadAxis, GamepadButton, GamepadInput};

    let mut gamepad = Gamepad::default();
    let analog = gamepad.analog_mut();
    analog.set(GamepadInput::Axis(GamepadAxis::LeftStickX), -0.8);
    analog.set(GamepadInput::Axis(GamepadAxis::LeftStickY), 0.4);
    analog.set(GamepadInput::Axis(GamepadAxis::RightStickX), 0.9);
    analog.set(GamepadInput::Axis(GamepadAxis::RightStickY), -0.6);
    analog.set(GamepadInput::Button(GamepadButton::RightTrigger2), 0.7);
    analog.set(GamepadInput::Button(GamepadButton::LeftTrigger2), 0.3);
    gamepad.digital_mut().press(GamepadButton::RightThumb);
    let pad = Pad::read(&gamepad);
    assert!(close(pad.left_stick.x, -0.8) && close(pad.left_stick.y, 0.4));
    assert!(close(pad.right_stick.x, 0.9) && close(pad.right_stick.y, -0.6));
    assert!(close(pad.right_trigger, 0.7) && close(pad.left_trigger, 0.3));
    assert!(pad.look_back);
    assert!(pad.used());
}

#[test]
fn the_hints_follow_the_gesture_devices() {
    assert_eq!(Device::default(), Device::Touch);
    assert!(Device::Touch.gestures() && Device::Touch.shows_hints());
    assert!(Device::Gamepad.gestures() && Device::Gamepad.shows_hints());
    assert!(!Device::Keys.gestures() && !Device::Keys.shows_hints());
}
