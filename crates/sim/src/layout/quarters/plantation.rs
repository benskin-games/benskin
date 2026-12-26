//! The plantations, beside the road to the lowland: banana and cocoa along earth tracks.

use super::{Area, Field, Standing};
use crate::map::{BuildingKind, Crop};

/// The house of the planter.
pub(super) const STANDING: [Standing; 1] =
    [Standing { kind: BuildingKind::House, at: (-370.2, 332.3), towards: (0.9138, 0.4063) }];

/// The bananas behind that house, and the cocoa beside the cattle market.
pub(super) const FIELDS: [Field; 2] = [
    Field {
        plant: Crop::Banana,
        area: Area { low: (-404.0, 318.0), high: (-382.0, 340.0) },
        apart: 9.0,
    },
    Field {
        plant: Crop::Cocoa,
        area: Area { low: (-270.0, 392.0), high: (-220.0, 432.0) },
        apart: 8.0,
    },
];
