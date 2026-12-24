//! Looks around with a mouse or a gamepad, without a window.

mod devices;
mod looking;
mod obstacles;

use std::{
    f32::consts::{FRAC_PI_2, PI},
    time::Duration,
};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bike::{Bike, Controls, Feel},
    ground::Shape,
    hud::{HudPlugin, Learned},
    look::{
        Captured, Device, INVERT_KEY, Look, LookPlugin, LookSettings, MOUSE_TURN, PITCH_UP,
        SPEED_KEY,
    },
    ports::TextStore,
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
    new_app_with(MemoryStore::default())
}

/// The whole game with `store` for the look settings, on flat ground.
fn new_app_with(store: impl TextStore) -> App {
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
