//! Where two maps meet: whether a rider sees through the gate between them, and where the ground of
//! the one ends and that of the other starts.

use crate::region::Region;

/// The border between two maps at their gate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seam {
    /// The map whose gate says where the border lies. It has the narrow side, if there is one.
    pub narrow: Region,
    /// How far each half of the border bends towards that map, in radians. With 0, the border goes
    /// straight across the road.
    pub bend: f32,
}

impl Seam {
    /// The seam between two maps, in any order.
    #[must_use]
    pub fn between(one: Region, other: Region) -> Self {
        match (one, other) {
            // The town lies on three sides of the end of its road.
            (Region::SecondRoad, Region::MarketTown) | (Region::MarketTown, Region::SecondRoad) => {
                Self { narrow: Region::SecondRoad, bend: 0.55 }
            }
            _ if (one as u8) < (other as u8) => Self { narrow: one, bend: 0.0 },
            _ => Self { narrow: other, bend: 0.0 },
        }
    }

    /// Whether the maps show each other, so that a rider goes over without a dark picture.
    ///
    /// The other pairs still lie on each other in the country, farther away from their gate: see the test
    /// `no_two_maps_lie_on_each_other`. Around such a gate, the two maps show different things.
    #[must_use]
    pub fn is_open(one: Region, other: Region) -> bool {
        const OPEN: [(Region, Region); 3] = [
            (Region::LargeTown, Region::FirstRoad),
            (Region::FirstRoad, Region::MountainTown),
            (Region::SecondRoad, Region::MarketTown),
        ];
        OPEN.contains(&(one, other)) || OPEN.contains(&(other, one))
    }
}
