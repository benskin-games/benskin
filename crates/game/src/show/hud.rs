//! What the player sees over the street: a light mark under each thumb, and the hints of the
//! first rides. Two thumbs that slide together swap the halves. The only button is in
//! `settings_page`.

use bevy::{
    app::RunFixedMainLoopSystems, camera::CameraUpdateSystems, prelude::*,
    transform::TransformSystems,
};

use crate::{
    bike::Controls, dashboard::Dashboard, look::Device, mirror::not_mirrored, on_foot::on_the_bike,
    settings_page::riding, sign::SignPlugin, touch::Halves,
};

mod bent_wheel;
mod drawing;
mod pinch;

pub use bent_wheel::BentWheelPlugin;
use drawing::{Overlay, Ride, Stroke, arrow, draw, fit_lines_to_screen, ring};
use pinch::{Finger, SwapHint, fingers, pinch, swap_halves, time_swap_hint};
pub use words::HintWordsPlugin;

mod words;

/// Radius of the mark under a thumb. All sizes here are in logical pixels.
const MARK_RADIUS: f32 = 30.0;
/// Nothing is drawn closer to the sides or to the bottom than this: a notch, a rounded corner
/// and the system's gesture bar are there.
const SAFE_SIDE: f32 = 72.0;
const SAFE_BOTTOM: f32 = 28.0;
/// How far each arrow of a hint reaches.
const ARROW: f32 = 40.0;
/// Room between the middle of a thumb and an arrow beside it, so the thumb never hides it.
const BESIDE: f32 = MARK_RADIUS + 14.0;
/// The furthest that a hint goes from its middle.
const REACH: f32 = BESIDE + ARROW;
/// The mark of a hint that asks to press.
const PRESS_RADIUS: f32 = 10.0;
/// Steering this far, out of 1, shows that the player knows the gesture.
const STEERED: f32 = 0.3;

/// The gestures that the player has already used.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Learned {
    steer: bool,
    accelerate: bool,
    brake: bool,
}

impl Learned {
    /// Every gesture learned: no hint shows.
    pub const ALL: Self = Self { steer: true, accelerate: true, brake: true };

    /// Remembers what `controls` shows. A player on the keyboard needs no hint for the thumbs.
    fn after(self, controls: Controls, touching: bool) -> Self {
        if !touching {
            return if controls == Controls::default() { self } else { Self::ALL };
        }
        Self {
            steer: self.steer || controls.steer.abs() >= STEERED,
            accelerate: self.accelerate || controls.throttle > 0.0,
            brake: self.brake || controls.throttle < 0.0,
        }
    }
}

/// Whether the thumbs need the lower corners of the screen: on a touchscreen always, and with a
/// gamepad while the hints show there.
pub(crate) fn thumbs_need_the_corners(device: Device, learned: Learned) -> bool {
    device == Device::Touch || (device.shows_hints() && learned != Learned::ALL)
}

/// The marks, the hints, the option that swaps the halves, and the signs above the clients.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        let config = GizmoConfig { depth_bias: -1.0, render_layers: not_mirrored(), ..default() };
        app.add_plugins(SignPlugin)
            .insert_gizmo_config(Overlay, config)
            .init_resource::<Halves>()
            .init_resource::<Learned>()
            .init_resource::<SwapHint>()
            .init_resource::<Device>()
            .init_resource::<Dashboard>()
            // After the input is read, and before the bike moves.
            .add_systems(
                RunFixedMainLoop,
                pinch
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop)
                    .run_if(riding)
                    .run_if(on_the_bike),
            )
            .add_systems(
                Update,
                (
                    swap_halves,
                    (learn, time_swap_hint).chain().run_if(riding).run_if(on_the_bike),
                    fit_lines_to_screen,
                ),
            )
            .add_systems(
                PostUpdate,
                draw.after(TransformSystems::Propagate).after(CameraUpdateSystems).run_if(riding),
            );
    }
}

fn learn(controls: Res<Controls>, device: Option<Res<Device>>, mut learned: ResMut<Learned>) {
    let touches = device.is_none_or(|device| device.gestures());
    let next = learned.after(*controls, touches);
    learned.set_if_neq(next);
}

fn hints(learned: Learned, halves: Halves, fingers: &[Finger], screen: Vec2) -> Vec<Stroke> {
    let mut strokes = Vec::new();
    let middle = screen.x / 2.0;
    let on = |left: bool| fingers.iter().find(|finger| (finger.start.x < middle) == left);

    let steers_on_left = !halves.swapped;
    if !learned.steer {
        let thumb = on(steers_on_left);
        let at = hint_place(thumb, steers_on_left, screen);
        strokes.extend(thumb.is_none().then(|| ring(at, MARK_RADIUS)));
        strokes.extend([Vec2::NEG_X, Vec2::X].map(|side| arrow(at + side * BESIDE, side)));
    }

    let thumb = on(!steers_on_left);
    let at = hint_place(thumb, !steers_on_left, screen);
    if !learned.accelerate {
        strokes.extend([ring(at, MARK_RADIUS), ring(at, PRESS_RADIUS)]);
    } else if !learned.brake {
        let inwards = if steers_on_left { Vec2::NEG_X } else { Vec2::X };
        strokes.extend(thumb.is_none().then(|| ring(at, MARK_RADIUS)));
        strokes.push(arrow(at + inwards * BESIDE, Vec2::Y));
    }
    strokes
}

/// A mark on each half, with an arrow towards the other one.
fn swap_hint(screen: Vec2) -> [Stroke; 4] {
    let left = hint_place(None, true, screen);
    let right = hint_place(None, false, screen);
    [
        ring(left, MARK_RADIUS),
        arrow(left + Vec2::X * BESIDE, Vec2::X),
        ring(right, MARK_RADIUS),
        arrow(right + Vec2::NEG_X * BESIDE, Vec2::NEG_X),
    ]
}

/// The middle of a hint: where the thumb landed, or where it rests before it lands. The hint
/// stays on its half, inside the safe part of the screen.
fn hint_place(thumb: Option<&Finger>, left: bool, screen: Vec2) -> Vec2 {
    let resting = Vec2::new(if left { 0.0 } else { screen.x }, screen.y);
    let wish = thumb.map_or(resting, |finger| finger.start);
    let from_edge = if left { wish.x } else { screen.x - wish.x };
    let from_edge = from_edge.max(SAFE_SIDE + REACH).min(screen.x / 2.0 - REACH);
    Vec2::new(
        if left { from_edge } else { screen.x - from_edge },
        wish.y.max(REACH).min(screen.y - SAFE_BOTTOM - REACH),
    )
}

#[cfg(test)]
mod tests;
