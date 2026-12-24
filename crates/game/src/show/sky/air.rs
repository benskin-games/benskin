//! The light, the wind and the rain at one moment.

use benskin_sim::weather::Weather;
use bevy::prelude::*;

use super::LATERITE_DUST;
use crate::{
    daylight::Daylight,
    view::{CREAM, SHEET_METAL},
};

/// Time in which the air closes two thirds of the gap to the next weather, in seconds.
const CHANGE: f32 = 7.0;
/// The share of what the weather does to the sun that it does to the moon. The moon is what shows
/// the road at night, so the rain leaves 0.75 of it, and not the 0.4 that it leaves of the sun.
const DONE_TO_THE_MOON: f32 = 5.0 / 12.0;
/// How much of the sky the dust of a strong sun hides.
const DUSTY_SKY: f32 = 0.3;
/// Share of its colour by day that the sky keeps under the clouds of the rain.
const UNDER_THE_CLOUDS: f32 = 0.6;
/// How far the colour of the sky at the horizon goes to the colour of the sun, on a dry day. Damp and
/// dust in the air scatter its light.
const PALE_HORIZON: f32 = 0.62;

/// What the weather does to the light of the hour. It moves slowly from one weather to the next.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Air {
    /// Share of the sunlight, or of the moonlight, that comes through.
    pub(super) sunlight: f32,
    /// Share of the light from the sky.
    pub(super) sky_light: f32,
    /// How hard the shadows of the sun are, from 0 for none to 1.
    shadows: f32,
    /// Share of the view that a haze takes away. It grows with the square of the distance.
    pub(super) haze: f32,
    /// How well the clouds of an ordinary day show, from 0 for a clear sky to 1.
    pub(super) fair: f32,
    /// How well the dark clouds show, from 0 for none to 1.
    pub(super) storm: f32,
    /// From 0 for none to 1 for the heaviest.
    pub(super) rain: f32,
    /// From 0 for none to 1 for the strongest.
    pub(super) wind: f32,
    /// How much dust hangs in the air, from 0 for none to 1.
    dust: f32,
}

impl Air {
    pub(super) fn dry() -> Self {
        Self {
            sunlight: 1.0,
            sky_light: 1.0,
            shadows: 0.0,
            haze: 0.0022,
            fair: 1.0,
            storm: 0.0,
            rain: 0.0,
            wind: 0.0,
            dust: 0.0,
        }
    }

    /// From 0 for none to 1 for the heaviest.
    pub(crate) fn rain(&self) -> f32 {
        self.rain
    }

    /// From 0 for none to 1 for the strongest.
    pub(crate) fn wind(&self) -> f32 {
        self.wind
    }

    /// How much dust hangs in the air, from 0 for none to 1.
    pub(crate) fn dust(&self) -> f32 {
        self.dust
    }

    pub(super) fn of(weather: Weather) -> Self {
        match weather {
            Weather::Dry => Self::dry(),
            Weather::StrongSun => Self {
                sunlight: 1.25,
                // Its dust scatters the light, so a shadow is not black.
                sky_light: 1.5,
                shadows: 1.0,
                haze: 0.0035,
                fair: 0.0,
                dust: 1.0,
                ..Self::dry()
            },
            Weather::Rain => Self {
                sunlight: 0.4,
                sky_light: 1.6,
                shadows: 0.0,
                haze: 0.009,
                fair: 0.0,
                storm: 1.0,
                rain: 1.0,
                wind: 0.0,
                dust: 0.0,
            },
        }
    }

    /// Share of the light of the sun or the moon that comes through at this hour.
    pub(super) fn through(&self, light: &Daylight) -> f32 {
        let moon = 1.0 + (self.sunlight - 1.0) * DONE_TO_THE_MOON;
        moon + (self.sunlight - moon) * light.sun_is_up
    }

    /// The colour of the sky at this hour. Clouds of the rain hide the colours of the evening, and
    /// dust in a strong sun makes it paler.
    pub(super) fn sky(&self, light: &Daylight) -> LinearRgba {
        // Squared: seen from the lit street, the sky darkens sooner than the ground.
        let level = UNDER_THE_CLOUDS * light.level().powi(2);
        let clouds = SHEET_METAL.to_linear().to_vec3() * light.glow.to_vec3() * level;
        let dust = LATERITE_DUST.mix(&CREAM, 0.8).to_linear().to_vec3() * light.level().powi(2);
        light
            .sky
            .mix(&LinearRgba::from_vec3(dust), DUSTY_SKY * self.dust)
            .mix(&LinearRgba::from_vec3(clouds), self.storm)
            .with_alpha(1.0)
    }

    /// The colour of the sky just above the ground, and of all that fades into the distance. Under
    /// the clouds of the rain and at night, it is the colour of the whole sky.
    pub(super) fn horizon(&self, light: &Daylight) -> LinearRgba {
        let pale = light.sun.to_vec3() * light.level().powi(2);
        let share = PALE_HORIZON * light.sun_is_up * (1.0 - self.storm);
        self.sky(light).mix(&LinearRgba::from_vec3(pale), share).with_alpha(1.0)
    }

    /// How far the shadows of the sun reach at this hour, from 0 to 1 for as far as the level
    /// draws them. They grow out of nothing, so that none of them appears at once.
    pub(super) fn shadow_reach(&self, light: &Daylight) -> f32 {
        let hardest = self.shadows.max(light.evening) * light.sun_is_up * (1.0 - self.storm);
        // The air never quite reaches the next weather.
        (1.25 * hardest).min(1.0)
    }

    pub(super) fn fog(&self, horizon: LinearRgba) -> DistanceFog {
        DistanceFog {
            color: horizon.into(),
            falloff: FogFalloff::ExponentialSquared { density: self.haze },
            ..default()
        }
    }

    /// The air that this weather leads to, with the clues of the next one.
    pub(super) fn towards(weather: Weather, coming: Option<Weather>) -> Self {
        let now = Self::of(weather);
        match (weather, coming) {
            (_, None) => now,
            // The rain itself never starts early.
            (_, Some(Weather::Rain)) => Self { rain: 0.0, wind: 1.0, ..Self::of(Weather::Rain) },
            (_, Some(next)) => now.mix(Self::of(next), 0.5),
        }
    }

    /// The air a moment later, on its way to `target`.
    pub(super) fn next(self, target: Self, seconds: f32) -> Self {
        self.mix(target, 1.0 - (-seconds / CHANGE).exp())
    }

    fn mix(self, other: Self, share: f32) -> Self {
        let mix = |from: f32, to: f32| from + (to - from) * share;
        Self {
            sunlight: mix(self.sunlight, other.sunlight),
            sky_light: mix(self.sky_light, other.sky_light),
            shadows: mix(self.shadows, other.shadows),
            haze: mix(self.haze, other.haze),
            fair: mix(self.fair, other.fair),
            storm: mix(self.storm, other.storm),
            rain: mix(self.rain, other.rain),
            wind: mix(self.wind, other.wind),
            dust: mix(self.dust, other.dust),
        }
    }
}
