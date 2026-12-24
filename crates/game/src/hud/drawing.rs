//! Draws the marks and the hints for the thumbs.

use std::f32::consts::TAU;

use avian3d::prelude::LinearVelocity;
use bevy::{input::touch::Touches, prelude::*, window::PrimaryWindow};

use super::{
    ARROW, Learned, MARK_RADIUS, hints,
    pinch::{SwapHint, fingers},
    swap_hint,
};
use crate::{
    bike::Bike, dashboard::Dashboard, look::Device, mirror::Eye, on_foot::OnFoot, touch::Halves,
    view::CREAM,
};

pub(super) const LINE_WIDTH: f32 = 2.0;
/// Light enough to see the street through it.
const OPACITY: f32 = 0.6;
const ARROW_HEAD: f32 = 10.0;

/// Lines drawn over the street, never behind an object.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub(super) struct Overlay;

/// A line through these points of the screen.
pub(super) type Stroke = Vec<Vec2>;

/// How fast the bike goes, and whether the driver is off it.
pub(super) type Ride<'w, 's> =
    (Single<'w, 's, &'static LinearVelocity, With<Bike>>, Query<'w, 's, (), With<OnFoot>>);

pub(super) fn draw(
    mut gizmos: Gizmos<Overlay>,
    (touches, halves): (Res<Touches>, Res<Halves>),
    (device, learned, hint): (Res<Device>, Res<Learned>, Res<SwapHint>),
    dashboard: Res<Dashboard>,
    (bike, walkers): Ride,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), Eye>,
) {
    let fingers = fingers(&touches);
    let (camera, place) = *camera;
    let color = CREAM.with_alpha(OPACITY);
    // Each stroke lies just in front of the camera, where nothing hides it.
    let in_front = |at: Vec2| Some(camera.viewport_to_world(place, at).ok()?.get_point(1.0));
    let marks = fingers.iter().map(|finger| ring(finger.position, MARK_RADIUS));
    let under_thumbs = if *device == Device::Touch { &fingers[..] } else { &[][..] };
    // The hints are about the bike.
    let rides = walkers.is_empty();
    let mut hints = if rides && dashboard.hints && device.shows_hints() {
        hints(*learned, *halves, under_thumbs, window.size())
    } else {
        Vec::new()
    };
    let teaches = rides && dashboard.hints && *device == Device::Touch;
    if teaches && hint.shows(*learned, bike.length()) {
        hints.extend(swap_hint(window.size()));
    }
    for stroke in marks.chain(hints) {
        gizmos.linestrip(stroke.into_iter().filter_map(in_front), color);
    }
}

/// Lines are as thin on a sharp screen as on an ordinary one.
pub(super) fn fit_lines_to_screen(
    mut store: ResMut<GizmoConfigStore>,
    window: Single<&Window, (With<PrimaryWindow>, Changed<Window>)>,
) {
    store.config_mut::<Overlay>().0.line.width = LINE_WIDTH * window.scale_factor();
}

pub(super) fn ring(middle: Vec2, radius: f32) -> Stroke {
    const SIDES: u16 = 32;
    (0..=SIDES)
        .map(|side| TAU * f32::from(side) / f32::from(SIDES))
        .map(|angle| middle + Vec2::from_angle(angle) * radius)
        .collect()
}

pub(super) fn arrow(from: Vec2, direction: Vec2) -> Stroke {
    let tip = from + direction * ARROW;
    let head = |side: Vec2| tip + (side - direction) * ARROW_HEAD;
    vec![from, tip, head(direction.perp()), tip, head(-direction.perp())]
}
