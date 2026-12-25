//! The button of the turbo.

use benskin::bindings::{Action, PadPart};
use benskin::bindings::{Bindings, Column, Input};

use super::*;

fn throttle(app: &App) -> f32 {
    app.world().resource::<Controls>().throttle
}

fn pushes(app: &App) -> bool {
    app.world().resource::<Turbo>().0.is_on()
}

#[test]
fn a_thumb_on_the_button_accelerates_with_the_turbo_while_the_other_one_steers() {
    let mut app = new_app();
    let (at, visible) = button(&mut app, Press::Turbo);
    assert!(visible && SCREEN.x - at.x > 72.0 && SCREEN.y - at.y > 28.0, "{at}");
    let thumb = Vec2::new(200.0, 300.0);
    finger(&mut app, 2, TouchPhase::Started, thumb);
    finger(&mut app, 2, TouchPhase::Moved, thumb - Vec2::X * 80.0);
    touch(&mut app, TouchPhase::Started, at);
    frames(&mut app, 10);
    assert!(pushes(&app) && app.world().resource::<Controls>().steer > 0.0);
    assert_eq!(throttle(&app), 1.0);
    touch(&mut app, TouchPhase::Ended, at);
    frames(&mut app, 3);
    assert_eq!((pushes(&app), throttle(&app)), (false, 0.0));
}

#[test]
fn the_brake_is_stronger_than_the_turbo() {
    let mut app = new_app();
    for key in [KeyCode::KeyT, KeyCode::ArrowDown] {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
    }
    frames(&mut app, 5);
    assert_eq!((pushes(&app), throttle(&app)), (false, -1.0));
}

#[test]
fn the_settings_take_the_hand_off_the_turbo() {
    let mut app = new_app();
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyT);
    frames(&mut app, 5);
    assert!(pushes(&app));
    press(&mut app, Press::Open);
    frames(&mut app, 5);
    assert_eq!((pushes(&app), throttle(&app)), (false, 0.0));
    assert!(!button(&mut app, Press::Turbo).1);
}

#[test]
fn a_driver_on_foot_has_no_turbo() {
    let mut app = new_app();
    tap(&mut app, KeyCode::KeyE);
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyT);
    frames(&mut app, 5);
    assert!(!pushes(&app) && !button(&mut app, Press::Turbo).1);
}

#[test]
fn the_first_controls_have_a_key_and_a_button_for_it() {
    let first = Bindings::default();
    let pad = Input::Pad(PadPart::Button(GamepadButton::South));
    assert_eq!(first.at(Action::Turbo, Column::Key), Some(Input::Key(KeyCode::KeyT)));
    assert_eq!(first.at(Action::Turbo, Column::Pad), Some(pad));
}
