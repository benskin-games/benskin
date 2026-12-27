//! Someone on their way to a door does not walk through a vehicle that drives or stops there.

use super::{BODY, Place, Walk};
use crate::map::Lot;

/// How far ahead someone looks for a vehicle, in metres.
const LOOKS: f32 = 0.6;
/// A vehicle that comes keeps the ground free that it needs for so many seconds.
const COMES_IN: f32 = 1.5;

/// The ground that a vehicle takes from someone on foot. `half` is half its length and half its
/// width, and `towards` the way it looks.
#[must_use]
pub fn takes(at: Place, half: (f32, f32), towards: Place, speed: f32) -> Lot {
    let ahead = speed.max(0.0) * COMES_IN / 2.0;
    let middle = (at.0 + towards.0 * ahead, at.1 + towards.1 * ahead);
    Lot::around(middle, (half.0 + ahead, half.1), towards)
}

impl Walk {
    /// Whether the next step leads into one of these lots. Someone who is in one already goes on,
    /// and comes out of it.
    #[must_use]
    pub fn meets(&self, vehicles: &[Lot]) -> bool {
        let here = self.place();
        let mut ahead = self.clone();
        ahead.go(LOOKS);
        let there = ahead.place();
        vehicles.iter().any(|lot| {
            let lot = lot.grown(BODY);
            lot.contains(there.0, there.1) && !lot.contains(here.0, here.1)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        map::Map,
        way_home::{Door, Ways},
    };

    const CAR: (f32, f32) = (2.2, 0.9);

    /// Flat ground without a house, and one door 12 m away.
    fn ways() -> Ways {
        let door = Door { step: (12.0, 0.0), inside: vec![(14.0, 0.0)] };
        let mut ways = Ways::of(&Map::first(1), vec![door], &[]);
        ways.ground = vec![Lot::around((0.0, 0.0), (40.0, 40.0), (1.0, 0.0))];
        (ways.roads, ways.goods, ways.walls) = (Vec::new(), Vec::new(), Vec::new());
        ways
    }

    #[test]
    fn someone_goes_around_a_car_that_stands_in_their_way() {
        let car = takes((6.0, 0.0), CAR, (0.0, 1.0), 0.0);
        let mut straight = ways().home(&[(0.0, 0.0)], (12.0, 0.0)).unwrap();
        let mut around = ways().home_past(&[(0.0, 0.0)], (12.0, 0.0), &[car]).unwrap();
        let crosses = |walk: &mut Walk| {
            let mut is_in = false;
            while !walk.go(0.1) {
                is_in |= car.contains(walk.place().0, walk.place().1);
            }
            is_in
        };
        assert!(crosses(&mut straight));
        assert!(!crosses(&mut around));
    }

    #[test]
    fn someone_gets_off_on_the_side_without_a_car() {
        let car = takes((1.5, 0.0), CAR, (0.0, 1.0), 0.0);
        let walk = ways().home_past(&[(1.0, 0.0), (-1.0, 0.0)], (12.0, 0.0), &[car]).unwrap();
        assert_eq!(walk.place(), (-1.0, 0.0));
    }

    #[test]
    fn someone_waits_for_a_car_that_comes_and_not_for_one_that_has_passed() {
        let mut walk = ways().home(&[(0.0, 0.0)], (12.0, 0.0)).unwrap();
        walk.go(4.0);
        let comes = |z: f32| takes((5.4, z), CAR, (0.0, 1.0), 6.0);
        assert!(walk.meets(&[comes(-8.0)]));
        assert!(!walk.meets(&[comes(-16.0)]));
        assert!(!walk.meets(&[comes(5.0)]));
    }

    #[test]
    fn someone_who_is_in_the_way_of_a_car_goes_on() {
        let mut walk = ways().home(&[(0.0, 0.0)], (12.0, 0.0)).unwrap();
        walk.go(5.0);
        assert!(!walk.meets(&[takes((5.0, -8.0), CAR, (0.0, 1.0), 6.0)]));
    }
}
