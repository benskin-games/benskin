//! What a client pays: agreed before the ride, for the [normal way](Way) and whatever way the
//! driver then takes. So a driver who knows a shorter one earns the same in less time.
//!
//! The length and the risks of the normal way make the price. The moment moves it up or down, and
//! never by more than [`Variation::most`].

use crate::{destination::Way, hurry::Hurry, tariffs::Income, weather::Weather};

/// Share of the thieves who are out by day.
const THIEVES_BY_DAY: f32 = 0.3;
/// When everyone goes to work and comes home, as hours of the day.
const RUSH: [(f32, f32); 2] = [(7.0, 9.0), (17.0, 19.0)];
/// When most people stay in the shade.
const QUIET: (f32, f32) = (12.0, 15.0);

/// What one client owes the driver on arrival, in FCFA.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fare {
    /// The agreed price.
    pub price: i64,
    /// Extra for a smooth, quick ride.
    pub tip: i64,
}

/// What changes the price of the same way from one ride to the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conditions {
    /// The weather now.
    pub weather: Weather,
    /// Whether the streets without lamps are dark.
    pub is_dark: bool,
    /// The hour of the day.
    pub hour: f32,
    /// How much the time matters to the client.
    pub hurry: Hurry,
    /// How well this client bargains: 0 for the best, and 1 for someone who takes any price.
    pub gives_in: f32,
}

impl Conditions {
    /// How much the price moves, as a share of it.
    fn variation(&self, income: &Income) -> f32 {
        let varies = &income.variation;
        let is_in = |(from, to): (f32, f32)| (from..to).contains(&self.hour);
        let weather = if self.weather == Weather::Rain { varies.rain } else { 0.0 };
        let hour = if RUSH.into_iter().any(is_in) {
            varies.rush_hour
        } else if is_in(QUIET) {
            varies.quiet_hour
        } else {
            0.0
        };
        let hurry = match self.hurry {
            Hurry::Rushed => varies.rushed,
            Hurry::Busy => varies.rushed / 2.0,
            Hurry::Ordinary => 0.0,
            Hurry::Unhurried => varies.unhurried,
        };
        let bargain = varies.bargain * (2.0 * self.gives_in.clamp(0.0, 1.0) - 1.0);
        (weather + hour + hurry + bargain).clamp(-varies.most, varies.most)
    }
}

impl Income {
    /// The price of this way before the moment moves it, in FCFA.
    fn usual_price(&self, way: &Way, is_dark: bool) -> f32 {
        let thieves = if is_dark { 1.0 } else { THIEVES_BY_DAY };
        self.start as f32
            + self.per_km as f32 * way.metres / 1_000.0
            + self.accidents_per_km as f32 * way.danger
            + self.thieves_per_km as f32 * way.dark * thieves
            + self.per_check as f32 * way.checks
    }

    /// What a client pays for this way at this moment. The price is a number of whole coins.
    #[must_use]
    pub fn fare(&self, way: &Way, now: &Conditions) -> Fare {
        let price = self.usual_price(way, now.is_dark) * (1.0 + now.variation(self));
        let coins = (price / self.coin as f32).round().max(1.0) as i64;
        Fare { price: coins * self.coin, tip: self.tip }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tariffs::Tariffs;

    /// An ordinary moment, which moves no price.
    const ORDINARY: Conditions = Conditions {
        weather: Weather::Dry,
        is_dark: false,
        hour: 10.0,
        hurry: Hurry::Ordinary,
        gives_in: 0.5,
    };

    fn income() -> Income {
        Tariffs::shipped().unwrap().income
    }

    fn price(way: Way, moment: Conditions) -> i64 {
        income().fare(&way, &moment).price
    }

    fn of_seconds(seconds: f32) -> Way {
        Way::usual(seconds)
    }

    #[test]
    fn a_longer_way_costs_more_and_no_length_is_too_long() {
        let prices = [10.0, 30.0, 60.0, 180.0, 600.0, 3_600.0]
            .map(|seconds| price(of_seconds(seconds), ORDINARY));
        assert!(prices.is_sorted_by(|one, other| one < other), "{prices:?}");
        assert!(prices[5] > 5 * prices[4], "an hour costs {prices:?}");
    }

    #[test]
    fn each_risk_of_the_way_raises_the_price() {
        let way = of_seconds(180.0);
        let safe = Way { danger: 0.0, dark: 0.0, checks: 0.0, ..way };
        let before = price(safe, ORDINARY);
        for risky in [
            Way { danger: 2.0, ..safe },
            Way { dark: way.metres / 1_000.0, ..safe },
            Way { checks: 2.0, ..safe },
        ] {
            assert!(price(risky, ORDINARY) > before, "{risky:?}");
        }
    }

    #[test]
    fn thieves_make_a_dark_way_dearer_at_night_and_a_lit_one_not() {
        let night = Conditions { is_dark: true, ..ORDINARY };
        let dark = Way { dark: 1.0, ..of_seconds(180.0) };
        let lit = Way { dark: 0.0, ..dark };
        assert!(price(dark, night) > price(dark, ORDINARY));
        assert_eq!(price(lit, night), price(lit, ORDINARY));
    }

    /// Every weather, hour, hurry and way to bargain.
    fn moments() -> impl Iterator<Item = Conditions> {
        let weathers = [Weather::Dry, Weather::StrongSun, Weather::Rain];
        weathers.into_iter().flat_map(|weather| {
            (7_u8..=22).flat_map(move |hour| {
                Hurry::ALL.into_iter().flat_map(move |hurry| {
                    let hour = f32::from(hour);
                    [0.0, 0.5, 1.0].map(|gives_in| Conditions {
                        weather,
                        hour,
                        hurry,
                        gives_in,
                        is_dark: false,
                    })
                })
            })
        })
    }

    #[test]
    fn the_moment_moves_the_price_up_and_down_by_a_fifth_at_most() {
        let income = income();
        let all: Vec<f32> = moments().map(|moment| moment.variation(&income)).collect();
        let (least, most) = (
            all.iter().copied().fold(f32::MAX, f32::min),
            all.iter().copied().fold(f32::MIN, f32::max),
        );
        assert_eq!((least, most), (-0.2, 0.2));
    }

    #[test]
    fn the_same_way_has_many_prices() {
        let mut prices: Vec<_> = moments().map(|moment| price(of_seconds(120.0), moment)).collect();
        prices.sort_unstable();
        prices.dedup();
        assert!(prices.len() > 8, "{prices:?}");
    }

    #[test]
    fn a_price_is_a_number_of_whole_coins() {
        let coin = income().coin;
        assert!(moments().all(|moment| price(of_seconds(47.0), moment) % coin == 0));
        let nothing = Way::default();
        assert!(price(nothing, Conditions { gives_in: 0.0, ..ORDINARY }) >= coin);
    }
}
