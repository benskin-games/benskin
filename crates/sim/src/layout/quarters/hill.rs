//! The hill, north of the old quarter: small houses on bases of stones, close to each other. One lane
//! goes round half way up, others climb straight over the top, and the market is at the foot.

use super::Standing;
use crate::map::{BuildingKind, Hill};

/// The hill itself. Everybody finds their way by the mast on its top.
pub(crate) const HILLS: [Hill; 1] =
    [Hill { middle: (-281.0, -386.0), radius: 165.0, height: 12.0 }];

/// The two roofs of the market, on both sides of its street.
pub(super) const STANDING: [Standing; 2] = [
    Standing { kind: BuildingKind::HillShed, at: (-292.0, -582.0), towards: (0.0852, -0.9964) },
    Standing { kind: BuildingKind::HillShed, at: (-250.0, -605.0), towards: (-0.1174, 0.9931) },
];
