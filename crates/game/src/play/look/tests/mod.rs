use std::f32::consts::PI;

use super::*;
use super::{
    pad::TRIGGER_DEADZONE,
    settings::{FASTEST_SPEED, SLOWEST_SPEED},
};
use crate::{bike::Controls, bindings::Bindings};

mod back;
mod pad;
mod settings;

const FRAME: f32 = 1.0 / 60.0;

fn look_right(pixels: f32) -> Look {
    step(
        Look::default(),
        LookInput { mouse: Vec2::new(pixels, 0.0), ..default() },
        LookSettings::NORMAL,
        true,
        FRAME,
    )
}

fn turning(look: Look, seconds: f32, moving: bool) -> Look {
    step(look, LookInput::default(), LookSettings::NORMAL, moving, seconds)
}

fn close(one: f32, other: f32) -> bool {
    (one - other).abs() < 1e-4
}

#[test]
fn mouse_right_looks_right_and_mouse_up_looks_up() {
    let right = look_right(100.0);
    assert!(close(right.yaw(), 100.0 * MOUSE_TURN), "yaw is {}", right.yaw());
    assert_eq!(right.pitch(), 0.0);

    let up = step(
        Look::default(),
        LookInput { mouse: Vec2::new(0.0, -100.0), ..default() },
        LookSettings::NORMAL,
        true,
        FRAME,
    );
    assert!(close(up.pitch(), 100.0 * MOUSE_TURN), "pitch is {}", up.pitch());
    assert_eq!(up.yaw(), 0.0);

    let down = step(
        Look::default(),
        LookInput { mouse: Vec2::new(0.0, 100.0), ..default() },
        LookSettings::NORMAL,
        true,
        FRAME,
    );
    assert!(down.pitch() < 0.0);
}

#[test]
fn the_stick_turns_the_camera_with_time() {
    let turned = step(
        Look::default(),
        LookInput { stick: Vec2::new(1.0, 0.0), ..default() },
        LookSettings::NORMAL,
        true,
        0.1,
    );
    assert!(close(turned.yaw(), STICK_TURN * 0.1), "yaw is {}", turned.yaw());
    let up = step(
        Look::default(),
        LookInput { stick: Vec2::new(0.0, 1.0), ..default() },
        LookSettings::NORMAL,
        true,
        0.1,
    );
    assert!(close(up.pitch(), STICK_TURN * 0.1), "pitch is {}", up.pitch());
}

#[test]
fn a_resting_stick_does_not_turn_the_camera() {
    let resting = step(
        Look::default(),
        LookInput { stick: Vec2::new(0.1, -0.12), ..default() },
        LookSettings::NORMAL,
        true,
        FRAME,
    );
    assert_eq!(resting.yaw(), 0.0);
    assert_eq!(resting.pitch(), 0.0);
    assert_eq!(deadzone(Vec2::new(0.1, 0.0)), Vec2::ZERO);
    assert!(close(deadzone(Vec2::new(0.575, 0.0)).x, 0.5));
    assert!((deadzone(Vec2::new(1.0, 0.0)) - Vec2::X).length() < 1e-5);
    assert!((deadzone(Vec2::new(0.6, 0.8)).length() - 1.0).abs() < 1e-5);
    assert_eq!(deadzone(Vec2::new(f32::NAN, 1.0)), Vec2::ZERO);
}

#[test]
fn pitch_never_turns_past_its_limits() {
    let mut look = Look::default();
    for _ in 0..100 {
        look = step(
            look,
            LookInput { stick: Vec2::new(0.0, 1.0), ..default() },
            LookSettings::NORMAL,
            true,
            0.1,
        );
    }
    assert_eq!(look.pitch(), PITCH_UP);
    for _ in 0..100 {
        look = step(
            look,
            LookInput { stick: Vec2::new(0.0, -1.0), ..default() },
            LookSettings::NORMAL,
            true,
            0.1,
        );
    }
    assert_eq!(look.pitch(), -PITCH_DOWN);
}

#[test]
fn yaw_stays_within_half_a_turn() {
    let turned = look_right(10_000.0);
    let expected = (10_000.0 * MOUSE_TURN + PI).rem_euclid(2.0 * PI) - PI;
    assert!(close(turned.yaw(), expected), "{} is not {expected}", turned.yaw());
    assert!((-PI..=PI).contains(&turned.yaw()));
    let twice = step(
        look_right(100.0),
        LookInput { mouse: Vec2::new(100.0, 0.0), ..default() },
        LookSettings::NORMAL,
        true,
        FRAME,
    );
    assert!(close(twice.yaw(), 200.0 * MOUSE_TURN));
}

#[test]
fn nonsense_input_is_ignored() {
    let turned = look_right(100.0);
    let same = step(
        turned,
        LookInput {
            mouse: Vec2::new(f32::NAN, f32::INFINITY),
            stick: Vec2::new(f32::NAN, 9.0),
            ..default()
        },
        LookSettings::NORMAL,
        true,
        0.1,
    );
    assert!(close(same.yaw(), turned.yaw()) || same.quiet() >= STILL_SECONDS);
    assert!(same.yaw().is_finite() && same.pitch().is_finite());

    let still = step(turned, LookInput::default(), LookSettings::NORMAL, true, f32::NAN);
    assert_eq!(still, turned);
    let backwards = step(turned, LookInput::default(), LookSettings::NORMAL, true, -1.0);
    assert_eq!(backwards, turned);
    let stuck = step(
        Look::default(),
        LookInput { stick: Vec2::new(1.0, 0.0), ..default() },
        LookSettings::NORMAL,
        true,
        10.0,
    );
    assert!(close(stuck.yaw(), STICK_TURN * 0.25), "yaw is {}", stuck.yaw());
}
