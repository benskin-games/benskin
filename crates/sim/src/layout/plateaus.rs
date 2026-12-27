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
    use std::collections::BTreeSet;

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

    /// The squares of the ground that are on a plateau, one list for each of them.
    fn tops(map: &Map) -> Vec<Vec<(i16, i16)>> {
        let is_up = |(x, z): (i16, i16)| map.lifts(f32::from(x), f32::from(z)) > 1.0;
        let mut left: BTreeSet<_> = (-840..1260)
            .step_by(20)
            .flat_map(|x| (-1240..800).step_by(20).map(move |z| (x, z)))
            .filter(|at| is_up(*at) && map.hills.iter().all(|hill| !is_on(hill, *at)))
            .collect();
        let mut tops = Vec::new();
        while let Some(first) = left.pop_first() {
            let mut top = vec![first];
            let mut at = 0;
            while let Some(&(x, z)) = top.get(at) {
                let around = [(x + 20, z), (x - 20, z), (x, z + 20), (x, z - 20)];
                top.extend(around.into_iter().filter(|it| left.remove(it)));
                at += 1;
            }
            tops.push(top);
        }
        tops
    }

    fn is_on(hill: &Hill, (x, z): (i16, i16)) -> bool {
        (f32::from(x) - hill.middle.0).hypot(f32::from(z) - hill.middle.1) < hill.radius
    }

    #[test]
    fn a_street_climbs_every_plateau() {
        let map = Map::first(21);
        let tops = tops(&map);
        assert_eq!(
            tops.len(),
            5,
            "{:?}",
            tops.iter().map(|it| (it[0], it.len())).collect::<Vec<_>>()
        );
        for top in tops {
            let height = |at: &(i16, i16)| map.lifts(f32::from(at.0), f32::from(at.1));
            let highest = top.iter().map(height).fold(0.0, f32::max);
            let is_high = |(x, z): (f32, f32)| {
                let square = |at: &(i16, i16)| {
                    (f32::from(at.0) - x).abs().max((f32::from(at.1) - z).abs()) <= 10.0
                };
                map.lifts(x, z) > highest * 0.8 && top.iter().any(square)
            };
            let climbs = map.streets.iter().any(|street| {
                (0..street.length() as u16 / 10)
                    .any(|step| is_high(street.point(f32::from(step) * 10.0, 0.0)))
            });
            assert!(climbs, "no street climbs the plateau at {:?}", top[0]);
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
