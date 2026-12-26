//! The raised floors of the town: verandas, steps and halls. Whoever walks there walks on them.
//!
//! Places are in metres, as `(x, z)` on the ground.

use std::collections::HashMap;

use crate::map::{Building, Lot};

/// Someone lifts their feet this far before an edge, in metres.
const LIFTS: f32 = 0.3;
/// The side of the squares that make a search short, in metres.
const SQUARE: f32 = 16.0;

type Place = (f32, f32);

/// A level part of the floor of a building, as its model has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slab {
    /// Its two sides, from the middle of the building: how far to the right of someone who looks at
    /// the front, in metres.
    pub sides: (f32, f32),
    /// Its back and its front, from the middle of the building towards its front, in metres.
    pub ends: (f32, f32),
    /// How high it is above the foot of the building, in metres.
    pub up: f32,
}

/// A slab where it lies in the town.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Floor {
    ground: Lot,
    height: f32,
}

/// All the raised floors of a map.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Floors {
    squares: HashMap<(i32, i32), Vec<Floor>>,
}

impl Floors {
    /// Adds the floor of a building whose foot is at this height.
    pub fn add(&mut self, building: &Building, foot: f32, slabs: &[Slab]) {
        let ((x, z), (ahead_x, ahead_z)) = (building.area.middle(), building.towards);
        for slab in slabs {
            let (aside, ahead) = (
                f32::midpoint(slab.sides.0, slab.sides.1),
                f32::midpoint(slab.ends.0, slab.ends.1),
            );
            let middle =
                (x + ahead_z * aside + ahead_x * ahead, z - ahead_x * aside + ahead_z * ahead);
            let half = ((slab.ends.1 - slab.ends.0) / 2.0, (slab.sides.1 - slab.sides.0) / 2.0);
            let ground = Lot::around(middle, half, building.towards);
            let floor = Floor { ground, height: foot + slab.up };
            let corners = ground.grown(LIFTS).corners().map(square);
            let (low, high) = corners.iter().fold((corners[0], corners[0]), |(low, high), it| {
                ((low.0.min(it.0), low.1.min(it.1)), (high.0.max(it.0), high.1.max(it.1)))
            });
            for column in low.0..=high.0 {
                for row in low.1..=high.1 {
                    self.squares.entry((column, row)).or_default().push(floor);
                }
            }
        }
    }

    /// How high the feet of someone are at a place where the ground has this height. Before an edge
    /// they already go up, so that no foot goes through a step.
    #[must_use]
    pub fn height(&self, at: Place, ground: f32) -> f32 {
        let near = self.squares.get(&square(at)).into_iter().flatten();
        near.fold(ground, |height, floor| {
            let share = 1.0 - floor.ground.distance(at.0, at.1) / LIFTS;
            height.max(ground + (floor.height - ground) * share.max(0.0))
        })
    }
}

fn square((x, z): Place) -> (i32, i32) {
    ((x / SQUARE).floor() as i32, (z / SQUARE).floor() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::BuildingKind;

    const GROUND: f32 = 2.0;
    const VERANDA: Slab = Slab { sides: (-1.0, 3.0), ends: (-2.0, 2.0), up: 0.25 };

    /// A house at (100, 50) that looks towards `+x`.
    fn floors(slabs: &[Slab]) -> Floors {
        let area = Lot::around((100.0, 50.0), (4.0, 4.0), (0.0, 1.0));
        let kind = BuildingKind::House;
        let house = Building { kind, area, height: 3.0, towards: (1.0, 0.0), variant: 0 };
        let mut floors = Floors::default();
        floors.add(&house, GROUND, slabs);
        floors
    }

    #[test]
    fn people_stand_on_a_veranda_and_not_in_it() {
        assert_eq!(floors(&[VERANDA]).height((101.9, 50.0), GROUND), GROUND + 0.25);
    }

    #[test]
    fn the_right_of_who_looks_at_the_front_is_the_right_side() {
        let floors = floors(&[VERANDA]);
        // They look towards -x, so their right is at -z.
        assert_eq!(floors.height((100.0, 47.5), GROUND), GROUND + 0.25);
        assert_eq!(floors.height((100.0, 52.5), GROUND), GROUND);
    }

    #[test]
    fn away_from_every_building_people_stand_on_the_ground() {
        assert_eq!(floors(&[VERANDA]).height((103.0, 50.0), 1.5), 1.5);
        assert_eq!(floors(&[VERANDA]).height((-500.0, 0.0), 1.5), 1.5);
    }

    #[test]
    fn the_highest_floor_of_a_place_counts() {
        let step = Slab { ends: (1.0, 2.5), up: 0.1, ..VERANDA };
        assert_eq!(floors(&[VERANDA, step]).height((101.5, 50.0), GROUND), GROUND + 0.25);
    }

    #[test]
    fn a_hill_covers_a_floor_that_is_lower() {
        assert_eq!(floors(&[VERANDA]).height((100.0, 50.0), GROUND + 1.0), GROUND + 1.0);
    }

    #[test]
    fn nobody_jumps_on_the_way_up() {
        let floors = floors(&[VERANDA]);
        let heights: Vec<_> = (0..100u8)
            .map(|it| floors.height((103.0 - 0.02 * f32::from(it), 50.0), GROUND))
            .collect();
        assert!(heights.windows(2).all(|it| (0.0..0.03).contains(&(it[1] - it[0]))));
        assert_eq!(heights.last(), Some(&(GROUND + 0.25)));
    }
}
