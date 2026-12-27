//! The low plateaus of the large town, between its rivers. Their tops are level, for a market, a stadium
//! or a ministry, and the streets climb their slopes.

use std::sync::LazyLock;

use crate::map::Land;

/// Its valleys, which leave the plateaus between them.
const LAND: &str = include_str!("../../../../data/relief/large-town.toml");

/// All of them stay away from the rivers, whose water is level here, and from the edge of the ground. The
/// ground of a phone has few triangles left, and only a slope needs many of them.
pub(super) static PLATEAUS: LazyLock<Option<Land>> = LazyLock::new(|| Land::drawn(LAND).ok());

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        map::{Hill, Map},
        relief::Relief,
    };

    #[test]
    fn no_slope_is_too_steep_and_no_hill_meets_a_plateau() {
        let map = Map::first(21);
        let land = PLATEAUS.as_ref().unwrap();
        for hill in &map.hills {
            assert!(hill.steepest() <= Hill::STEEPEST, "{hill:?}");
            let (x, z) = hill.middle;
            for number in 0..64_u8 {
                let (aside, along) = (f32::from(number) / 64.0 * std::f32::consts::TAU).sin_cos();
                let at = (x + aside * hill.radius, z + along * hill.radius);
                assert!(land.lifts(at.0, at.1).abs() < 1e-3, "{hill:?} at {at:?}");
            }
        }
    }

    #[test]
    fn every_plateau_stays_away_from_the_water() {
        let map = Map::first(21);
        for (x, z) in map.waters.squares().iter().flat_map(|square| [square.low, square.high]) {
            assert!(map.lifts(x, z).abs() < 1e-6, "at {x}, {z}");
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
    fn streets_climb_from_the_plain_to_the_plateaus() {
        let map = Map::first(21);
        let climbs = map.streets.iter().filter(|street| {
            let [from, to] = [street.from, street.to].map(|at| map.lifts(at.0, at.1));
            (from - to).abs() > 2.0
        });
        assert!(climbs.count() > 20);
        let is_up = |it: &&crate::map::Street| map.lifts(it.from.0, it.from.1) > 5.0;
        assert!(map.streets.iter().filter(is_up).count() * 20 > map.streets.len());
    }
}
