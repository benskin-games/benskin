//! Gamepad, keyboard and mouse: which one the game follows, and what it keeps.

use super::*;

#[test]
fn a_whole_ride_with_a_gamepad_alone() {
    let mut app = new_app();
    frames(&mut app, 6);
    let pad = app.world_mut().spawn(Gamepad::default()).id();
    app.update();

    // The right trigger accelerates.
    button(&mut app, pad, GamepadButton::RightTrigger2, 1.0);
    app.update();
    assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: 1.0, steer: 0.0 });
    assert_eq!(*app.world().resource::<Device>(), Device::Gamepad);
    let (start, _) = bike(&mut app);
    frames(&mut app, 90);
    let (moving, speed) = bike(&mut app);
    assert!(speed.length() > 5.0, "the bike only rides at {:.2} m/s", speed.length());
    let ridden = moving.translation.distance(start.translation);
    assert!(ridden > 4.0, "the bike moved {ridden} m");

    // The left stick steers to the left.
    axis(&mut app, pad, GamepadAxis::LeftStickX, -1.0);
    app.update();
    assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: 1.0, steer: 1.0 });
    frames(&mut app, 30);
    let (turned_bike, _) = bike(&mut app);
    let yaw = turned_bike.rotation.to_euler(EulerRot::YXZ).0;
    assert!(yaw > 0.2, "the bike turned {yaw} rad to the left");
    axis(&mut app, pad, GamepadAxis::LeftStickX, 0.0);

    // The right stick looks to the right.
    axis(&mut app, pad, GamepadAxis::RightStickX, 1.0);
    frames(&mut app, 20);
    let turned = looking(&app).yaw();
    assert!(turned > 0.3 && turned.is_finite(), "the camera turned {turned} rad");
    axis(&mut app, pad, GamepadAxis::RightStickX, 0.0);

    // Pressing the right stick looks back while it is held.
    button(&mut app, pad, GamepadButton::RightThumb, 1.0);
    app.update();
    assert!(looking(&app).back());
    assert!((looking(&app).yaw() - PI).abs() < 1e-4, "back yaw is {}", looking(&app).yaw());
    button(&mut app, pad, GamepadButton::RightThumb, 0.0);
    app.update();
    assert!(!looking(&app).back());

    // The left trigger brakes to a stop.
    button(&mut app, pad, GamepadButton::RightTrigger2, 0.0);
    button(&mut app, pad, GamepadButton::LeftTrigger2, 1.0);
    app.update();
    assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: -1.0, steer: 0.0 });
    let mut braking = 0;
    while bike(&mut app).1.length() >= 0.05 {
        app.update();
        braking += 1;
        assert!(braking < 400, "the brake never stopped the bike");
    }
    assert!(braking < 300, "the brake took {braking} frames");
    assert_eq!(*app.world().resource::<Device>(), Device::Gamepad);
}

#[test]
fn the_game_follows_the_last_device_used() {
    let mut app = new_app();
    assert_eq!(*app.world().resource::<Device>(), Device::Touch);
    assert_eq!(*app.world().resource::<Learned>(), Learned::default());

    let pad = app.world_mut().spawn(Gamepad::default()).id();
    app.update();
    button(&mut app, pad, GamepadButton::RightTrigger2, 1.0);
    app.update();
    assert_eq!(*app.world().resource::<Device>(), Device::Gamepad);
    let learned = *app.world().resource::<Learned>();
    assert_ne!(learned, Learned::default());
    assert_ne!(learned, Learned::ALL, "a gamepad should learn one gesture at a time like thumbs");

    button(&mut app, pad, GamepadButton::RightTrigger2, 0.0);
    app.update();
    assert_eq!(*app.world().resource::<Controls>(), Controls::default());
    assert_eq!(*app.world().resource::<Device>(), Device::Gamepad);

    touch(&mut app, 1, TouchPhase::Started, Vec2::new(684.0, 270.0));
    app.update();
    assert_eq!(*app.world().resource::<Device>(), Device::Touch);
    assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: 1.0, steer: 0.0 });
    touch(&mut app, 1, TouchPhase::Ended, Vec2::new(684.0, 270.0));
    app.update();
    assert_eq!(*app.world().resource::<Device>(), Device::Touch);
    assert_eq!(*app.world().resource::<Controls>(), Controls::default());

    key(&mut app, KeyCode::ArrowUp, ButtonState::Pressed);
    app.update();
    assert_eq!(*app.world().resource::<Device>(), Device::Keys);
    assert_eq!(*app.world().resource::<Learned>(), Learned::ALL, "the keyboard needs no hint");
    key(&mut app, KeyCode::ArrowUp, ButtonState::Released);
    app.update();
    assert_eq!(*app.world().resource::<Controls>(), Controls::default());

    axis(&mut app, pad, GamepadAxis::RightStickX, 1.0);
    app.update();
    assert_eq!(*app.world().resource::<Device>(), Device::Gamepad);
}

#[test]
fn the_look_settings_are_changed_with_f3_f4_and_saved() {
    let store = MemoryStore::default();
    let mut app = new_app_with(store.clone());
    assert_eq!(*app.world().resource::<LookSettings>(), LookSettings::NORMAL);

    tap(&mut app, SPEED_KEY);
    let faster = LookSettings { speed: 1.5, invert_vertical: false };
    assert_eq!(*app.world().resource::<LookSettings>(), faster);
    assert_eq!(store.load().as_deref(), Some("1.5 false"));

    tap(&mut app, INVERT_KEY);
    let saved = LookSettings { speed: 1.5, invert_vertical: true };
    assert_eq!(*app.world().resource::<LookSettings>(), saved);
    assert_eq!(store.load().as_deref(), Some("1.5 true"));
    assert_eq!(*app.world().resource::<Device>(), Device::Touch, "an option key is no riding");

    drop(app);
    let restarted = new_app_with(store.clone());
    assert_eq!(*restarted.world().resource::<LookSettings>(), saved);
}

#[test]
fn a_click_captures_the_mouse_and_escape_frees_it() {
    let mut app = new_app();
    let cursor = |app: &mut App| -> CursorOptions {
        let world = app.world_mut();
        let mut windows = world.query_filtered::<&CursorOptions, With<PrimaryWindow>>();
        windows.single(world).cloned().unwrap_or_default()
    };
    assert!(cursor(&mut app).visible);
    assert_eq!(cursor(&mut app).grab_mode, CursorGrabMode::None);
    assert!(!app.world().resource::<Captured>().0);

    move_mouse(&mut app, Vec2::new(100.0, 0.0));
    app.update();
    assert_eq!(looking(&app).yaw(), 0.0, "the mouse turned the camera before a click");

    click(&mut app, MouseButton::Right);
    assert!(!app.world().resource::<Captured>().0, "a right click captured the mouse");
    assert!(cursor(&mut app).visible);
    assert_eq!(cursor(&mut app).grab_mode, CursorGrabMode::None);

    click(&mut app, MouseButton::Left);
    assert!(app.world().resource::<Captured>().0);
    assert_eq!(cursor(&mut app).grab_mode, CursorGrabMode::Locked);
    assert!(!cursor(&mut app).visible);

    move_mouse(&mut app, Vec2::new(100.0, 0.0));
    app.update();
    let turned = looking(&app).yaw();
    assert!((turned - 100.0 * MOUSE_TURN).abs() < 1e-4, "yaw is {turned}");

    key(&mut app, KeyCode::Escape, ButtonState::Pressed);
    app.update();
    key(&mut app, KeyCode::Escape, ButtonState::Released);
    app.update();
    assert!(!app.world().resource::<Captured>().0);
    assert!(cursor(&mut app).visible);
    assert_eq!(cursor(&mut app).grab_mode, CursorGrabMode::None);

    let before = looking(&app).yaw();
    move_mouse(&mut app, Vec2::new(100.0, 0.0));
    app.update();
    assert_eq!(looking(&app).yaw(), before, "the mouse turned the camera after Escape");
}

#[test]
fn losing_the_window_frees_the_mouse() {
    let mut app = new_app();
    click(&mut app, MouseButton::Left);
    assert!(app.world().resource::<Captured>().0);

    let window_entity = window(&mut app);
    app.world_mut().get_mut::<Window>(window_entity).unwrap().focused = false;
    app.update();
    assert!(!app.world().resource::<Captured>().0, "the mouse stayed captured without focus");
    {
        let world = app.world_mut();
        let mut windows = world.query_filtered::<&CursorOptions, With<PrimaryWindow>>();
        let cursor = windows.single(world).cloned().unwrap_or_default();
        assert!(cursor.visible);
        assert_eq!(cursor.grab_mode, CursorGrabMode::None);
    }
    let before = looking(&app).yaw();
    move_mouse(&mut app, Vec2::new(100.0, 0.0));
    app.update();
    assert_eq!(looking(&app).yaw(), before, "the mouse turned the camera without focus");

    app.world_mut().get_mut::<Window>(window_entity).unwrap().focused = true;
    app.update();
    click(&mut app, MouseButton::Left);
    assert!(app.world().resource::<Captured>().0);
}

#[test]
fn a_drifting_pad_does_not_stop_the_keyboard() {
    let mut app = new_app();
    frames(&mut app, 6);
    let pad = app.world_mut().spawn(Gamepad::default()).id();
    app.update();

    // A stick resting past the deadzone claims the pad once.
    axis(&mut app, pad, GamepadAxis::LeftStickX, 0.4);
    axis(&mut app, pad, GamepadAxis::RightStickX, 0.4);
    app.update();
    assert_eq!(*app.world().resource::<Device>(), Device::Gamepad);

    // Pressing a key takes over at once, and the drifting right stick stops turning the camera.
    key(&mut app, KeyCode::ArrowUp, ButtonState::Pressed);
    app.update();
    let before = looking(&app).yaw();
    for _ in 0..5 {
        axis(&mut app, pad, GamepadAxis::RightStickX, 0.41);
        app.update();
    }
    assert_eq!(*app.world().resource::<Device>(), Device::Keys);
    assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: 1.0, steer: 0.0 });
    assert_eq!(looking(&app).yaw(), before, "the drifting stick turned the camera");

    // Releasing the key leaves the keyboard in charge, and the pad drift no longer steers.
    key(&mut app, KeyCode::ArrowUp, ButtonState::Released);
    frames(&mut app, 5);
    assert_eq!(*app.world().resource::<Device>(), Device::Keys);
    assert_eq!(*app.world().resource::<Controls>(), Controls::default());
}
