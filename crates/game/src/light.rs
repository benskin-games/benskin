//! The light of the day: one time drives the sun, the sky and the shadows.

use bevy::prelude::*;

/// The time on the street.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct TimeOfDay(f32);

impl TimeOfDay {
    /// The time `hours` after midnight.
    #[must_use]
    pub fn new(_hours: f32) -> Self {
        Self::default()
    }

    /// Hours since midnight.
    #[must_use]
    pub fn hours(self) -> f32 {
        self.0
    }

    /// Reads a time such as `13:00`.
    #[must_use]
    pub fn parse(_text: &str) -> Option<Self> {
        Some(Self::default())
    }
}

/// The time the game starts at.
///
/// # Errors
///
/// Returns the text that is not a time.
pub fn start_time(
    _arguments: impl IntoIterator<Item = String>,
    _built_in: Option<&str>,
) -> Result<TimeOfDay, String> {
    Err(String::new())
}

/// Everything that lights the street at one time.
#[derive(Debug, Clone, Copy)]
pub struct Light {
    /// Unit vector from the ground to the sun.
    pub to_sun: Vec3,
    /// Colour of the sunlight.
    pub sun_color: Color,
    /// Strength of the sunlight, in lux.
    pub illuminance: f32,
    /// Colour of the light from the sky.
    pub sky_color: Color,
    /// Strength of the light from the sky.
    pub sky_brightness: f32,
    /// What shows behind everything.
    pub background: Color,
}

/// The light at `time`.
#[must_use]
pub fn light_at(_time: TimeOfDay) -> Light {
    Light {
        to_sun: Vec3::ZERO,
        sun_color: Color::BLACK,
        illuminance: 0.0,
        sky_color: Color::BLACK,
        sky_brightness: 0.0,
        background: Color::BLACK,
    }
}

/// What a weak phone can lower.
#[derive(Resource, Debug, Clone, Copy)]
pub struct LightSettings {
    /// Whether the sun casts shadows.
    pub shadows: bool,
    /// Width and height of the shadow map, in pixels: a power of two.
    pub shadow_map_size: usize,
    /// How far from the camera shadows reach, in metres.
    pub shadow_distance: f32,
}

impl Default for LightSettings {
    fn default() -> Self {
        Self { shadows: true, shadow_map_size: 2048, shadow_distance: 40.0 }
    }
}

/// Tilts a surface normal further from the vertical.
#[must_use]
pub fn exaggerate(_normal: Vec3) -> Vec3 {
    Vec3::ZERO
}

/// Exaggerates every normal of a mesh that stands in the world with `rotation`.
#[must_use]
pub fn exaggerate_mesh(mesh: Mesh, _rotation: Quat) -> Mesh {
    mesh
}

/// A material without any shine.
#[must_use]
pub fn matte(color: Color) -> StandardMaterial {
    color.into()
}

/// The sun, the sky, the shadows and the clock.
pub struct LightPlugin;

impl Plugin for LightPlugin {
    fn build(&self, _app: &mut App) {}
}
