//! What the mouse, the keyboard and a gamepad ask the camera to do.

use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
    window::PrimaryWindow,
};

use super::{
    Studio,
    flight::{Flight, Walls, Wish, past_the_walls},
};
use crate::{
    bindings::Bindings,
    ground::Shape,
    look::{Device, LookSettings, Pad, STICK_TURN, deadzone},
    settings_page::{Page, Pressable, pressed_at},
};
use avian3d::prelude::SpatialQuery;

/// How fast the camera flies, and how fast while Shift is held, in metres per second.
const FLIES: f32 = 5.0;
const FLIES_SLOWLY: f32 = 1.0;

/// How much one notch of the wheel zooms, and a held button in one second.
const NOTCH_ZOOMS: f32 = 0.1;
const BUTTON_ZOOMS: f32 = 1.0;
/// How far a wheel without notches scrolls for one of them, in pixels.
const NOTCH_PIXELS: f32 = 100.0;
/// A mouse that moves less than this while its button is down only clicks, in pixels.
const CLICK: f32 = 8.0;
/// A frame that took longer than this does not throw the camera away, in seconds.
const LONGEST_FRAME: f32 = 0.1;

/// The left button of the mouse, when it went down on the street and not on a button of the screen.
#[derive(Resource, Debug, Default)]
pub(super) struct Drag {
    held: bool,
    /// How far the mouse moved since then, in pixels.
    moved: f32,
}

/// Follows the mouse while its button is down on the street. When the buttons of the screen are
/// hidden, a click shows them again.
pub(super) fn hold(
    (buttons, motion): (Res<ButtonInput<MouseButton>>, Res<AccumulatedMouseMotion>),
    window: Single<&Window, With<PrimaryWindow>>,
    (page, parts): (Res<Page>, Query<Pressable>),
    mut drag: ResMut<Drag>,
    mut studio: ResMut<Studio>,
) {
    if buttons.just_pressed(MouseButton::Left) {
        let free = |at| pressed_at(&page, &parts, &window, at).is_none();
        *drag = Drag { held: window.cursor_position().is_some_and(free), moved: 0.0 };
    }
    if !drag.held {
        return;
    }
    drag.moved += motion.delta.length();
    if !buttons.pressed(MouseButton::Left) {
        drag.held = false;
        if drag.moved < CLICK {
            studio.hides_buttons = false;
        }
    }
}

/// What the keys ask.
fn wish_of_keys(keys: &ButtonInput<KeyCode>, seconds: f32) -> Wish {
    use KeyCode::{
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Equal, KeyA, KeyC, KeyD, KeyS, KeyW, Minus,
        NumpadAdd, NumpadSubtract, ShiftLeft, Space,
    };
    let axis = |more: &[KeyCode], less: &[KeyCode]| {
        let held = |keys_of: &[KeyCode]| i8::from(keys.any_pressed(keys_of.iter().copied()));
        f32::from(held(more) - held(less))
    };
    Wish {
        fly: Vec3::new(
            axis(&[ArrowRight, KeyD], &[ArrowLeft, KeyA]),
            axis(&[Space], &[KeyC]),
            axis(&[ArrowDown, KeyS], &[ArrowUp, KeyW]),
        ),
        speed: if keys.pressed(ShiftLeft) { FLIES_SLOWLY } else { FLIES },
        zoom: axis(&[Equal, NumpadAdd], &[Minus, NumpadSubtract]) * BUTTON_ZOOMS * seconds,
        ..default()
    }
}

/// What a gamepad asks.
fn wish_of_pad(gamepad: &Gamepad, look: LookSettings, seconds: f32) -> Wish {
    // The picture mode keeps its own controls, which are the first ones of the ride.
    let pad = Pad::read(gamepad, &Bindings::default());
    let held = |button| f32::from(i8::from(gamepad.pressed(button)));
    let (left, right) = (deadzone(pad.walk), deadzone(pad.look));
    let up = if look.invert_vertical { -1.0 } else { 1.0 };
    // `Pad::controls` gives the triggers without their rest: the right one goes up.
    Wish {
        turn: Vec2::new(-right.x, right.y * up) * STICK_TURN * look.speed * seconds,
        fly: Vec3::new(left.x, pad.controls().throttle, -left.y),
        speed: FLIES,
        zoom: (held(GamepadButton::RightTrigger) - held(GamepadButton::LeftTrigger))
            * BUTTON_ZOOMS
            * seconds,
    }
}

/// The devices that move the camera.
type Hardware<'w> = (
    Res<'w, ButtonInput<KeyCode>>,
    Res<'w, AccumulatedMouseMotion>,
    Res<'w, AccumulatedMouseScroll>,
);

/// Moves the camera with the player's hands.
pub(super) fn fly(
    (keys, motion, scroll): Hardware,
    gamepads: Query<&Gamepad>,
    (drag, look, time): (Res<Drag>, Res<LookSettings>, Res<Time<Real>>),
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&mut Transform, &mut Projection), crate::mirror::Eye>,
    (spatial, walls, ground): (SpatialQuery, Walls, Res<Shape>),
    (mut device, mut studio): (ResMut<Device>, ResMut<Studio>),
) {
    let (mut camera, mut projection) = camera.into_inner();
    let Projection::Perspective(lens) = &mut *projection else { return };
    // A visit starts where the ride left the camera.
    let flight = studio.flight.get_or_insert_with(|| Flight::new(&camera, lens.fov));
    let seconds = time.delta_secs().min(LONGEST_FRAME);
    let height = window.height().max(1.0);

    let mut by_hand = wish_of_keys(&keys, seconds);
    if drag.held {
        // The street stays under the cursor.
        by_hand.turn = motion.delta * flight.field / height;
    }
    by_hand.zoom += NOTCH_ZOOMS
        * match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / NOTCH_PIXELS,
        };
    let idle = Wish { speed: by_hand.speed, ..default() };
    let pad = gamepads
        .iter()
        .map(|gamepad| wish_of_pad(gamepad, *look, seconds))
        .find(|wish| *wish != Wish { speed: FLIES, ..default() });
    let (wish, used) = if by_hand != idle || drag.held {
        (by_hand, Device::Keys)
    } else if let Some(wish) = pad {
        (wish, Device::Gamepad)
    } else {
        (idle, *device)
    };
    device.set_if_neq(used);

    let way = flight.steer(wish, seconds);
    let to = past_the_walls(&spatial, &walls, flight.at, way);
    flight.go(to, |at| ground.0.height(at.x, at.z));
    let place = Transform::from_translation(flight.at).with_rotation(flight.rotation());
    camera.set_if_neq(place);
    if lens.fov != flight.field {
        lens.fov = flight.field;
    }
}
