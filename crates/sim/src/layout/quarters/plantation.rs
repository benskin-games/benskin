//! The plantations, beside the road to the lowland: banana and cocoa along earth tracks.

use super::{Area, Field, Standing};
use crate::map::{BuildingKind, ObjectKind};

/// The house of the planter.
pub(super) const STANDING: [Standing; 1] =
    [Standing { kind: BuildingKind::House, at: (-370.2, 332.3), towards: (0.9138, 0.4063) }];

/// The bananas behind that house.
pub(super) const FIELDS: [Field; 1] = [Field {
    plant: ObjectKind::BananaPlant,
    area: Area { low: (-404.0, 318.0), high: (-382.0, 340.0) },
    apart: 5.0,
}];
