//! Where two maps meet: whether a rider sees through the gate between them, and where the ground of
//! the one ends and that of the other starts.

use crate::region::Region;

/// The border between two maps at their gate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seam {
    /// The map whose gate says where the border lies.
    pub narrow: Region,
    /// How far each half of the border bends towards that map, in radians: less than 0 away from it.
    /// With 0, a half goes straight away from the road. Both bend to one side, or not at all.
    pub bend: [f32; 2],
}

impl Seam {
    /// The seam between two maps, in any order.
    #[must_use]
    pub fn between(one: Region, other: Region) -> Self {
        match (one, other) {
            // The town lies on three sides of the end of its road.
            (Region::SecondRoad, Region::MarketTown) | (Region::MarketTown, Region::SecondRoad) => {
                Self { narrow: Region::SecondRoad, bend: [0.55; 2] }
            }
            // The road leaves the town past one of its quarters.
            (Region::MountainTown, Region::SecondRoad)
            | (Region::SecondRoad, Region::MountainTown) => {
                Self { narrow: Region::MountainTown, bend: [-1.22, 0.0] }
            }
            (Region::MarketTown, Region::LakeTown) | (Region::LakeTown, Region::MarketTown) => {
                Self { narrow: Region::MarketTown, bend: [0.0, -0.42] }
            }
            _ if (one as u8) < (other as u8) => Self { narrow: one, bend: [0.0; 2] },
            _ => Self { narrow: other, bend: [0.0; 2] },
        }
    }
}
