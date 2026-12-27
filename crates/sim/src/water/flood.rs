//! What a hard rain does to the rivers: they rise, and the sea and a lake do not. [`Sky::flood`] says how full
//! they are.
//!
//! [`Sky::flood`]: crate::weather::Sky::flood

use super::{Cell, LEVEL, Waters};

/// The rivers rise by so many metres in a flood. The steep foot of a bank is a little higher.
pub const RISES: f32 = 0.45;
/// In a flood, the water is this much faster, as a share of its usual speed.
pub const FASTER: f32 = 0.8;
/// So far out from the beach, in metres, a river starts to take the level of the sea, and so far out
/// it has it. On land, the numbers are less than 0. `open_water.wesl` has them too.
const TAKES_THE_LEVEL_OF_THE_SEA: (f32, f32) = (-22.0, -2.0);
/// The bank of a lake is this wide, in metres.
const AROUND_A_LAKE: f32 = 6.0;

impl Waters {
    /// How much higher than usual the water is at a place, in metres, when the rivers are this full.
    #[must_use]
    pub fn risen(&self, x: f32, z: f32, flood: f32) -> f32 {
        if flood <= 0.0 { 0.0 } else { RISES * flood * self.river_share(x, z) }
    }

    /// How much of the water at a place is a river's: 1 on land, 0 in the sea and in a lake.
    fn river_share(&self, x: f32, z: f32) -> f32 {
        if self.out_on_the_lake(x, z) > -AROUND_A_LAKE {
            return 0.0;
        }
        let (river, sea) = TAKES_THE_LEVEL_OF_THE_SEA;
        let share = ((self.out_at_sea(x, z) - river) / (sea - river)).clamp(0.0, 1.0);
        1.0 - share * share * (3.0 - 2.0 * share)
    }

    /// How deep the water is when the rivers are this full: 0 on dry ground.
    #[must_use]
    pub fn depth_in_flood(&self, x: f32, z: f32, flood: f32) -> f32 {
        (LEVEL + self.risen(x, z, flood) - self.bed(x, z)).max(0.0)
    }

    /// Where the water of the nearest river carries what floats here, and how fast, in metres per
    /// second along `x` and `z`, when the rivers are this full. The sea carries nothing away.
    #[must_use]
    pub fn current(&self, x: f32, z: f32, flood: f32) -> (f32, f32) {
        let Some(reach) = self.reach_at(x, z) else { return (0.0, 0.0) };
        let stream = reach.at(x, z);
        let pace = reach.pace() * (1.0 + FASTER * flood) * stream.speed() * self.river_share(x, z);
        (stream.ahead.0 * pace, stream.ahead.1 * pace)
    }

    /// Whether water covers this piece of the ground, or would in the highest flood.
    #[must_use]
    pub fn reaches(&self, cell: &Cell) -> bool {
        let count = cell.corners.len() as f32;
        let middle = |part: usize| cell.corners.iter().map(|it| it[part]).sum::<f32>() / count;
        cell.is_under_water()
            || cell.corners.iter().any(|it| it[1] < LEVEL + RISES - 1e-3)
                && self.out_at_sea(middle(0), middle(2)) < TAKES_THE_LEVEL_OF_THE_SEA.1
                && self.out_on_the_lake(middle(0), middle(2)) < -AROUND_A_LAKE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        map::Map,
        water::{River, WADED},
        weather::Sky,
    };

    fn town() -> Waters {
        Map::first(21).waters
    }

    fn middle(river: &River) -> (f32, f32) {
        river.points()[river.points().len() / 2]
    }

    #[test]
    fn a_flood_makes_the_brook_too_deep_to_ride_through() {
        let waters = town();
        let Some(brook) = waters.rivers.iter().find(|it| it.is_shallow()) else { unreachable!() };
        let (x, z) = middle(brook);
        assert_eq!(waters.depth_in_flood(x, z, 0.0), waters.depth(x, z));
        assert!(waters.depth_in_flood(x, z, 0.5) < WADED);
        assert!(waters.depth_in_flood(x, z, 0.6) > WADED);
    }

    #[test]
    fn the_brook_is_too_deep_for_about_an_hour_after_a_torrential_rain() {
        let waters = town();
        let Some(brook) = waters.rivers.iter().find(|it| it.is_shallow()) else { unreachable!() };
        let (x, z) = middle(brook);
        // The first day of so many games.
        let mut lasts = Vec::new();
        for sky in (0..60).map(|seed| Sky::of_day(seed, 1_800)) {
            let is_deep = |second: &u32| waters.depth_in_flood(x, z, sky.flood(*second)) > WADED;
            let ends = |at: &u32| sky.rainfall(*at - 1) >= 0.85 && sky.rainfall(*at) == 0.0;
            for end in (1..1_600).filter(ends) {
                lasts.push((end..1_800).take_while(is_deep).count());
            }
        }
        assert!(lasts.len() > 20);
        let average = lasts.iter().sum::<usize>() / lasts.len();
        assert!((90..=130).contains(&average), "{average} s on average");
        assert!(lasts.iter().all(|it| *it >= 60), "{lasts:?}");
    }

    #[test]
    fn the_sea_does_not_rise() {
        let waters = town();
        let (x, z) = waters.shore()[waters.shore().len() / 2];
        assert_eq!(waters.risen(x, z, 1.0), 0.0);
        let (x, z) = middle(&waters.rivers[0]);
        assert_eq!(waters.risen(x, z, 1.0), RISES);
    }

    #[test]
    fn the_current_goes_down_the_river_and_faster_in_a_flood() {
        let waters = town();
        let (x, z) = middle(&waters.rivers[0]);
        let speed = |flood: f32| {
            let (along, across) = waters.current(x, z, flood);
            let (ahead_x, ahead_z) = waters.flow(x, z);
            along * ahead_x + across * ahead_z
        };
        assert!((0.4..=0.51).contains(&speed(0.0)), "{}", speed(0.0));
        assert!(speed(1.0) > 1.7 * speed(0.0));
        let (x, z) = waters.shore()[waters.shore().len() / 2];
        assert_eq!(waters.current(x, z + 10.0, 1.0), (0.0, 0.0));
    }

    #[test]
    fn a_flood_stays_between_the_banks() {
        let waters = town();
        for square in waters.squares() {
            for cell in waters.cells(square) {
                // Ground that the water never reaches is no lower than the highest flood.
                if !waters.reaches(&cell)
                    && waters.out_at_sea(cell.corners[0][0], cell.corners[0][2]) < -22.0
                {
                    let lowest = cell.corners.iter().map(|it| it[1]).fold(f32::MAX, f32::min);
                    assert!(lowest >= LEVEL + RISES - 1e-3, "{cell:?}");
                }
            }
        }
    }
}
