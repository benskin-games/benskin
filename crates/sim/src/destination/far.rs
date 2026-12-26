//! Where someone goes who moves house: across the town.

use super::{Destinations, Way};

/// The shortest and the longest move inside a town, along the streets, in metres. The longest takes a
/// careful driver over three minutes.
pub(crate) const ACROSS_THE_TOWN: (f32, f32) = (350.0, 2_000.0);

impl Destinations {
    /// The new home of someone who gets on at `from` with their things. `roll` is between 0 and 1.
    #[must_use]
    pub fn across_the_town(&self, from: (f32, f32), roll: f32) -> Option<(f32, f32)> {
        let (least, most) = ACROSS_THE_TOWN;
        let from = self.beside(from);
        let is_far = |way: Way| (least..=most).contains(&way.metres);
        let homes = self.fronts.iter();
        let homes: Vec<_> = homes
            .filter(|to| self.fastest(&from, to).is_some_and(|found| is_far(found.0)))
            .collect();
        let turn = (roll.clamp(0.0, 1.0) * homes.len() as f32) as usize;
        homes.get(turn.min(homes.len().saturating_sub(1))).map(|to| to.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;

    #[test]
    fn a_move_is_a_long_ride_from_every_street() {
        let map = Map::first(1);
        let places = Destinations::of(&map);
        for street in map.streets.iter().step_by(5) {
            let from = street.point(street.length() / 2.0, 0.0);
            for roll in [0.0, 0.5, 0.999] {
                let to = places.across_the_town(from, roll).unwrap();
                let metres = places.normal_way(from, to).unwrap().metres;
                assert!(
                    (ACROSS_THE_TOWN.0..=ACROSS_THE_TOWN.1).contains(&metres),
                    "{metres} m from {from:?}"
                );
            }
        }
    }
}
