//! The weather of a day, and what clients make of it.

use fastrand::Rng;

use crate::tariffs::Durations;

/// The shortest spell of weather, in seconds.
const MIN_SPELL: u32 = 300;
/// The longest spell of weather, in seconds.
const MAX_SPELL: u32 = 600;
/// How far ahead the next weather is announced, in seconds.
const WARNING: u32 = 45;

/// Seconds of rain that soak a dry street.
const SOAKS_IN: f32 = 40.0;
/// Seconds that dry a soaked street in mild weather.
const DRIES_IN: f32 = 120.0;
/// Seconds that dry a soaked street in strong sun.
const DRIES_IN_THE_SUN: f32 = 60.0;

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
}

/// The weather of one day, as spells in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Sky {
    spells: Vec<Spell>,
    /// In seconds. A sky that never changes has none.
    length: Option<u32>,
}

fn draw_weather(rng: &mut Rng, previous: Option<Weather>) -> Weather {
    loop {
        let weather = match rng.u8(0..4) {
            0 | 1 => Weather::Dry,
            2 => Weather::StrongSun,
            _ => Weather::Rain,
        };
        let allowed = match previous {
            Some(last) => weather != last,
            None => weather != Weather::Rain,
        };
        if allowed {
            return weather;
        }
    }
}

impl Sky {
    /// The sky of a day from a seed. The same seed always gives the same sky.
    #[must_use]
    pub fn of_day(seed: u64, day: u32) -> Self {
        let mut rng = Rng::with_seed(seed);
        let mut spells = Vec::new();
        let mut start = 0;
        let mut previous = None;
        loop {
            let weather = draw_weather(&mut rng, previous);
            spells.push(Spell { start, weather });
            previous = Some(weather);
            if start >= day {
                break;
            }
            let next = start.saturating_add(rng.u32(MIN_SPELL..=MAX_SPELL));
            if next >= day {
                break;
            }
            start = next;
        }
        Self { spells, length: Some(day) }
    }

    /// One weather all day.
    #[must_use]
    pub fn always(weather: Weather) -> Self {
        Self { spells: vec![Spell { start: 0, weather }], length: None }
    }

    /// How long the day lasts, in seconds. A sky that never changes belongs to no day.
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

    /// The second when the weather changes next, and the weather that starts then.
    #[must_use]
    pub fn next_change(&self, second: u32) -> Option<(u32, Weather)> {
        let next = self.spells.iter().find(|spell| spell.start > second)?;
        Some((next.start, next.weather))
    }

    /// The next weather when it starts within the warning, else nothing.
    #[must_use]
    pub fn coming(&self, second: u32) -> Option<Weather> {
        let (start, weather) = self.next_change(second)?;
        (start - second <= WARNING).then_some(weather)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::comfort::{Comfort, Mood};

    const SEEDS: u64 = 200;
    const DAY: u32 = 1800;

    fn skies() -> impl Iterator<Item = Sky> {
        (0..SEEDS).map(|seed| Sky::of_day(seed, DAY))
    }

    #[test]
    fn same_seed_gives_the_same_sky() {
        assert_eq!(Sky::of_day(7, DAY), Sky::of_day(7, DAY));
    }

    #[test]
    fn a_day_always_has_at_least_one_spell() {
        assert_eq!(Sky::of_day(0, 0).spells.len(), 1);
    }

    #[test]
    fn spells_last_between_five_and_ten_minutes_and_change_weather() {
        for sky in skies() {
            assert!(!sky.spells.is_empty());
            assert_eq!(sky.spells[0].start, 0);
            for (index, pair) in sky.spells.windows(2).enumerate() {
                let length = pair[1].start - pair[0].start;
                assert!(
                    (MIN_SPELL..=MAX_SPELL).contains(&length),
                    "spell {index} lasts {length} seconds"
                );
                assert_ne!(pair[0].weather, pair[1].weather);
            }
        }
    }

    #[test]
    fn rain_never_starts_a_day() {
        for sky in skies() {
            assert_ne!(sky.at(0), Weather::Rain);
        }
    }

    #[test]
    fn every_change_is_announced_for_the_whole_warning() {
        for sky in skies() {
            for pair in sky.spells.windows(2) {
                let start = pair[1].start;
                let weather = pair[1].weather;
                for lead in 1..=45 {
                    assert_eq!(sky.coming(start - lead), Some(weather));
                }
                assert_eq!(sky.coming(start - 46), None);
                assert_ne!(sky.coming(start), Some(weather));
            }
        }
    }

    #[test]
    fn each_change_leads_to_the_weather_that_starts_then() {
        for sky in skies() {
            let mut second = 0;
            while let Some((start, weather)) = sky.next_change(second) {
                assert!(start > second);
                assert_ne!(sky.at(start - 1), weather);
                assert_eq!(sky.at(start), weather);
                second = start;
            }
            assert_eq!(sky.at(second), sky.at(u32::MAX));
        }
    }

    #[test]
    fn rain_soaks_the_street_faster_than_the_sun_dries_it_and_the_sun_faster_than_mild_weather() {
        let seconds_until = |weather: Weather, from: f32, to: f32| {
            let mut wetness = from;
            (1..1_000).find(|_| {
                wetness = weather.soak(wetness, 1.0);
                (wetness - to).abs() < 1e-3
            })
        };
        assert_eq!(seconds_until(Weather::Rain, 0.0, 1.0), Some(40));
        assert_eq!(seconds_until(Weather::StrongSun, 1.0, 0.0), Some(60));
        assert_eq!(seconds_until(Weather::Dry, 1.0, 0.0), Some(120));
    }

    #[test]
    fn a_street_is_never_wetter_than_soaked_nor_drier_than_dry() {
        assert_eq!(Weather::Rain.soak(0.9, 1_000.0), 1.0);
        assert_eq!(Weather::StrongSun.soak(0.1, 1_000.0), 0.0);
        assert_eq!(Weather::Dry.soak(0.1, 1_000.0), 0.0);
    }

    #[test]
    fn the_last_spell_lasts_for_ever() {
        for sky in skies() {
            let last = sky.spells.last().expect("a sky has at least one spell");
            assert_eq!(sky.at(last.start), last.weather);
            assert_eq!(sky.at(u32::MAX), last.weather);
        }
    }

    #[test]
    fn a_steady_sky_never_announces_anything() {
        for weather in [Weather::Dry, Weather::StrongSun, Weather::Rain] {
            let sky = Sky::always(weather);
            for second in 0..2_000 {
                assert_eq!(sky.at(second), weather);
                assert_eq!(sky.coming(second), None);
            }
        }
    }

    #[test]
    fn the_weather_sets_the_patience_of_an_unsheltered_client() {
        assert_eq!(Weather::Dry.patience(false), 1.0);
        assert_eq!(Weather::StrongSun.patience(false), 0.7);
        assert_eq!(Weather::Rain.patience(false), 0.8);
    }

    #[test]
    fn shelter_keeps_the_ordinary_patience_and_stops_every_refusal() {
        for weather in [Weather::Dry, Weather::StrongSun, Weather::Rain] {
            assert_eq!(weather.patience(true), Weather::Dry.patience(false));
            for roll in [0.0, 0.1, 0.14, 0.39, 0.9] {
                assert!(!weather.refuses(true, roll));
            }
        }
    }

    #[test]
    fn a_careful_driver_keeps_a_client_calm_in_every_weather_without_shelter() {
        for weather in [Weather::Dry, Weather::StrongSun, Weather::Rain] {
            let mut client = Comfort::with_patience(weather.patience(false));
            for _ in 0..500 {
                client.jolt(1.2);
            }
            assert_eq!(client.mood(), Mood::Calm, "{weather:?} shook the client");
        }
    }

    #[test]
    fn no_client_refuses_in_dry_weather_even_with_roll_zero() {
        assert!(!Weather::Dry.refuses(false, 0.0));
    }

    #[test]
    fn the_refusal_chance_is_respected_on_both_sides_of_the_limit() {
        assert!(Weather::StrongSun.refuses(false, 0.149));
        assert!(!Weather::StrongSun.refuses(false, 0.151));
        assert!(Weather::Rain.refuses(false, 0.399));
        assert!(!Weather::Rain.refuses(false, 0.401));
    }

    #[test]
    fn only_rain_brings_the_next_client_sooner() {
        let time = Durations {
            day: DAY,
            ride: 80,
            saved_by_rain: 10,
            board: 10,
            refusal: 15,
            shop_visit: 60,
            load: 20,
            tie: 8,
            fetch: 25,
            chase: 20,
            deposit: 20,
            repair: 40,
            pay: 5,
            mend: 6,
            detour: 40,
            park: 0,
            new_bike: 0,
            saved_by_a_crowd: 30,
            next_client: 15,
            help: 20,
            search: 50,
            lights_near: 20,
            lights_far: 75,
            robbery: 60,
            shortcut: 10,
            turn_back: 15,
        };
        assert_eq!(Weather::Rain.ride_time(&time), 70);
        assert_eq!(Weather::StrongSun.ride_time(&time), 80);
        assert_eq!(Weather::Dry.ride_time(&time), 80);
    }
}
