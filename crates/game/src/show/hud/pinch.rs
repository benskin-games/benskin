//! Two thumbs that slide together to swap the halves of the screen.

use avian3d::prelude::LinearVelocity;
use bevy::{
    input::touch::{Touch, Touches},
    prelude::*,
    window::PrimaryWindow,
};

use super::Learned;
use crate::{
    bike::{Bike, Controls},
    look::Device,
    touch::{Halves, OnButtons},
};

/// Swaps what the two halves of the screen do, as the settings page does.
pub(super) use crate::bindings::fixed::SWAP_THUMBS as SWAP_KEY;
/// How far each thumb slides towards the other one to swap the halves. No other gesture asks
/// both thumbs for this.
const PINCH_SLIDE: f32 = 60.0;
/// Two thumbs this far apart, from middle to middle, nearly touch.
pub(super) const PINCH_MEETS: f32 = 130.0;
/// The bike must be slower than this to swap the halves, in metres per second. The thumb that
/// accelerates makes it roll a little before the pinch begins.
const PINCH_SPEED: f32 = 3.0;
/// Two thumbs that land within this time land together, in seconds.
const TOGETHER: f32 = 0.2;
/// How long two thumbs that land together may rest before the bike starts, in seconds.
pub(super) const REST_SECONDS: f32 = 1.0;
/// How long the player sees the hint to swap the halves, in seconds. It shows only once.
pub(super) const SWAP_HINT_SECONDS: f32 = 3.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.1;

/// How long the player has seen the hint to swap the halves, in seconds.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct SwapHint(pub(super) f32);

impl SwapHint {
    pub(super) const DONE: Self = Self(SWAP_HINT_SECONDS);

    /// The hint waits for a stop after the player has used every other gesture.
    pub(super) fn shows(self, learned: Learned, speed: f32) -> bool {
        self.0 < SWAP_HINT_SECONDS && learned == Learned::ALL && speed.abs() < STOPPED
    }
}

pub(super) fn swap_halves(keys: Res<ButtonInput<KeyCode>>, mut halves: ResMut<Halves>) {
    if keys.just_pressed(SWAP_KEY) {
        halves.swapped = !halves.swapped;
    }
}

/// What the thumbs do, from the first one that lands until all of them lift.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) enum Thumbs {
    #[default]
    Lifted,
    /// One landed on a stopped bike this many seconds ago.
    First(f32),
    /// Two landed together on a stopped bike this many seconds ago. The bike waits, because
    /// they may be about to pinch.
    Resting(f32),
    Riding,
    /// They swapped the halves. The bike ignores them, or the new halves would make it jump.
    Pinched,
}

impl Thumbs {
    /// `stopped` tells whether the bike stands still, and `invited` whether the player sees the
    /// hint to swap: the bike waits as long as that hint shows.
    pub(super) fn next(self, both: bool, stopped: bool, invited: bool, seconds: f32) -> Self {
        match self {
            Self::Lifted if !stopped => Self::Riding,
            Self::Lifted | Self::First(_) if both => Self::Resting(0.0),
            Self::Lifted => Self::First(0.0),
            Self::First(since) if since + seconds <= TOGETHER => Self::First(since + seconds),
            Self::Resting(since) if both && (invited || since + seconds <= REST_SECONDS) => {
                Self::Resting(since + seconds)
            }
            Self::First(_) | Self::Resting(_) | Self::Riding => Self::Riding,
            Self::Pinched => Self::Pinched,
        }
    }
}

/// Two thumbs that slide together swap the halves.
pub(super) fn pinch(
    time: Res<Time>,
    (touches, on_buttons): (Res<Touches>, Option<Res<OnButtons>>),
    window: Single<&Window, With<PrimaryWindow>>,
    bike: Single<&LinearVelocity, With<Bike>>,
    mut thumbs: Local<Thumbs>,
    (mut controls, mut halves): (ResMut<Controls>, ResMut<Halves>),
    (mut learned, mut hint): (ResMut<Learned>, ResMut<SwapHint>),
) {
    let on_buttons = on_buttons.as_ref().map_or(&[][..], |on_buttons| &on_buttons.fingers);
    let riding = touches.iter().filter(|touch| !on_buttons.contains(&touch.id()));
    let fingers: Vec<Finger> = riding.map(Finger::of).collect();
    if fingers.is_empty() {
        *thumbs = Thumbs::Lifted;
        return;
    }
    // A thumb that brakes also drifts towards the middle, and the brake always wins.
    if *thumbs != Thumbs::Pinched && controls.throttle < 0.0 {
        *thumbs = Thumbs::Riding;
        return;
    }
    let speed = bike.length();
    let both = on_both_halves(&fingers, window.width()).is_some();
    let invited = hint.shows(*learned, speed);
    *thumbs = thumbs.next(both, speed < STOPPED, invited, time.delta_secs());
    if matches!(*thumbs, Thumbs::Resting(_) | Thumbs::Pinched) {
        *controls = Controls::default();
    }
    if *thumbs == Thumbs::Pinched || speed >= PINCH_SPEED {
        return;
    }
    let Some(apart) = pinching(&fingers, window.width()) else { return };
    *controls = Controls::default();
    if apart <= PINCH_MEETS {
        *thumbs = Thumbs::Pinched;
        halves.swapped = !halves.swapped;
        // The hints come back on their new sides, which shows that the swap worked.
        *learned = Learned::default();
        *hint = SwapHint::DONE;
    }
}

/// The left and the right thumb, when two fingers landed on a half each.
fn on_both_halves(fingers: &[Finger], width: f32) -> Option<(Finger, Finger)> {
    let &[one, other] = fingers else { return None };
    let (left, right) = if one.start.x < other.start.x { (one, other) } else { (other, one) };
    let middle = width / 2.0;
    (left.start.x < middle && right.start.x >= middle).then_some((left, right))
}

/// How far apart two thumbs are, once each has slid from its own half towards the other.
pub(super) fn pinching(fingers: &[Finger], width: f32) -> Option<f32> {
    let (left, right) = on_both_halves(fingers, width)?;
    let slid = left.position.x - left.start.x >= PINCH_SLIDE
        && right.start.x - right.position.x >= PINCH_SLIDE;
    slid.then(|| left.position.distance(right.position))
}

/// A player on the keyboard has a key for this, and only thumbs pinch, so they need no hint.
pub(super) fn time_swap_hint(
    time: Res<Time>,
    controls: Res<Controls>,
    touches: Res<Touches>,
    device: Option<Res<Device>>,
    learned: Res<Learned>,
    bike: Single<&LinearVelocity, With<Bike>>,
    mut hint: ResMut<SwapHint>,
) {
    let touchscreen = device.map_or(Device::Touch, |device| *device) == Device::Touch;
    if !touchscreen || (touches.iter().next().is_none() && *controls != Controls::default()) {
        *hint = SwapHint::DONE;
    } else if hint.shows(*learned, bike.length()) {
        hint.0 += time.delta_secs();
    }
}

/// One finger on the screen.
#[derive(Debug, Clone, Copy)]
pub(super) struct Finger {
    pub(super) start: Vec2,
    pub(super) position: Vec2,
}

impl Finger {
    pub(super) fn of(touch: &Touch) -> Self {
        Self { start: touch.start_position(), position: touch.position() }
    }
}

pub(super) fn fingers(touches: &Touches) -> Vec<Finger> {
    touches.iter().map(Finger::of).collect()
}
