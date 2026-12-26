//! The light of the day as a pure function of one number: the hour, from the first ride in the
//! morning, through the night, to the next morning. After midnight the hours go on: 26 is 2:00.

use std::f32::consts::PI;

use bevy::{camera::Exposure, prelude::*};

/// The hour when the day starts.
pub const MORNING: f32 = 7.0;
/// The hour when the working day ends.
pub const NIGHT: f32 = 22.0;
/// The hour when the night ends and the next day starts: 7:00 again.
pub const NIGHT_ENDS: f32 = MORNING + 24.0;

/// The sun climbs no higher than this, in degrees: the higher it is, the flatter a hole looks.
const HIGHEST_SUN: f32 = 40.5;

/// The hour when the sun is gone and the moon takes its place in the sky.
const SUN_TO_MOON: f32 = 18.5;

/// The hour when the sun takes it back: 5:45.
const MOON_TO_SUN: f32 = 29.75;

/// From this hour, the sun that the player sees goes down faster than its light.
const SINKS_FROM: f32 = 15.0;

// The approved colours, from `style/palette.toml` in the `benskin-assets` repository.
pub(crate) const SKY_DAY: Color = Color::srgb_u8(0x9e, 0xc7, 0xe0);
const SKY_NIGHT: Color = Color::srgb_u8(0x1b, 0x23, 0x40);
pub(crate) const STREET_LAMP: Color = Color::srgb_u8(0xff, 0xc8, 0x70);

/// What lights the street at one hour, under a dry sky.
///
/// A brightness of 1 shows level ground in its own colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Daylight {
    /// The colour of the sky.
    pub sky: LinearRgba,
    /// From the ground to the sun, or to the moon at night. Its length is 1.
    pub to_the_sun: Vec3,
    /// From the player to where they see the sun or the moon. Its length is 1.
    pub to_its_disc: Vec3,
    /// The colour of the sun or the moon.
    pub sun: LinearRgba,
    /// How bright the sun or the moon makes level ground.
    pub sunlight: f32,
    /// The colour of the light that comes from the whole sky.
    pub glow: LinearRgba,
    /// How bright the sky alone makes the ground.
    pub skylight: f32,
    /// How far the lamps are turned up, from 0 by day to 1 at night.
    pub lamps: f32,
    /// How strong the long shadows of the evening are, from 0 to 1.
    pub evening: f32,
    /// 1 while the sun is up, and 0 at night.
    pub sun_is_up: f32,
}

/// The light at one hour. Between two of them, every number moves in a straight line.
struct Moment {
    hour: f32,
    sky: Color,
    sun: Color,
    sunlight: f32,
    glow: Color,
    skylight: f32,
    lamps: f32,
    evening: f32,
    sun_is_up: f32,
}

const DAY: Moment = Moment {
    hour: 9.0,
    sky: SKY_DAY,
    sun: Color::WHITE,
    sunlight: 0.75,
    glow: Color::WHITE,
    skylight: 0.25,
    lamps: 0.0,
    evening: 0.0,
    sun_is_up: 1.0,
};

/// The sun is high and flattens every hole, so a little more of the light comes from it.
const MIDDAY: Moment = Moment { hour: 10.0, sunlight: 0.78, skylight: 0.22, ..DAY };

const FULL_NIGHT: Moment = Moment {
    hour: 19.75,
    sky: SKY_NIGHT,
    sun: Color::srgb(0.72, 0.82, 1.0),
    sunlight: 0.26,
    glow: Color::srgb(0.72, 0.8, 1.0),
    skylight: 0.13,
    lamps: 1.0,
    evening: 0.0,
    sun_is_up: 0.0,
};

const EARLY: Moment =
    Moment { hour: MORNING, sun: Color::srgb(1.0, 0.96, 0.9), sunlight: 0.7, skylight: 0.3, ..DAY };

const MOMENTS: [Moment; 16] = [
    EARLY,
    DAY,
    MIDDAY,
    Moment { hour: 14.0, ..MIDDAY },
    Moment { hour: 16.0, sunlight: 0.65, skylight: 0.35, ..DAY },
    Moment {
        hour: 17.0,
        sky: Color::srgb_u8(0xb0, 0xc8, 0xd6),
        sun: Color::srgb(1.0, 0.93, 0.8),
        sunlight: 0.55,
        skylight: 0.4,
        evening: 1.0,
        ..DAY
    },
    Moment {
        hour: 17.5,
        sky: Color::srgb_u8(0xde, 0xc4, 0x9e),
        sun: Color::srgb(1.0, 0.87, 0.67),
        sunlight: 0.5,
        glow: Color::srgb(1.0, 0.95, 0.94),
        skylight: 0.4,
        evening: 1.0,
        ..DAY
    },
    Moment {
        hour: 18.0,
        sky: Color::srgb_u8(0xe6, 0xa2, 0x72),
        sun: Color::srgb(1.0, 0.77, 0.52),
        sunlight: 0.45,
        glow: Color::srgb(1.0, 0.9, 0.92),
        skylight: 0.36,
        evening: 1.0,
        ..DAY
    },
    Moment {
        hour: 18.5,
        sky: Color::srgb_u8(0x96, 0x6c, 0x7c),
        sun: Color::srgb(1.0, 0.62, 0.42),
        sunlight: 0.0,
        glow: Color::srgb(0.92, 0.84, 1.0),
        skylight: 0.4,
        lamps: 0.6,
        evening: 1.0,
        ..DAY
    },
    // From here to the night, the moon comes up.
    Moment {
        hour: 19.0,
        sky: Color::srgb_u8(0x44, 0x42, 0x66),
        sunlight: 0.14,
        skylight: 0.3,
        ..FULL_NIGHT
    },
    FULL_NIGHT,
    Moment { hour: 28.5, ..FULL_NIGHT },
    Moment {
        hour: 29.25,
        sky: Color::srgb_u8(0x3c, 0x42, 0x66),
        sunlight: 0.14,
        skylight: 0.3,
        ..FULL_NIGHT
    },
    // The moon is gone, and the sun comes up.
    Moment {
        hour: MOON_TO_SUN,
        sky: Color::srgb_u8(0x8a, 0x76, 0x8a),
        sun: Color::srgb(1.0, 0.7, 0.5),
        sunlight: 0.0,
        glow: Color::srgb(0.9, 0.86, 1.0),
        skylight: 0.4,
        lamps: 0.6,
        evening: 1.0,
        ..DAY
    },
    Moment {
        hour: 30.25,
        sky: Color::srgb_u8(0xdc, 0xb8, 0x9c),
        sun: Color::srgb(1.0, 0.82, 0.6),
        sunlight: 0.45,
        glow: Color::srgb(1.0, 0.93, 0.95),
        skylight: 0.36,
        evening: 1.0,
        ..DAY
    },
    Moment { hour: NIGHT_ENDS, ..EARLY },
];

impl Daylight {
    /// The light at this hour. Before the morning and after the next one, it no longer changes.
    #[must_use]
    pub fn at(hour: f32) -> Self {
        let hour = hour.clamp(MORNING, NIGHT_ENDS);
        let after = MOMENTS.iter().position(|moment| moment.hour > hour);
        let [.., last] = &MOMENTS;
        let (from, to) = match after {
            Some(after) => (&MOMENTS[after.saturating_sub(1)], &MOMENTS[after]),
            None => (last, last),
        };
        let share =
            if to.hour > from.hour { (hour - from.hour) / (to.hour - from.hour) } else { 0.0 };
        let mix = |from: f32, to: f32| from + (to - from) * share;
        // A mix of a colour with itself differs from it in the last digit.
        let blend = |from: Color, to: Color| {
            if from == to { from.into() } else { from.to_linear().mix(&to.to_linear(), share) }
        };
        Self {
            sky: blend(from.sky, to.sky),
            to_the_sun: to_the_sun(hour),
            to_its_disc: to_its_disc(hour),
            sun: blend(from.sun, to.sun),
            sunlight: mix(from.sunlight, to.sunlight),
            glow: blend(from.glow, to.glow),
            skylight: mix(from.skylight, to.skylight),
            lamps: mix(from.lamps, to.lamps),
            evening: mix(from.evening, to.evening),
            sun_is_up: mix(from.sun_is_up, to.sun_is_up),
        }
    }

    /// The illuminance that makes level ground as bright as `sunlight` says, in lux.
    #[must_use]
    pub fn illuminance(&self) -> f32 {
        self.sunlight * PI / (self.to_the_sun.y * Exposure::default().exposure())
    }

    /// The brightness of the light from the sky, in candelas per square metre.
    #[must_use]
    pub fn sky_brightness(&self) -> f32 {
        Self::in_candelas(self.skylight)
    }

    /// How strong a light from all sides must be to make the ground this bright.
    pub(crate) fn in_candelas(brightness: f32) -> f32 {
        brightness / Exposure::default().exposure()
    }

    /// How bright level ground is without any lamp.
    #[must_use]
    pub fn level(&self) -> f32 {
        self.sunlight + self.skylight
    }
}

/// The sun rises on the right of a player who rides down the street, and sets on the left. It stays
/// behind them and is never high, unlike the real sun over Cameroon: the light then comes from the
/// side of each bump and hole, and shows its shape.
fn to_the_sun(hour: f32) -> Vec3 {
    // The moon stands still. It takes the place of the sun while neither of them shines.
    let hour = if hour < MOON_TO_SUN { hour } else { hour - 24.0 };
    let (aside, up) = if hour < SUN_TO_MOON {
        let share = (hour - 5.5) / 13.0;
        (50.0 - 100.0 * share, (16.0 + 29.0 * (PI * share).sin().max(0.0)).min(HIGHEST_SUN))
    } else {
        (38.0, 29.0)
    };
    let (aside, up) = (aside.to_radians(), up.to_radians());
    Vec3::new(aside.sin() * up.cos(), up.sin(), aside.cos() * up.cos())
}

/// Where the player sees the sun or the moon. In the morning the sun comes up from behind the horizon,
/// and in the evening it goes down there,
/// but its light stays a little higher: with light along the ground, all of the street would be in
/// the shade.
fn to_its_disc(hour: f32) -> Vec3 {
    let light = to_the_sun(hour);
    let share = if (SINKS_FROM..SUN_TO_MOON).contains(&hour) {
        (hour - SINKS_FROM) / (SUN_TO_MOON - SINKS_FROM)
    } else if (MOON_TO_SUN..NIGHT_ENDS).contains(&hour) {
        (NIGHT_ENDS - hour) / (NIGHT_ENDS - MOON_TO_SUN)
    } else {
        return light;
    };
    let up = light.y.asin() + (-0.06 - light.y.asin()) * share * share;
    (light.xz().normalize() * up.cos()).extend(up.sin()).xzy()
}

/// The hour that the player asked to start at, if any: `BENSKIN_HOUR=20` on a computer, or
/// `?hour=20` at the end of the address in a browser.
#[must_use]
pub fn asked_hour() -> Option<f32> {
    let asked = asked()?;
    let hour = read_hour(&asked);
    if hour.is_none() {
        warn!("the hour {asked:?} is not a number from 0 to 24: the day starts at {MORNING}");
    }
    hour
}

#[cfg(target_arch = "wasm32")]
fn asked() -> Option<String> {
    let address = web_sys::window()?.location().search().ok()?;
    hour_in_address(&address).map(String::from)
}

#[cfg(not(target_arch = "wasm32"))]
fn asked() -> Option<String> {
    std::env::var("BENSKIN_HOUR").ok()
}

/// The value of `hour` in the part of an address after its question mark.
#[cfg(any(target_arch = "wasm32", test))]
fn hour_in_address(search: &str) -> Option<&str> {
    search.trim_start_matches('?').split('&').find_map(|pair| pair.strip_prefix("hour="))
}

fn read_hour(text: &str) -> Option<f32> {
    text.trim().parse().ok().and_then(by_the_clock)
}

/// The hour of the day that a clock with 24 hours shows, or `None` for no hour at all. The hours
/// before the morning belong to the night of the day before.
#[must_use]
pub fn by_the_clock(hour: f32) -> Option<f32> {
    let is_night = hour < MORNING;
    (0.0..=24.0).contains(&hour).then_some(if is_night { hour + 24.0 } else { hour })
}

#[cfg(test)]
mod tests;
