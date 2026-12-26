//! The hills: the ground rises on them, and the streets climb with it.

use super::{Area, BuildingKind, Lot, Map, Street, row::DOORSTEP};
use crate::region::Region;

/// Where the ground under a house falls more than this, in metres, it needs a base of stones. The
/// door of any other house would be under the ground.
pub(super) const MOST_FALL: f32 = 0.1;

/// A round hill. It is steepest half way up, and level at its top and at its foot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hill {
    /// Its top.
    pub middle: (f32, f32),
    /// From the top to the level ground around it, in metres.
    pub radius: f32,
    /// How high the top is above that ground, in metres.
    pub height: f32,
}

impl Hill {
    /// The steepest way that a tired engine still climbs from a stop, as a share: 0.12 rises 12 cm
    /// for each metre. No hill of a map is steeper.
    pub const STEEPEST: f32 = 0.12;

    /// How far this hill lifts the ground here, in metres.
    #[must_use]
    pub fn lifts(&self, x: f32, z: f32) -> f32 {
        let (aside, along) = (x - self.middle.0, z - self.middle.1);
        let far = aside * aside + along * along;
        if far >= self.radius * self.radius {
            return 0.0;
        }
        // Less steep at half way than the slope that `smooth` makes.
        let share = far.sqrt() / self.radius;
        self.height * (1.0 - share * share * (3.0 - 2.0 * share))
    }

    /// How steep it is at its steepest place.
    #[must_use]
    pub fn steepest(&self) -> f32 {
        1.5 * self.height.abs() / self.radius
    }

    /// Whether it lifts any ground of `area`.
    #[must_use]
    pub fn touches(&self, area: &Area) -> bool {
        area.distance(self.middle.0, self.middle.1) < self.radius
    }
}

impl Map {
    /// What stands beside the street from here on, in place of this kind: a house on a base of
    /// stones where the hill is steep.
    pub(super) fn kind_on_a_slope(
        &self,
        kind: BuildingKind,
        street: &Street,
        side: f32,
        from: f32,
    ) -> BuildingKind {
        let (width, depth, _) = kind.size();
        // With something in front, such as a veranda, it stands further back.
        let room = kind.front().map_or(0.0, |front| front.size().1 + DOORSTEP);
        let is_steep = [0.0, room].into_iter().any(|back| {
            let from_the_street = street.setback() + back;
            self.is_steep(&street.lot(side, from + width / 2.0, from_the_street, (width, depth)))
        });
        if is_steep { BuildingKind::HillHouse } else { kind }
    }

    /// Whether a hill is too steep here for a house without a base of stones. The town on the slope of the
    /// mountain has a base of lava under each house, so it is never too steep there.
    pub(super) fn is_steep(&self, lot: &Lot) -> bool {
        if self.hills.is_empty() || self.region != Region::LargeTown {
            return false;
        }
        let up = |(x, z): (f32, f32)| self.hills.iter().map(|hill| hill.lifts(x, z)).sum::<f32>();
        let ups = lot.corners().map(up);
        ups.into_iter().fold(f32::MIN, f32::max) - ups.into_iter().fold(f32::MAX, f32::min)
            > MOST_FALL
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HILL: Hill = Hill { middle: (-40.0, 30.0), radius: 165.0, height: 12.0 };

    #[test]
    fn a_hill_is_highest_at_its_top_and_level_around_its_foot() {
        assert!((HILL.lifts(-40.0, 30.0) - 12.0).abs() < 1e-5);
        assert!((HILL.lifts(-40.0 + 82.5, 30.0) - 6.0).abs() < 1e-3);
        assert!(HILL.lifts(-40.0, 30.0 + 165.0).abs() < 1e-5);
        assert!(HILL.lifts(400.0, 30.0).abs() < 1e-5);
    }

    #[test]
    fn no_place_is_steeper_than_the_steepest() {
        let steps = (0..1_650u16).map(|step| -40.0 + f32::from(step) / 10.0);
        let falls = steps.map(|x| (HILL.lifts(x, 30.0) - HILL.lifts(x + 0.1, 30.0)) / 0.1);
        let steepest = falls.fold(0.0, f32::max);
        assert!((steepest - HILL.steepest()).abs() < 2e-3, "{steepest}, not {}", HILL.steepest());
    }

    #[test]
    fn a_hill_touches_only_the_ground_that_it_lifts() {
        assert!(HILL.touches(&Area::around((100.0, 30.0), (10.0, 10.0))));
        assert!(!HILL.touches(&Area::around((140.0, 30.0), (10.0, 10.0))));
    }

    #[test]
    fn no_hill_lifts_the_ground_beside_a_river() {
        let map = Map::first(1);
        for hill in &map.hills {
            let steps = || (-40_i16..=40).map(|step| f32::from(step) / 40.0 * hill.radius);
            let places = steps().flat_map(|x| steps().map(move |z| (x, z)));
            let mut places = places.map(|(x, z)| (hill.middle.0 + x, hill.middle.1 + z));
            let wet =
                places.find(|&(x, z)| hill.lifts(x, z) > 0.05 && map.waters.is_near(x, z, 6.0));
            assert_eq!(wet, None);
        }
    }
}
