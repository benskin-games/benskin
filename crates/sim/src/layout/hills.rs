//! The hills of the large town, beside the one that has a quarter of its own. They stand where
//! small houses and roads are: a market, a stadium or a ministry needs level ground.

use crate::map::Hill;

/// Their feet do not meet, so that no two slopes add up. All of them stay away from the rivers,
/// whose water is level, and from the edge of the ground.
pub(crate) const HILLS: [Hill; 9] = [
    // The housing estate.
    Hill { middle: (843.0, -550.0), radius: 118.0, height: 7.0 },
    // Between the estate and the ministries.
    Hill { middle: (663.0, -430.0), radius: 88.0, height: 5.0 },
    // The good road to the hospital.
    Hill { middle: (683.0, -150.0), radius: 88.0, height: 5.0 },
    // East of the stadium.
    Hill { middle: (543.0, 170.0), radius: 118.0, height: 8.5 },
    // The new quarter.
    Hill { middle: (320.0, -40.0), radius: 88.0, height: 5.0 },
    // The boulevard.
    Hill { middle: (240.0, -600.0), radius: 88.0, height: 5.0 },
    // On the way to the bus station.
    Hill { middle: (-100.0, -900.0), radius: 88.0, height: 5.0 },
    // South of the market.
    Hill { middle: (-20.0, 580.0), radius: 88.0, height: 5.0 },
    // Between the plantations and the lowland.
    Hill { middle: (-297.0, 430.0), radius: 88.0, height: 5.0 },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{map::Map, relief::Relief};

    #[test]
    fn no_slope_is_too_steep_and_no_two_hills_meet() {
        for (index, hill) in HILLS.iter().enumerate() {
            assert!(hill.steepest() <= Hill::STEEPEST, "{hill:?}");
            for other in &HILLS[index + 1..] {
                let (x, z) = (hill.middle.0 - other.middle.0, hill.middle.1 - other.middle.1);
                assert!(x.hypot(z) >= hill.radius + other.radius, "{hill:?} meets {other:?}");
            }
        }
    }

    #[test]
    fn every_hill_stays_away_from_the_water() {
        let map = Map::first(21);
        for hill in &HILLS {
            assert!(
                !map.waters.is_near(hill.middle.0, hill.middle.1, hill.radius + 6.0),
                "{hill:?}"
            );
        }
    }

    #[test]
    fn no_hill_leaves_a_step_at_the_edge_of_the_ground() {
        let map = Map::first(21);
        let relief = Relief::of(&map);
        for (from, to) in map.outline() {
            for step in 0..=20u8 {
                let share = f32::from(step) / 20.0;
                let (x, z) = (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share);
                assert!(relief.lifted(x, z).abs() < 1e-6, "at {x}, {z}");
            }
        }
    }

    #[test]
    fn a_street_climbs_every_hill() {
        let map = Map::first(21);
        for hill in &HILLS {
            let climbs = map.streets.iter().any(|street| {
                let place = street.locate(hill.middle.0, hill.middle.1);
                place.across.abs() < hill.radius / 2.0
                    && (0.0..street.length()).contains(&place.along)
            });
            assert!(climbs, "{hill:?}");
        }
    }
}
