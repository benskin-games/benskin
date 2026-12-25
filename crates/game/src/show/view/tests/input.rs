//! Keys and fingers.

use super::*;

#[test]
fn keyboard_steers_and_accelerates() {
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::ArrowUp);
    keys.press(KeyCode::KeyA);
    assert_eq!(
        keyboard_controls(&keys, &Bindings::default()),
        Controls { throttle: 1.0, steer: 1.0 }
    );
}

#[test]
fn keyboard_brakes_and_steers_right() {
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::ArrowDown);
    keys.press(KeyCode::KeyD);
    assert_eq!(
        keyboard_controls(&keys, &Bindings::default()),
        Controls { throttle: -1.0, steer: -1.0 }
    );
}

#[test]
fn shift_rides_slowly_and_leaves_the_brake_alone() {
    let throttle = |key| {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::ShiftLeft);
        keys.press(key);
        keyboard_controls(&keys, &Bindings::default()).throttle
    };
    assert_eq!(throttle(KeyCode::ArrowUp), SLOW_THROTTLE);
    assert_eq!(throttle(KeyCode::ArrowDown), -1.0);
}

#[test]
fn no_key_means_no_input() {
    assert_eq!(
        keyboard_controls(&ButtonInput::default(), &Bindings::default()),
        Controls::default()
    );
}

fn input_app() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin))
        .init_resource::<Controls>()
        .init_resource::<Bindings>()
        .add_systems(PreUpdate, read_input.after(bevy::input::InputSystems));
    let window = app
        .world_mut()
        .spawn((PrimaryWindow, Window { resolution: WindowResolution::new(800, 400), ..default() }))
        .id();
    (app, window)
}

fn touch(phase: TouchPhase, position: Vec2, window: Entity) -> TouchInput {
    TouchInput { phase, position, window, force: None, id: 1 }
}

#[test]
fn touch_overrides_the_keyboard_until_the_finger_lifts() {
    let (mut app, window) = input_app();
    let keys = &mut app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::ArrowUp);
    keys.press(KeyCode::KeyA);

    let at = Vec2::new(680.0, 320.0);
    app.world_mut().write_message(touch(TouchPhase::Started, at, window));
    app.update();
    assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: 1.0, steer: 0.0 });

    app.world_mut().write_message(touch(TouchPhase::Ended, at, window));
    app.update();
    assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: 1.0, steer: 1.0 });
}

#[test]
fn a_player_who_swapped_the_halves_accelerates_on_the_left() {
    let (mut app, window) = input_app();
    app.insert_resource(Halves { swapped: true });
    let at = Vec2::new(120.0, 320.0);
    app.world_mut().write_message(touch(TouchPhase::Started, at, window));
    app.update();
    assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: 1.0, steer: 0.0 });
}
