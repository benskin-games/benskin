//! The weather of a day, and what clients make of it.

use fastrand::Rng;

use crate::tariffs::Durations;

/// The shortest spell of weather, in seconds.
const MIN_SPELL: u32 = 300;
/// The longest spell of weather, in seconds.
const MAX_SPELL: u32 = 600;
/// How far ahead the next weather is announced, in seconds.
const WARNING: u32 = 45;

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
        Self { spells }
    }

    /// One weather all day.
    #[must_use]
    pub fn always(weather: Weather) -> Self {
        Self { spells: vec![Spell { start: 0, weather }] }
    }

    /// The weather at that second. The last spell lasts for ever.
    #[must_use]
    pub fn at(&self, second: u32) -> Weather {
        self.spells.iter().fold(Weather::Dry, |weather, spell| {
            if spell.start <= second { spell.weather } else { weather }
        })
    }

    /// The next weather when it starts within the warning, else nothing.
    #[must_use]
    pub fn coming(&self, second: u32) -> Option<Weather> {
        self.spells
            .iter()
            .find(|spell| spell.start > second && spell.start - second <= WARNING)
            .map(|spell| spell.weather)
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
        let time = Durations { day: DAY, ride: 80, saved_by_rain: 10, refusal: 15, shop_visit: 60 };
        assert_eq!(Weather::Rain.ride_time(&time), 70);
        assert_eq!(Weather::StrongSun.ride_time(&time), 80);
        assert_eq!(Weather::Dry.ride_time(&time), 80);
    }
}
