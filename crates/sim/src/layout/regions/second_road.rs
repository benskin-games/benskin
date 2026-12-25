//! The road between the mountain town and the market town: 4 km through high grassland. The fog of
//! the morning and the herds come later.

use super::{Area, Field, Plan, Point, Region, Standing, Zone, road_plan};
use crate::{map::Layout, soil::Soil};

/// From the mountain town, in the west, to the market town.
const ROAD: [Point; 22] = [
    (-900.0, -690.0),
    (-740.0, -690.0),
    (-540.0, -640.0),
    (-340.0, -700.0),
    (-140.0, -660.0),
    (60.0, -720.0),
    (260.0, -670.0),
    (460.0, -620.0),
    (580.0, -470.0),
    (540.0, -290.0),
    (380.0, -190.0),
    (180.0, -220.0),
    (-20.0, -160.0),
    (-220.0, -200.0),
    (-400.0, -110.0),
    (-480.0, 60.0),
    (-400.0, 230.0),
    (-220.0, 310.0),
    (0.0, 270.0),
    (220.0, 340.0),
    (420.0, 310.0),
    (600.0, 310.0),
];

/// The village where the road turns back.
const VILLAGE: Area = Area { low: (430.0, -560.0), high: (650.0, -320.0) };

/// What people built at a spot of its own.
pub(super) const STANDING: [Standing; 0] = [];

/// Plants in rows.
pub(super) const FIELDS: [Field; 0] = [];

pub(super) fn plan() -> Plan {
    let zone = Zone { area: VILLAGE, layout: Layout::Winding, soil: Soil::Laterite };
    road_plan(&ROAD, 0.6, zone, (Region::MountainTown, Region::MarketTown))
}
