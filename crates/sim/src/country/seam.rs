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
}
