//! The light, the wind and the rain at one moment.

use benskin_sim::{clouds::Clouds, country::Laid, weather::Weather};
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

/// The haze of the thickest fog of the morning. Like the heaviest rain, it never hides the road that a
/// rider needs to see.
const THICKEST_FOG: f32 = 0.009;

/// The haze starts to hide what is behind the furthest trees, and hides all of it. A dry day and a strong
/// sun have less.
const CLOSES: (f32, f32) = (0.0036, 0.0052);

/// Below this share of low clouds, the sun shines as in a clear sky.
const OPEN_SKY: f32 = 0.35;
/// How much of the sunlight a sky full of white clouds takes away.
const BEHIND_WHITE_CLOUDS: f32 = 0.3;

/// How much of the sunlight the shade takes away on a clear dry day, and at most.
const CLEAR_SHADE: f32 = 0.88;
const DARKEST_SHADE: f32 = 0.95;

/// What the weather does to the light of the hour. It moves slowly from one weather to the next.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Air {
    /// Share of the sunlight, or of the moonlight, that comes through.
    pub(super) sunlight: f32,
    /// Share of the light from the sky.
    pub(crate) sky_light: f32,
    /// How hard the shadows of the sun are, from 0 for none to 1.
    pub(super) shadows: f32,
    /// Share of the view that a haze takes away. It grows with the square of the distance.
    pub(super) haze: f32,
    /// How thick the fog of the morning is, from 0 for none to 1. The haze holds it too.
    pub(crate) fog: f32,
    /// Share of the sky that low, round clouds cover.
    pub(crate) low_clouds: f32,
    /// Share of the sky that high, thin clouds cover.
    pub(crate) high_clouds: f32,
    /// How far the dark clouds came, from 0 for not at all to 1 for the whole sky.
    pub(crate) storm: f32,
    /// From 0 for none to 1 for the heaviest.
    pub(super) rain: f32,
    /// From 0 for none to 1 for the strongest.
    pub(super) wind: f32,
    /// How much dust hangs in the air, from 0 for none to 1.
    dust: f32,
}

impl Air {
    pub(crate) fn dry() -> Self {
        Self {
            sunlight: 1.0,
            sky_light: 1.0,
            shadows: 0.0,
            haze: 0.0022,
            fog: 0.0,
            low_clouds: 0.3,
            high_clouds: 0.5,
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
                dust: 1.0,
                ..Self::dry()
            },
            Weather::Rain => Self {
                sunlight: 0.4,
                sky_light: 1.6,
                shadows: 0.0,
                haze: 0.0103,
                fog: 0.0,
                low_clouds: 1.0,
                high_clouds: 1.0,
                storm: 1.0,
                rain: 1.0,
                wind: 0.0,
                dust: 0.0,
            },
        }
    }

    /// Share of the light of the sun or the moon that comes through at this hour.
    pub(crate) fn through(&self, light: &Daylight) -> f32 {
        let moon = 1.0 + (self.sunlight - 1.0) * DONE_TO_THE_MOON;
        // White clouds take a little of the light too. What the dark ones take is known already.
        let share = ((self.low_clouds - OPEN_SKY) / (1.0 - OPEN_SKY)).max(0.0);
        let passes = 1.0 - BEHIND_WHITE_CLOUDS * share * (1.0 - self.storm);
        passes * (moon + (self.sunlight - moon) * light.sun_is_up)
    }

    /// The colour of the sky at this hour. Clouds of the rain hide the colours of the evening, and
    /// dust in a strong sun makes it paler.
    pub(super) fn sky(&self, light: &Daylight) -> LinearRgba {
        let dust = LATERITE_DUST.mix(&CREAM, 0.8).to_linear().to_vec3() * light.level().powi(2);
        light
            .sky
            .mix(&LinearRgba::from_vec3(dust), DUSTY_SKY * self.dust)
            .mix(&Self::under_the_storm(light), self.storm)
            .with_alpha(1.0)
    }

    /// The colour of the clouds of the rain, seen from below.
    pub(super) fn under_the_storm(light: &Daylight) -> LinearRgba {
        // Squared: seen from the lit street, the sky darkens sooner than the ground.
        let level = UNDER_THE_CLOUDS * light.level().powi(2);
        LinearRgba::from_vec3(SHEET_METAL.to_linear().to_vec3() * light.glow.to_vec3() * level)
    }

    /// The colour of the sky just above the ground, and of all that fades into the distance. Under
    /// the clouds of the rain and at night, it is the colour of the whole sky.
    pub(super) fn horizon(&self, light: &Daylight) -> LinearRgba {
        let pale = light.sun.to_vec3() * light.level().powi(2);
        let share = PALE_HORIZON * light.sun_is_up * (1.0 - self.storm);
        self.sky(light).mix(&LinearRgba::from_vec3(pale), share).with_alpha(1.0)
    }

    /// How dark the shadows of the sun are at this hour, from 0 for none to 1. All of them darken
    /// together, near and far, so that none of them appears as the player comes closer.
    pub(super) fn shadow_strength(&self, light: &Daylight) -> f32 {
        let hardest = self.shadows.max(light.evening) * light.sun_is_up * (1.0 - self.storm);
        // The air never quite reaches the next weather.
        (1.25 * hardest).min(1.0)
    }

    /// The share of the sunlight that the shade of a house or a tree takes away, from 0 to 1. White
    /// clouds make it paler, and the dark ones leave none.
    pub(crate) fn shade(&self, light: &Daylight) -> f32 {
        let clouds = ((self.low_clouds - OPEN_SKY) / (1.0 - OPEN_SKY)).max(0.0);
        let usual = CLEAR_SHADE * (1.0 - 0.25 * clouds) * light.sun_is_up * (1.0 - self.storm);
        usual.max(self.shadow_strength(light) * DARKEST_SHADE)
    }

    /// How much the haze hides of what is behind the furthest trees, from 0 to 1. Those trees have the colour
    /// of the haze then. The mountains and the low sky behind them need it too, or their outline shows
    /// as a pale wall with a torn edge.
    pub(crate) fn closes(&self) -> f32 {
        let (from, to) = CLOSES;
        let share = ((self.haze - from) / (to - from)).clamp(0.0, 1.0);
        share * share * (3.0 - 2.0 * share)
    }

    pub(super) fn fog(&self, horizon: LinearRgba, laid: Laid) -> DistanceFog {
        let (sin, cos) = laid.turn.sin_cos();
        DistanceFog {
            color: horizon.into(),
            falloff: FogFalloff::ExponentialSquared { density: self.haze },
            // Without alpha, no light shines in the haze, so `country.wesl` has these numbers.
            directional_light_color: LinearRgba::new(cos, sin, laid.at.0, 0.0).into(),
            directional_light_exponent: laid.at.1,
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

    /// The same air while it rains this hard, from 0 to 1. Under a light rain, one sees further and it
    /// is less dark. Before and after a rain, nothing changes.
    pub(super) fn raining(self, rainfall: f32) -> Self {
        if rainfall == 0.0 {
            return self;
        }
        let light = Self { sunlight: 0.65, haze: 0.0045, rain: 0.0, ..self };
        light.mix(self, rainfall)
    }

    /// The same air under these clouds.
    pub(super) fn under(self, clouds: Clouds) -> Self {
        Self { low_clouds: clouds.low, high_clouds: clouds.high, ..self }
    }

    /// The same air in a fog this thick, from 0 to 1. A rain that hides more stays as it is.
    pub(super) fn in_the_fog(self, thickness: f32) -> Self {
        let haze = self.haze + (THICKEST_FOG - self.haze).max(0.0) * thickness;
        Self { haze, fog: thickness, ..self }
    }

    /// The same air with this wind.
    pub(super) fn in_the_wind(self, wind: f32) -> Self {
        Self { wind, ..self }
    }

    /// The same air before the dark clouds came.
    pub(super) fn without_the_storm(self) -> Self {
        Self { storm: 0.0, ..self }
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
            fog: mix(self.fog, other.fog),
            low_clouds: mix(self.low_clouds, other.low_clouds),
            high_clouds: mix(self.high_clouds, other.high_clouds),
            storm: mix(self.storm, other.storm),
            rain: mix(self.rain, other.rain),
            wind: mix(self.wind, other.wind),
            dust: mix(self.dust, other.dust),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sky::NOWHERE;

    /// `haze.wesl` draws only this kind of haze, and no light of the sun in it.
    #[test]
    fn the_shaders_know_the_haze_of_every_weather() {
        for weather in [Weather::Dry, Weather::StrongSun, Weather::Rain] {
            let fog = Air::of(weather).fog(LinearRgba::WHITE, NOWHERE);
            assert!(matches!(fog.falloff, FogFalloff::ExponentialSquared { .. }), "{weather:?}");
            assert_eq!(fog.directional_light_color.alpha(), 0.0, "{weather:?}");
        }
    }

    #[test]
    fn haze_hides_the_mountains_only_when_it_hides_the_furthest_trees() {
        // How much of a tree at the end of the map one still sees.
        let tree = |air: Air| (-(400.0 * air.haze).powi(2)).exp();
        let rain = Air::towards(Weather::Rain, None);
        assert!(tree(rain) < 0.05 && rain.closes() > 0.99, "{rain:?}");
        for clear in [Air::dry(), Air::towards(Weather::StrongSun, None)] {
            assert!(tree(clear) > 0.05 && clear.closes() < 0.01, "{clear:?}");
        }
    }
}
