//! The weather of a day, and what clients make of it.

use fastrand::Rng;

use crate::tariffs::Durations;

mod flood;

/// The shortest and the longest rain, in seconds. An hour of the day lasts 120 s. Over Yaoundé, half of
/// all rain ends within an hour and three quarters within two: 2022 to 2025 in the ERA5 archive.
const RAIN_SPELL: (u32, u32) = (90, 240);
/// The shortest and the longest spell without rain, in seconds.
const OPEN_SPELL: (u32, u32) = (120, 360);
/// The shortest spell of all.
#[cfg(test)]
const SHORTEST: u32 = RAIN_SPELL.0;
/// How often rain follows a spell without rain, at each share of the day: it rains most in the middle
/// of the afternoon, and seldom in the evening.
const RAIN_CHANCE: [(f32, f32); 4] = [(0.0, 0.3), (0.3, 0.45), (0.55, 0.75), (1.0, 0.25)];
/// How often a day starts with a strong sun, and how often one follows a rain. Mornings are mostly grey.
const SUN_AT_THE_START: f32 = 0.4;
const SUN_AFTER_RAIN: f32 = 0.75;
/// Share of the day after which no sun is strong: 18:15, on a day from 7:00 to 22:00.
const SUNSET: f32 = 0.75;
/// The night after a day, as a share of that day: from 22:00 to 7:00, after a day from 7:00 to 22:00.
const NIGHT: (u32, u32) = (3, 5);
/// How often a rain is torrential. Every other one is light or steady.
const TORRENTIAL: f32 = 0.5;
/// How hard each kind falls, as a share of the heaviest rain.
const DOWNPOUR: (f32, f32) = (0.85, 1.0);
const LIGHTER: (f32, f32) = (0.25, 0.6);
/// The strength of the rains has its own dice, so that it never moves the weather itself.
const STRENGTH_SEED: u64 = 0x7e4a_11f0_5c3d;
/// How long the first gusts of a rain last, in seconds. Before it, the wind blows during the warning.
const GUSTS: f32 = 35.0;
/// How far ahead the next weather is announced, in seconds.
const WARNING: u32 = 45;

/// Seconds of rain that soak a dry street.
const SOAKS_IN: f32 = 40.0;
/// Seconds that dry a soaked street in mild weather.
const DRIES_IN: f32 = 120.0;
/// Seconds that dry a soaked street in strong sun.
const DRIES_IN_THE_SUN: f32 = 60.0;

/// How long a day of this length lasts with the night after it, in seconds.
#[must_use]
pub fn with_the_night(day: u32) -> u32 {
    day.saturating_add((u64::from(day) * u64::from(NIGHT.0) / u64::from(NIGHT.1)) as u32)
}

/// The weather over a ride.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    /// Clear and mild.
    Dry,
    /// Harsh sun.
    StrongSun,
    /// Falling rain.
    Rain,
}

impl Weather {
    /// Share of a client's ordinary patience for this weather.
    #[must_use]
    pub fn patience(self, sheltered: bool) -> f32 {
        if sheltered {
            return 1.0;
        }
        match self {
            Self::Dry => 1.0,
            Self::StrongSun => 0.7,
            Self::Rain => 0.8,
        }
    }

    /// Whether a client with this `roll` between 0 and 1 refuses the bike.
    #[must_use]
    pub fn refuses(self, sheltered: bool, roll: f32) -> bool {
        if sheltered {
            return false;
        }
        let chance = match self {
            Self::Dry => 0.0,
            Self::StrongSun => 0.15,
            Self::Rain => 0.4,
        };
        roll < chance
    }

    /// How wet the street is after `seconds` of this weather, from 0 when dry to 1 when soaked.
    #[must_use]
    pub fn soak(self, wetness: f32, seconds: f32) -> f32 {
        let change = match self {
            Self::Rain => seconds / SOAKS_IN,
            Self::Dry => -seconds / DRIES_IN,
            Self::StrongSun => -seconds / DRIES_IN_THE_SUN,
        };
        (wetness + change).clamp(0.0, 1.0)
    }

    /// Length of a ride, in seconds. In the rain the next client comes sooner.
    #[must_use]
    pub fn ride_time(self, time: &Durations) -> u32 {
        match self {
            Self::Rain => time.ride.saturating_sub(time.saved_by_rain),
            Self::Dry | Self::StrongSun => time.ride,
        }
    }
}

/// One spell of weather, from its start second onwards.
#[derive(Debug, Clone, PartialEq)]
struct Spell {
    start: u32,
    weather: Weather,
    /// How hard it rains, from 0 for not at all to 1 for the heaviest rain.
    rainfall: f32,
}

/// The weather of one day, as spells in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Sky {
    spells: Vec<Spell>,
    /// In seconds. A sky that never changes has none.
    length: Option<u32>,
}

/// How often rain comes at this share of the day, in a straight line between two shares.
fn rain_chance(share: f32) -> f32 {
    let after = RAIN_CHANCE.iter().position(|(at, _)| *at > share).unwrap_or(RAIN_CHANCE.len() - 1);
    let ((from, less), (to, more)) = (RAIN_CHANCE[after.max(1) - 1], RAIN_CHANCE[after.max(1)]);
    less + (more - less) * ((share - from) / (to - from)).clamp(0.0, 1.0)
}

/// The weather that follows `previous` at this share of the day.
fn draw_weather(rng: &mut Rng, previous: Option<Weather>, share: f32) -> Weather {
    let rains = rng.f32() < rain_chance(share);
    let sun = if previous.is_none() { SUN_AT_THE_START } else { SUN_AFTER_RAIN };
    let shines = rng.f32() < sun;
    match previous {
        // No day starts in the rain.
        None if shines => Weather::StrongSun,
        None => Weather::Dry,
        // After the rain, the sky is often bright at once.
        Some(Weather::Rain) if shines && share < SUNSET => Weather::StrongSun,
        Some(Weather::Rain) => Weather::Dry,
        Some(_) if rains => Weather::Rain,
        Some(Weather::Dry) if share < SUNSET => Weather::StrongSun,
        Some(Weather::Dry | Weather::StrongSun) => Weather::Dry,
    }
}

/// How hard a rain falls: torrential or not, by chance.
fn draw_rainfall(dice: &mut Rng) -> f32 {
    let (least, most) = if dice.f32() < TORRENTIAL { DOWNPOUR } else { LIGHTER };
    least + (most - least) * dice.f32()
}

impl Sky {
    /// The sky of a day from a seed, and of the night after it. The same seed always gives the same sky.
    #[must_use]
    pub fn of_day(seed: u64, day: u32) -> Self {
        let mut rng = Rng::with_seed(seed);
        let mut dice = Rng::with_seed(seed ^ STRENGTH_SEED);
        let mut spells = Vec::new();
        let mut start = 0;
        let mut previous = None;
        let morning = with_the_night(day);
        loop {
            let weather = draw_weather(&mut rng, previous, start as f32 / day.max(1) as f32);
            if previous != Some(weather) {
                let rains = weather == Weather::Rain;
                let rainfall = if rains { draw_rainfall(&mut dice) } else { 0.0 };
                spells.push(Spell { start, weather, rainfall });
            }
            previous = Some(weather);
            if start >= morning {
                break;
            }
            let (shortest, longest) =
                if weather == Weather::Rain { RAIN_SPELL } else { OPEN_SPELL };
            let next = start.saturating_add(rng.u32(shortest..=longest));
            if next >= morning {
                break;
            }
            start = next;
        }
        Self { spells, length: Some(day) }
    }

    /// One weather all day. Rain is the heaviest there is.
    #[must_use]
    pub fn always(weather: Weather) -> Self {
        let rainfall = if weather == Weather::Rain { 1.0 } else { 0.0 };
        Self { spells: vec![Spell { start: 0, weather, rainfall }], length: None }
    }

    /// Rain all day, this hard, from 0 to 1.
    #[must_use]
    pub fn always_raining(rainfall: f32) -> Self {
        let weather = Weather::Rain;
        Self { spells: vec![Spell { start: 0, weather, rainfall }], length: None }
    }

    /// Mild weather all day, right after a rain this hard, from 0 to 1: the rivers never fall.
    #[must_use]
    pub fn just_after_rain(rainfall: f32) -> Self {
        let mut sky = Self::always_raining(rainfall);
        sky.spells.push(Spell { start: 0, weather: Weather::Dry, rainfall: 0.0 });
        sky
    }

    /// How long the day lasts without its night, in seconds. A sky that never changes belongs to no day.
    #[must_use]
    pub fn length(&self) -> Option<u32> {
        self.length
    }

    /// The weather at that second. The last spell lasts for ever.
    #[must_use]
    pub fn at(&self, second: u32) -> Weather {
        self.spells.iter().fold(Weather::Dry, |weather, spell| {
            if spell.start <= second { spell.weather } else { weather }
        })
    }

    /// How hard it rains at that second, from 0 when it does not to 1 for the heaviest rain. A rain
    /// keeps its strength until it ends.
    #[must_use]
    pub fn rainfall(&self, second: u32) -> f32 {
        let now = self.spells.iter().rev().find(|spell| spell.start <= second);
        now.map_or(0.0, |spell| spell.rainfall)
    }

    /// The second when the weather changes next, and the weather that starts then.
    #[must_use]
    pub fn next_change(&self, second: u32) -> Option<(u32, Weather)> {
        let next = self.spells.iter().find(|spell| spell.start > second)?;
        Some((next.start, next.weather))
    }

    /// How strongly the wind blows, from 0 to 1. A storm announces itself with wind, and its first
    /// minute of rain comes with gusts.
    #[must_use]
    pub fn wind(&self, second: u32) -> f32 {
        if self.coming(second) == Some(Weather::Rain) {
            return 1.0;
        }
        let now = self.spells.iter().rev().find(|spell| spell.start <= second);
        match now {
            // Under a sky that never changes, the rain has no beginning.
            Some(spell) if spell.weather == Weather::Rain && self.length.is_some() => {
                let since = (second - spell.start) as f32;
                0.2 + 0.8 * (1.0 - since / GUSTS).max(0.0)
            }
            _ => 0.0,
        }
    }

    /// The next weather when it starts within the warning, else nothing.
    #[must_use]
    pub fn coming(&self, second: u32) -> Option<Weather> {
        let (start, weather) = self.next_change(second)?;
        (start - second <= WARNING).then_some(weather)
    }
}

#[cfg(test)]
mod tests;
