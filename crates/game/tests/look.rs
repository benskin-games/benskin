//! Looks around with a mouse or a gamepad, without a window.

use std::{
    f32::consts::{FRAC_PI_2, PI},
    time::Duration,
};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel},
    ground::Shape,
    hud::{HudPlugin, Learned},
    look::{
        Captured, Device, INVERT_KEY, Look, LookPlugin, LookSettings, LookSettingsStore,
        MOUSE_TURN, MemoryLookStore, PITCH_UP, SPEED_KEY,
    },
    view::ViewPlugin,
};
use benskin_sim::{relief::Relief, riding::Handling};
use bevy::{
    gizmos::GizmoAsset,
    input::{
        ButtonState, InputPlugin,
        gamepad::{
            Gamepad, GamepadAxis, GamepadButton, RawGamepadAxisChangedEvent,
            RawGamepadButtonChangedEvent, RawGamepadEvent,
        },
        keyboard::{Key, KeyboardInput, NativeKey},
        mouse::{MouseButtonInput, MouseMotion},
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
    time::TimeUpdateStrategy,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow, WindowResolution},
};

/// Where the camera looks, above the bike, in metres.
const LOOK_TARGET: Vec3 = Vec3::new(0.0, 2.1, 0.0);
const FRAME: Duration = Duration::from_millis(16);

/// The whole game but its window, on flat ground.
fn new_app() -> App {
    new_app_with(MemoryLookStore::default())
}

/// The whole game with `store` for the look settings, on flat ground.
fn new_app_with(store: impl LookSettingsStore) -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<GizmoAsset>>();
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
        .add_plugins((SimulationPlugin, ViewPlugin, HudPlugin, LookPlugin::new(store)))
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()));
    app.world_mut().spawn((
        PrimaryWindow,
        Window { resolution: WindowResolution::new(844, 390), ..default() },
    ));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn frames(app: &mut App, count: u32) {
    (0..count).for_each(|_| app.update());
}

fn window(app: &mut App) -> Entity {
    let world = app.world_mut();
    let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
    windows.single(world).unwrap_or(Entity::PLACEHOLDER)
}

fn key(app: &mut App, code: KeyCode, state: ButtonState) {
    let window = window(app);
    app.world_mut().write_message(KeyboardInput {
        key_code: code,
        logical_key: Key::Unidentified(NativeKey::Unidentified),
        state,
        text: None,
        repeat: false,
        window,
    });
}

/// Presses and releases a key in two frames.
fn tap(app: &mut App, code: KeyCode) {
    key(app, code, ButtonState::Pressed);
    app.update();
    key(app, code, ButtonState::Released);
    app.update();
}

fn mouse_button(app: &mut App, button: MouseButton, state: ButtonState) {
    let window = window(app);
    app.world_mut().write_message(MouseButtonInput { button, state, window });
}

/// Presses and releases a mouse button in two frames.
fn click(app: &mut App, button: MouseButton) {
    mouse_button(app, button, ButtonState::Pressed);
    app.update();
    mouse_button(app, button, ButtonState::Released);
    app.update();
}

fn move_mouse(app: &mut App, delta: Vec2) {
    app.world_mut().write_message(MouseMotion { delta });
}

fn touch(app: &mut App, id: u64, phase: TouchPhase, position: Vec2) {
    let window = window(app);
    app.world_mut().write_message(TouchInput { phase, position, window, force: None, id });
}

fn axis(app: &mut App, pad: Entity, axis: GamepadAxis, value: f32) {
    app.world_mut()
        .write_message(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(pad, axis, value)));
}

fn button(app: &mut App, pad: Entity, button: GamepadButton, value: f32) {
    app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
        pad, button, value,
    )));
}

fn camera(app: &mut App) -> Transform {
    let world = app.world_mut();
    let mut cameras = world.query_filtered::<&Transform, With<Camera3d>>();
    cameras.single(world).cloned().unwrap_or(Transform::IDENTITY)
}

fn bike(app: &mut App) -> (Transform, Vec3) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
    bikes
        .single(world)
        .map(|(place, speed)| (*place, speed.0))
        .unwrap_or((Transform::IDENTITY, Vec3::NAN))
}

fn looking(app: &App) -> Look {
    *app.world().resource::<Look>()
}

/// The camera position before look-around, from the bike's place.
fn old_camera_wanted(bike: &Transform) -> Vec3 {
    let heading = Vec3::Y.cross(*bike.right());
    bike.translation + Vec3::Y * 4.0 - heading * 8.0
}

/// A wall across the street, behind the bike at the start.
fn wall_behind(app: &mut App) {
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(20.0, 10.0, 0.3),
        Transform::from_xyz(0.0, 5.0, 6.0),
    ));
}

#[test]
fn with_no_look_input_the_camera_stays_behind_the_bike_as_before() {
    let mut app = new_app();
    frames(&mut app, 240);
    let (place, _) = bike(&mut app);
    let wanted = old_camera_wanted(&place);
    let seen = camera(&mut app);
    assert!(
        seen.translation.distance(wanted) < 0.02,
        "camera at {} instead of {wanted}",
        seen.translation
    );
    let target = place.translation + LOOK_TARGET;
    let towards = (target - seen.translation).normalize();
    assert!(seen.forward().dot(towards) > 0.9999, "camera looks at {:?}", seen.forward());
    assert_eq!(looking(&app).yaw(), 0.0);
    assert_eq!(looking(&app).pitch(), 0.0);
}

#[test]
fn looking_around_never_changes_controls_or_where_the_bike_goes() {
    let mut control_app = new_app();
    let mut look_app = new_app();
    click(&mut look_app, MouseButton::Left);
    // Both rides start on the same frame, so the two bikes see the same steps.
    frames(&mut control_app, 2);
    for app in [&mut control_app, &mut look_app] {
        key(app, KeyCode::ArrowUp, ButtonState::Pressed);
        app.update();
    }
    let mut turned = false;
    for step in 0..150 {
        move_mouse(&mut look_app, Vec2::new(40.0, if step % 2 == 0 { 8.0 } else { -5.0 }));
        if step % 30 == 10 {
            mouse_button(&mut look_app, MouseButton::Middle, ButtonState::Pressed);
        } else if step % 30 == 20 {
            mouse_button(&mut look_app, MouseButton::Middle, ButtonState::Released);
        }
        control_app.update();
        look_app.update();
        assert_eq!(
            *control_app.world().resource::<Controls>(),
            *look_app.world().resource::<Controls>()
        );
        turned |= looking(&look_app).yaw().abs() > 0.05 || looking(&look_app).back();
    }
    assert!(turned, "the look input never turned the camera");
    let (control_place, control_speed) = bike(&mut control_app);
    let (look_place, look_speed) = bike(&mut look_app);
    assert!(
        control_place.translation.distance(look_place.translation) < 1e-3,
        "the bike went to {} instead of {}",
        look_place.translation,
        control_place.translation
    );
    assert!(control_speed.distance(look_speed) < 1e-3);
    assert!(control_place.rotation.angle_between(look_place.rotation) < 1e-3);
}

#[test]
fn the_mouse_turns_the_camera_and_it_comes_back_after_two_seconds_of_riding() {
    let mut app = new_app();
    frames(&mut app, 6);
    move_mouse(&mut app, Vec2::new(200.0, 0.0));
    app.update();
    assert_eq!(looking(&app).yaw(), 0.0, "the mouse turned the camera before a click");

    click(&mut app, MouseButton::Left);
    move_mouse(&mut app, Vec2::new(200.0, 0.0));
    app.update();
    let turned = looking(&app).yaw();
    assert!((turned - 200.0 * MOUSE_TURN).abs() < 1e-4, "yaw is {turned}");

    key(&mut app, KeyCode::ArrowUp, ButtonState::Pressed);
    frames(&mut app, 110);
    let held = looking(&app).yaw();
    assert!((held - turned).abs() < 1e-4, "the camera moved after {} s", looking(&app).quiet());
    frames(&mut app, 150);
    assert_eq!(looking(&app).yaw(), 0.0);
    assert_eq!(looking(&app).pitch(), 0.0);
}

/// Distance and direction of the camera from the point it looks at, in radians for the direction.
fn around_the_bike(app: &mut App) -> (f32, f32) {
    let arm = camera(app).translation - bike(app).0.translation - LOOK_TARGET;
    (arm.length(), arm.x.atan2(arm.z))
}

#[test]
fn a_quick_swipe_glides_around_the_bike_at_the_same_distance() {
    let mut app = new_app();
    frames(&mut app, 120);
    click(&mut app, MouseButton::Left);
    let (far, start) = around_the_bike(&mut app);
    // Almost half a turn, in one frame.
    move_mouse(&mut app, Vec2::new(2.8 / MOUSE_TURN, 0.0));
    let mut before = start;
    for frame in 0..60 {
        app.update();
        let (distance, direction) = around_the_bike(&mut app);
        assert!((distance - far).abs() < 0.1, "{distance} m away at frame {frame}");
        let turned = (direction - before).abs();
        assert!(turned < 0.6, "turned by {turned} at frame {frame}");
        before = direction;
    }
    assert!(((before - start).abs() - 2.8).abs() < 0.02, "turned by {}", before - start);
}

#[test]
fn after_a_corner_the_mouse_still_moves_the_camera_straight_up_and_down() {
    let mut app = new_app();
    let world = app.world_mut();
    for mut place in world.query_filtered::<&mut Transform, With<Bike>>().iter_mut(world) {
        place.rotation = Quat::from_rotation_y(-FRAC_PI_2);
    }
    frames(&mut app, 240);
    click(&mut app, MouseButton::Left);
    let (_, start) = around_the_bike(&mut app);
    let height = camera(&mut app).translation.y;
    move_mouse(&mut app, Vec2::new(0.0, 0.5 / MOUSE_TURN));
    frames(&mut app, 60);
    let (_, direction) = around_the_bike(&mut app);
    assert!((direction - start).abs() < 0.01, "swung by {}", direction - start);
    assert!(camera(&mut app).translation.y > height + 2.0);
}

#[test]
fn a_hand_that_trembles_hardly_moves_the_camera() {
    let mut app = new_app();
    frames(&mut app, 120);
    click(&mut app, MouseButton::Left);
    let (_, mut before) = around_the_bike(&mut app);
    for frame in 0..60 {
        let push = if frame % 2 == 0 { 10.0 } else { -10.0 };
        move_mouse(&mut app, Vec2::new(push, 0.0));
        app.update();
        let (_, direction) = around_the_bike(&mut app);
        let moved = (direction - before).abs();
        assert!(moved < 0.25 * 10.0 * MOUSE_TURN, "moved by {moved} at frame {frame}");
        before = direction;
    }
}

#[test]
fn looking_back_cuts_to_the_front_of_the_bike_and_back() {
    let mut app = new_app();
    frames(&mut app, 120);
    click(&mut app, MouseButton::Left);
    for (state, side) in [(ButtonState::Pressed, -1.0), (ButtonState::Released, 1.0)] {
        mouse_button(&mut app, MouseButton::Middle, state);
        app.update();
        let arm = camera(&mut app).translation - bike(&mut app).0.translation;
        assert!(arm.z * side > 7.0, "the camera is at {arm} from the bike");
    }
}

#[test]
fn a_wall_behind_the_bike_brings_the_camera_closer_instead_of_through_it() {
    let mut app = new_app();
    wall_behind(&mut app);
    frames(&mut app, 6);
    let (place, _) = bike(&mut app);
    let target = place.translation + LOOK_TARGET;
    for frame in 0..90 {
        app.update();
        let seen = camera(&mut app);
        assert!(
            seen.translation.z < 5.8,
            "the camera went through the wall to z={} (frame {frame})",
            seen.translation.z
        );
        assert!(seen.translation.y > 0.2, "the camera went under the ground (frame {frame})");
    }
    let seen = camera(&mut app);
    let away = seen.translation.distance(target);
    assert!(away < 7.5, "the camera stayed {away:.2} m from the bike");
    assert!(seen.translation.z < 5.7, "the camera sits at z={}", seen.translation.z);
}

#[test]
fn a_moto_taxi_that_passes_behind_the_bike_never_moves_the_camera() {
    let mut app = new_app();
    app.world_mut().spawn((
        RigidBody::Kinematic,
        Collider::cuboid(2.0, 3.0, 2.0),
        Transform::from_xyz(0.0, 3.0, 5.0),
    ));
    frames(&mut app, 120);
    let (place, _) = bike(&mut app);
    let seen = camera(&mut app).translation;
    let wanted = old_camera_wanted(&place);
    assert!(seen.distance(wanted) < 0.05, "camera at {seen} instead of {wanted}");
}

#[test]
fn the_camera_never_goes_under_the_ground_or_through_the_wall_while_looking() {
    let mut app = new_app();
    wall_behind(&mut app);
    frames(&mut app, 6);
    click(&mut app, MouseButton::Left);
    let (place, _) = bike(&mut app);
    let target = place.translation + LOOK_TARGET;
    let mut blocked = false;
    for frame in 0..180 {
        let up = if frame % 20 < 10 { 3.0 } else { -3.0 };
        move_mouse(&mut app, Vec2::new(20.0, up));
        app.update();
        let seen = camera(&mut app);
        assert!(
            seen.translation.y > 0.2,
            "the camera went under the ground to y={} (frame {frame})",
            seen.translation.y
        );
        assert!(
            seen.translation.z < 5.8,
            "the camera went through the wall to z={} (frame {frame})",
            seen.translation.z
        );
        let behind =
            looking(&app).yaw().abs() < 0.3 || (PI - looking(&app).yaw().abs()).abs() < 0.3;
        if behind && seen.translation.distance(target) < 7.5 {
            blocked = true;
        }
    }
    assert!(blocked, "the wall never came between the bike and the camera");
}

#[test]
fn looking_up_keeps_the_camera_above_the_ground() {
    let mut app = new_app();
    frames(&mut app, 6);
    click(&mut app, MouseButton::Left);
    move_mouse(&mut app, Vec2::new(0.0, -500.0));
    app.update();
    let look = looking(&app);
    assert!((look.pitch() - PITCH_UP).abs() < 1e-4, "pitch is {}", look.pitch());
    let (place, _) = bike(&mut app);
    let target = place.translation + LOOK_TARGET;
    for frame in 0..90 {
        let seen = camera(&mut app);
        assert!(
            seen.translation.y > 0.3,
            "the camera went under the ground to y={} (frame {frame})",
            seen.translation.y
        );
        app.update();
    }
    let seen = camera(&mut app);
    let away = seen.translation.distance(target);
    // With nothing in its way, the camera stays 8.2 m from the point it looks at.
    assert!(away < 7.5, "the camera stayed {away:.2} m from the bike");
}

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
    let store = MemoryLookStore::default();
    let mut app = new_app_with(store.clone());
    assert_eq!(*app.world().resource::<LookSettings>(), LookSettings::NORMAL);

    tap(&mut app, SPEED_KEY);
    let faster = LookSettings { speed: 1.5, invert_vertical: false };
    assert_eq!(*app.world().resource::<LookSettings>(), faster);
    assert_eq!(store.load(), Some(faster));

    tap(&mut app, INVERT_KEY);
    let saved = LookSettings { speed: 1.5, invert_vertical: true };
    assert_eq!(*app.world().resource::<LookSettings>(), saved);
    assert_eq!(store.load(), Some(saved));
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
fn a_wall_right_behind_the_bike_keeps_the_camera_in_front_of_it() {
    let mut app = new_app();
    // The bike drops a little at the start. It stands still by then.
    frames(&mut app, 30);
    let (place, _) = bike(&mut app);
    let target = place.translation + LOOK_TARGET;
    let wall_z = target.z + 0.15;
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(40.0, 4.0, 0.1),
        Transform::from_xyz(target.x, target.y + 1.5, wall_z),
    ));
    frames(&mut app, 30);
    let seen = camera(&mut app);
    let offset = seen.translation - target;
    assert!(offset.z <= 0.06, "the camera jumped past the bike to z offset {}", offset.z);
    assert!(
        seen.translation.z < wall_z - 0.05,
        "the camera sits inside the wall at z={}",
        seen.translation.z
    );
    let away = seen.translation.distance(target);
    assert!(away <= 0.2, "the camera stayed {away:.2} m away");
    assert!(seen.translation.is_finite() && seen.rotation.is_finite());
    let towards = (target - seen.translation).normalize();
    let dot = seen.forward().dot(towards);
    assert!(
        dot > 0.95,
        "camera at {} looks {:?} instead of {towards} (dot {dot}, target {target})",
        seen.translation,
        seen.forward()
    );
}

#[test]
fn a_collider_around_the_look_point_keeps_a_valid_camera() {
    let mut app = new_app();
    // The bike drops a little at the start. It stands still by then.
    frames(&mut app, 30);
    let (place, _) = bike(&mut app);
    let target = place.translation + LOOK_TARGET;
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 0.6, 1.0),
        Transform::from_xyz(target.x, target.y, target.z),
    ));
    frames(&mut app, 30);
    let seen = camera(&mut app);
    assert!(seen.translation.is_finite() && seen.rotation.is_finite());
    assert!(seen.forward().is_finite());
    let away = seen.translation.distance(target);
    assert!((0.04..=0.2).contains(&away), "the camera is {away:.2} m from the bike");
    let towards = (target - seen.translation).normalize();
    assert!(seen.forward().dot(towards) > 0.95, "camera looks {:?}", seen.forward());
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
