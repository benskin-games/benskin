//! Looking around: the mouse or the right stick turns the camera, and it comes back behind the
//! bike. The rule is a pure step, tested without a window, next to the touch rule.

use std::sync::Arc;

use bevy::prelude::*;

mod camera;
mod pad;
mod settings;

pub(crate) use camera::wrap_half_turn;
pub use camera::{Look, LookInput, step};
pub use pad::{Pad, deadzone};
pub(crate) use settings::LookChoice;
pub use settings::LookSettings;
use settings::Store;
pub(crate) use settings::beside;

use crate::ports::TextStore;

/// Radians the camera turns per mouse pixel at normal speed.
pub const MOUSE_TURN: f32 = 0.0016;
/// Radians per second the camera turns at full stick, at normal speed.
pub const STICK_TURN: f32 = 2.5;
/// Seconds the camera keeps looking around after the player stops, while the bike moves.
pub const STILL_SECONDS: f32 = 2.0;
/// Most radians per second the camera turns back behind the bike once the wait is over.
pub const RETURN_TURN: f32 = 1.5;
/// Most the camera looks up, in radians.
pub const PITCH_UP: f32 = 0.6;
/// Most the camera looks down, in radians.
pub const PITCH_DOWN: f32 = 0.9;
/// Stick travel that does nothing, out of 1: a stick at rest trembles a little.
pub const STICK_DEADZONE: f32 = 0.15;
/// Key that cycles the look speed.
pub const SPEED_KEY: KeyCode = KeyCode::F3;
/// Key that turns vertical look upside down.
pub const INVERT_KEY: KeyCode = KeyCode::F4;

/// Loads the saved look settings, and changes and saves them with F3 and F4.
pub struct LookPlugin {
    store: Arc<dyn TextStore>,
}

impl LookPlugin {
    /// The plugin keeping the player's look settings in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for LookPlugin {
    fn build(&self, app: &mut App) {
        let saved = self.store.load().and_then(|text| LookSettings::from_text(&text));
        app.init_resource::<Look>()
            .insert_resource(saved.unwrap_or_default())
            .insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(Update, read_keys);
    }
}

/// F3 cycles the look speed and F4 turns vertical look upside down; both are saved at once.
fn read_keys(keys: Res<ButtonInput<KeyCode>>, mut look: LookChoice) {
    if keys.just_pressed(SPEED_KEY) {
        let next = look.now().faster();
        look.choose(next);
    } else if keys.just_pressed(INVERT_KEY) {
        let now = look.now();
        look.choose(LookSettings { invert_vertical: !now.invert_vertical, ..now });
    }
}

/// The device that the player used last. The hints follow it.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Device {
    /// A touchscreen.
    #[default]
    Touch,
    /// A keyboard and a mouse.
    Keys,
    /// A gamepad.
    Gamepad,
}

impl Device {
    /// Whether the device uses the thumb gestures, which the hints teach.
    #[must_use]
    pub fn gestures(self) -> bool {
        matches!(self, Self::Touch | Self::Gamepad)
    }

    /// Whether the device shows the hints.
    #[must_use]
    pub fn shows_hints(self) -> bool {
        matches!(self, Self::Touch | Self::Gamepad)
    }
}

/// Whether the game holds the mouse captured for looking around.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Captured(pub bool);

#[cfg(test)]
mod tests;
