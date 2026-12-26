//! How many clouds stand over a town of Central Africa, by the hour and the weather.

use crate::weather::Weather;

/// The share of the sky that low clouds cover over Yaoundé, by the hour: the mean of 2022 to 2025 in
/// the ERA5 archive. Grey cloud lies over the hills at dawn, and the sun breaks it up.
/// After midnight the hours go on: 27 is 3:00.
const LOW: [(f32, f32); 6] =
    [(7.0, 0.72), (11.0, 0.42), (15.0, 0.24), (19.0, 0.13), (27.0, 0.13), (31.0, 0.72)];
/// The share that high, thin clouds cover. It hardly changes over the day.
const HIGH: f32 = 0.65;
/// How far the clouds go from their mean and back, as a share of the sky. In one hour out of five,
/// the sky over Yaoundé gains or loses 40% of its clouds before three hours are over.
const SWING: f32 = 0.3;
/// How long two such changes take, in seconds. Together they do not repeat within a day.
const SWINGS: [f32; 2] = [230.0, 97.0];

/// The share of the sky that clouds cover, from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clouds {
    /// Round clouds with a flat bottom.
    pub low: f32,
    /// Thin streaks far above them.
    pub high: f32,
}

impl Clouds {
    /// The clouds at this hour, this many seconds after the day began.
    #[must_use]
    pub fn at(weather: Weather, hour: f32, seconds: f32) -> Self {
        match weather {
            Weather::Dry => {
                let [slow, fast] =
                    SWINGS.map(|swing| (seconds / swing * std::f32::consts::TAU).sin());
                let swing = SWING * (0.65 * slow + 0.35 * fast);
                Self {
                    low: (usual(hour) + swing).clamp(0.08, 0.85),
                    high: (HIGH - 0.5 * swing).clamp(0.0, 1.0),
                }
            }
            // The dry air of a hot day lets only small clouds grow.
            Weather::StrongSun => Self { low: 0.14, high: 0.25 },
            Weather::Rain => Self { low: 1.0, high: 1.0 },
        }
    }
}

/// The mean share of the low clouds, in a straight line between two hours that we know.
fn usual(hour: f32) -> f32 {
    let after = LOW.iter().position(|(known, _)| *known > hour).unwrap_or(LOW.len() - 1).max(1);
    let ((from, less), (to, more)) = (LOW[after - 1], LOW[after]);
    less + (more - less) * ((hour - from) / (to - from)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every second of a day from 7:00 to 22:00, with its hour.
    fn day() -> impl Iterator<Item = (f32, f32)> {
        (0..1_800u16).map(|second| (7.0 + f32::from(second) / 120.0, f32::from(second)))
    }

    #[test]
    fn dawn_is_grey_and_the_evening_is_clear() {
        assert_eq!((usual(7.0), usual(19.0), usual(22.0)), (0.72, 0.13, 0.13));
        assert!((usual(13.0) - 0.33).abs() < 1e-3);
        assert_eq!(usual(31.0), usual(7.0), "the next morning");
    }

    #[test]
    fn a_dry_sky_opens_and_closes_more_than_once_and_never_jumps() {
        let low: Vec<_> =
            day().map(|(hour, second)| Clouds::at(Weather::Dry, hour, second).low).collect();
        assert!(low.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.02));
        let turns = low.windows(3).filter(|it| (it[1] > it[0]) != (it[2] > it[1])).count();
        assert!(turns >= 6, "only {turns} turns");
    }

    #[test]
    fn rain_covers_the_whole_sky_and_a_strong_sun_almost_nothing() {
        for (hour, second) in day() {
            let low = |weather| Clouds::at(weather, hour, second).low;
            assert!(low(Weather::Rain) == 1.0 && low(Weather::StrongSun) < 0.2);
            assert!((0.05..0.9).contains(&low(Weather::Dry)));
        }
    }
}
