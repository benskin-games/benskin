//! The fog of the morning, in the high grass and in the towns beside it. Free of any engine.

use crate::{map::smooth, region::Region};

/// The hours when it starts to lift, and when the last of it is gone.
const LIFTS: (f32, f32) = (7.5, 9.5);

/// How thick the fog is there at this hour of the day, from 0 for none to 1 for the thickest. The low
/// large town never has any.
#[must_use]
pub fn thickness(region: Region, hour: f32) -> f32 {
    let at_dawn = match region {
        Region::SecondRoad => 1.0,
        Region::MarketTown => 0.35,
        // It rolls down from the mountain.
        Region::SlopeTown => 0.7,
        Region::LargeTown | Region::FirstRoad | Region::MountainTown => 0.0,
    };
    at_dawn * (1.0 - smooth(LIFTS.0, LIFTS.1, hour))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fog_of_the_high_road_is_gone_before_noon() {
        let at = |hour| thickness(Region::SecondRoad, hour);
        assert_eq!(at(7.0), 1.0);
        assert!((0.3..0.7).contains(&at(8.5)), "{}", at(8.5));
        assert_eq!(at(9.5), 0.0);
        assert_eq!(at(20.0), 0.0);
    }

    #[test]
    fn the_large_town_has_no_fog() {
        assert_eq!(thickness(Region::LargeTown, 7.0), 0.0);
    }
}
