//! What the rain does to people without an umbrella: who gets on a bike in it, and how wet they are.

use crate::weather::Weather;

/// The longest that someone thinks about a ride in the rain, in seconds.
const THINKS: f32 = 3.0;
/// Seconds of the heaviest rain that soak someone to the skin.
const SOAKS_IN: f32 = 20.0;
/// Seconds that dry someone who is soaked, and the same in a strong sun.
const DRIES_IN: f32 = 90.0;
const DRIES_IN_THE_SUN: f32 = 40.0;
/// How fast people duck once the first drops fall on them, and straighten up after the last ones, per
/// second.
const DUCKS: f32 = 1.5;

/// What someone who waits says to a bike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Answer {
    /// They get on at once.
    GetsOn,
    /// They think for this many seconds beside a bike that stands, and then get on.
    Hesitates(f32),
    /// They stay where they are until the rain is over, or until a bike has an umbrella.
    Refuses,
}

/// Whether someone with this `roll` between 0 and 1 refuses the bike in this weather. `heavy` is the
/// share of the heaviest rain that falls: a light rain keeps fewer people away. The game and the
/// simulated days both ask here.
#[must_use]
pub fn refuses(weather: Weather, heavy: f32, sheltered: bool, roll: f32) -> bool {
    match weather {
        Weather::Rain if heavy <= 0.0 => false,
        Weather::Rain => weather.refuses(sheltered, roll / heavy.min(1.0)),
        Weather::Dry | Weather::StrongSun => weather.refuses(sheltered, roll),
    }
}

/// What someone with this `roll` between 0 and 1 says in this weather. The lower the roll, the less
/// they like to be wet.
///
/// `heavy` is the share of the heaviest rain that falls, and [`refuses`] says who stays away.
#[must_use]
pub fn answer(weather: Weather, heavy: f32, sheltered: bool, roll: f32) -> Answer {
    let heavy = heavy.clamp(0.0, 1.0);
    if weather != Weather::Rain || sheltered || heavy <= 0.0 {
        Answer::GetsOn
    } else if refuses(weather, heavy, sheltered, roll) {
        Answer::Refuses
    } else {
        Answer::Hesitates(THINKS * heavy * (1.0 - roll).clamp(0.0, 1.0))
    }
}

/// How wet someone is, and how hard the rain falls on them. Each one goes from 0 to 1.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Drench {
    wet: f32,
    ducks: f32,
}

impl Drench {
    /// How wet their clothes are.
    #[must_use]
    pub fn wet(self) -> f32 {
        self.wet
    }

    /// How far they duck under the drops.
    #[must_use]
    pub fn ducks(self) -> f32 {
        self.ducks
    }

    /// The same person after they fell into deep water: soaked at once.
    #[must_use]
    pub fn plunged(self) -> Self {
        Self { wet: 1.0, ..self }
    }

    /// The same person after `seconds` of this weather. `heavy` is the share of the heaviest rain that
    /// falls: it only counts in the rain.
    #[must_use]
    pub fn after(self, weather: Weather, heavy: f32, sheltered: bool, seconds: f32) -> Self {
        let falls =
            if weather == Weather::Rain && !sheltered { heavy.clamp(0.0, 1.0) } else { 0.0 };
        let change = match weather {
            _ if falls > 0.0 => falls / SOAKS_IN,
            Weather::StrongSun => -1.0 / DRIES_IN_THE_SUN,
            Weather::Dry | Weather::Rain => -1.0 / DRIES_IN,
        };
        let step = DUCKS * seconds;
        Self {
            wet: (self.wet + change * seconds).clamp(0.0, 1.0),
            ducks: self.ducks + (falls - self.ducks).clamp(-step, step),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_WEATHER: [Weather; 3] = [Weather::Dry, Weather::StrongSun, Weather::Rain];

    fn rolls() -> impl Iterator<Item = f32> {
        (0..1_000u16).map(|roll| f32::from(roll) / 1_000.0)
    }

    #[test]
    fn an_umbrella_or_a_dry_sky_brings_everyone_on_at_once() {
        for roll in rolls() {
            for weather in EVERY_WEATHER {
                assert_eq!(answer(weather, 1.0, true, roll), Answer::GetsOn);
            }
            assert_eq!(answer(Weather::Dry, 1.0, false, roll), Answer::GetsOn);
        }
    }

    #[test]
    fn in_the_rain_the_game_and_the_simulated_days_lose_the_same_people() {
        for roll in rolls() {
            let refuses = answer(Weather::Rain, 1.0, false, roll) == Answer::Refuses;
            assert_eq!(refuses, Weather::Rain.refuses(false, roll), "{roll}");
        }
    }

    #[test]
    fn a_light_rain_keeps_fewer_people_away() {
        let refuse = |heavy| {
            let says = |roll: &f32| answer(Weather::Rain, heavy, false, *roll) == Answer::Refuses;
            rolls().filter(says).count()
        };
        assert!(refuse(0.0) == 0 && 0 < refuse(0.4) && refuse(0.4) < refuse(1.0) / 2);
    }

    #[test]
    fn a_strong_sun_keeps_as_many_away_as_before_and_no_rain_keeps_nobody() {
        for roll in rolls() {
            let sun = Weather::StrongSun;
            assert_eq!(refuses(sun, 0.0, false, roll), sun.refuses(false, roll));
            assert!(!refuses(Weather::Rain, 0.0, false, roll));
        }
    }

    #[test]
    fn whoever_minds_the_rain_more_thinks_longer_and_nobody_thinks_for_ever() {
        let thinks: Vec<f32> = rolls()
            .filter_map(|roll| match answer(Weather::Rain, 1.0, false, roll) {
                Answer::Hesitates(seconds) => Some(seconds),
                _ => None,
            })
            .collect();
        assert!(thinks.windows(2).all(|pair| pair[0] >= pair[1]));
        assert!(thinks.iter().all(|seconds| (0.0..THINKS).contains(seconds)));
        assert!(thinks[0] - thinks[thinks.len() - 1] > 1.0, "they all think as long");
    }

    fn after(seconds: f32, weather: Weather, heavy: f32, sheltered: bool, who: Drench) -> Drench {
        (0..(seconds * 64.0) as u32)
            .fold(who, |who, _| who.after(weather, heavy, sheltered, 1.0 / 64.0))
    }

    #[test]
    fn a_heavier_rain_soaks_sooner_and_bends_people_further() {
        let [light, heavy] =
            [0.4, 1.0].map(|heavy| after(10.0, Weather::Rain, heavy, false, Drench::default()));
        assert!(light.wet() < heavy.wet() && light.ducks() < heavy.ducks());
        assert!(light.wet() > 0.1);
    }

    #[test]
    fn under_an_umbrella_nobody_gets_wet_and_a_soaked_one_dries() {
        let dry = after(60.0, Weather::Rain, 1.0, true, Drench::default());
        assert_eq!(dry, Drench::default());
        let soaked = after(30.0, Weather::Rain, 1.0, false, Drench::default());
        assert_eq!((soaked.wet(), soaked.ducks()), (1.0, 1.0));
        let sheltered = after(30.0, Weather::Rain, 1.0, true, soaked);
        assert!(sheltered.wet() < 0.8 && sheltered.ducks() == 0.0);
    }

    #[test]
    fn deep_water_soaks_at_once_and_nobody_ducks_under_it() {
        let plunged = Drench::default().plunged();
        assert_eq!((plunged.wet(), plunged.ducks()), (1.0, 0.0));
    }

    #[test]
    fn clothes_stay_wet_after_the_rain_and_dry_sooner_in_the_sun() {
        let soaked = after(30.0, Weather::Rain, 1.0, false, Drench::default());
        let [dry, sun] =
            [Weather::Dry, Weather::StrongSun].map(|it| after(30.0, it, 1.0, false, soaked));
        assert!(dry.wet() > sun.wet() && sun.wet() > 0.0);
    }
}
