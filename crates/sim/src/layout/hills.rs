//! The hills of the large town, beside the one that has a quarter of its own. They stand where
//! small houses and roads are: a market, a stadium or a ministry needs level ground.

use crate::map::Hill;

const fn hill(middle: (f32, f32), radius: f32, height: f32) -> Hill {
    Hill { middle, radius, height }
}

/// Their feet do not meet, so that no two slopes add up. All of them stay away from the rivers,
/// whose water is level, and from the edge of the ground.
///
/// The ground of a phone has few triangles left, and a hill needs them for its area. None is rounder
/// than the hill quarter, whose road pieces still meet: so a high hill has to be a wide one.
pub(crate) const HILLS: [Hill; 5] = [
    // The boulevard to the bus station.
    hill((45.0, -580.0), 115.0, 5.7),
    // The housing estate.
    hill((740.0, -640.0), 125.0, 6.5),
    // In the west, beyond the old quarter.
    hill((-640.0, 0.0), 95.0, 3.9),
    // East of the stadium.
    hill((590.0, 300.0), 95.0, 3.9),
    // South of the market.
    hill((180.0, 560.0), 95.0, 3.9),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{map::Map, relief::Relief};

    #[test]
    fn no_slope_is_too_steep_and_no_two_hills_meet() {
        let hills = Map::first(21).hills;
        for (index, hill) in hills.iter().enumerate() {
            assert!(hill.steepest() <= Hill::STEEPEST, "{hill:?}");
            for other in &hills[index + 1..] {
                let (x, z) = (hill.middle.0 - other.middle.0, hill.middle.1 - other.middle.1);
                assert!(x.hypot(z) >= hill.radius + other.radius, "{hill:?} meets {other:?}");
            }
        }
    }

    #[test]
    fn no_hill_is_rounder_than_the_hill_quarter() {
        let round = |hill: &Hill| hill.height / (hill.radius * hill.radius);
        let most = round(&super::super::QUARTER[0]);
        for hill in &HILLS {
            assert!(round(hill) <= most, "{hill:?}");
        }
    }

    #[test]
    fn every_hill_stays_away_from_the_water() {
        let map = Map::first(21);
        for hill in &HILLS {
            let (x, z) = hill.middle;
            assert!(!map.waters.is_near(x, z, hill.radius + 6.0), "{hill:?}");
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
                place.across.abs() < hill.radius / 3.0
                    && (0.0..street.length()).contains(&place.along)
            });
            assert!(climbs, "{hill:?}");
        }
    }
}
