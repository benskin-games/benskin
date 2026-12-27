//! The ride to the emergency entrance of the hospital. It pays what everyone in a hurry pays, and it is
//! hard in another way: the client has no time, and no bump goes unnoticed.

use super::{Destinations, RIDES};

/// How often someone who waits near the hospital has to get there at once.
const URGENT: f32 = 0.125;

/// A careful driver takes at most this long to the hospital, in seconds. Whoever lives further away calls
/// a car.
const LONGEST: f32 = 90.0;

/// The share of the ordinary patience of someone who has to go fast, and without a bump.
pub const SMOOTHLY: f32 = 0.7;

/// Whether someone with this `roll` between 0 and 1 has to get to the hospital at once.
#[must_use]
pub fn is_urgent(roll: f32) -> bool {
    roll < URGENT
}

impl Destinations {
    /// Where the bike stops at the emergency entrance, for a client who gets on at `from`. `None` in a
    /// town without one, and too near to it or too far from it.
    #[must_use]
    pub fn emergency(&self, from: (f32, f32)) -> Option<(f32, f32)> {
        let to = self.emergency.as_ref()?;
        let way = self.fastest(&self.beside(from), to)?.0;
        (RIDES.0..=LONGEST).contains(&way.seconds).then_some(to.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        map::{BuildingKind, Map},
        region::Region,
    };

    #[test]
    fn the_bike_stops_at_the_door_of_the_emergency_entrance() {
        let map = Map::of(Region::LargeTown, 1);
        let door =
            map.buildings().into_iter().find(|it| it.kind == BuildingKind::Emergency).unwrap();
        let (x, z) = door.area.middle();
        let places = Destinations::of(&map);
        let mut rides = 0_usize;
        for street in &map.streets {
            let from = street.point(street.length() / 2.0, 0.0);
            let Some(to) = places.emergency(from) else { continue };
            assert!((to.0 - x).hypot(to.1 - z) < 25.0, "{to:?} is far from {x}, {z}");
            let seconds = places.normal_way(from, to).unwrap().seconds;
            assert!((RIDES.0..=LONGEST).contains(&seconds), "{seconds} s from {from:?}");
            rides += 1;
        }
        assert!(rides * 5 > map.streets.len(), "only {rides} of {} streets", map.streets.len());
    }

    #[test]
    fn a_town_without_a_hospital_has_no_urgent_ride() {
        let map = Map::of(Region::MarketTown, 1);
        let places = Destinations::of(&map);
        assert!(map.streets.iter().all(|it| places.emergency(it.point(20.0, 0.0)).is_none()));
    }

    #[test]
    fn one_in_eight_is_urgent() {
        let urgent = (0..1_000u16).filter(|&roll| is_urgent(f32::from(roll) / 1_000.0)).count();
        assert_eq!(urgent, 125);
    }
}
