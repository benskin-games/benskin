//! The plantations, beside the road to the lowland: the cattle market, cocoa and bananas.

use super::{Area, Field, Point, Standing};
use crate::map::{
    BuildingKind::{
        self, BananaShed, CattlePen, CattleRamp, CattleShed, CocoaDryer, House, ZebuStatue,
    },
    Crop,
};

/// Towards the road, where it comes from the market.
const ROAD: Point = (-0.3210, 0.9471);
/// Towards the road, after the cattle market.
const ROAD_WEST: Point = (-0.1289, 0.9917);
/// Towards the track that leaves the road between the cocoa and the bananas.
const TRACK: Point = (0.9138, 0.4063);

/// The cattle market along the road, the dryers and the house of the planter along the track, and
/// the shed for the bananas.
pub(super) const STANDING: [Standing; 11] = [
    standing(ZebuStatue, (-297.2, 360.2), ROAD),
    standing(CattlePen, (-282.9, 364.1), ROAD),
    standing(CattlePen, (-272.1, 367.7), ROAD),
    standing(CattleShed, (-258.4, 371.3), ROAD),
    standing(CattleRamp, (-246.7, 377.9), ROAD),
    standing(CattlePen, (-311.2, 357.4), ROAD_WEST),
    standing(House, (-370.2, 332.3), TRACK),
    standing(CocoaDryer, (-358.7, 312.2), TRACK),
    standing(CocoaDryer, (-353.3, 300.2), TRACK),
    standing(CocoaDryer, (-348.0, 288.1), TRACK),
    standing(BananaShed, (-395.0, 347.8), (-0.0232, 0.9997)),
];

/// Bananas south of the road and behind the cattle market, and cocoa behind the dryers.
pub(super) const FIELDS: [Field; 3] = [
    field(Crop::Banana, (-442.0, 380.0), (-212.0, 414.0), 10.0),
    field(Crop::Banana, (-318.0, 250.0), (-212.0, 340.0), 10.0),
    field(Crop::Cocoa, (-479.0, 240.0), (-366.0, 330.0), 13.0),
];

const fn standing(kind: BuildingKind, at: Point, towards: Point) -> Standing {
    Standing { kind, at, towards }
}

const fn field(plant: Crop, low: Point, high: Point, apart: f32) -> Field {
    Field { plant, area: Area { low, high }, apart }
}
