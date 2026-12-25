//! The road between the large town and the mountain town: 4 km of bends between hills. The part with
//! coffee and villages beside the road comes later.

use super::{Area, Field, Plan, Point, Region, Standing, Zone, road_plan};
use crate::{map::Layout, soil::Soil};

/// From the large town, in the south-west, up to the mountain town.
const ROAD: [Point; 24] = [
    (-900.0, 810.0),
    (-740.0, 810.0),
    (-560.0, 750.0),
    (-380.0, 800.0),
    (-200.0, 740.0),
    (0.0, 790.0),
    (200.0, 730.0),
    (400.0, 780.0),
    (580.0, 720.0),
    (700.0, 580.0),
    (660.0, 400.0),
    (500.0, 300.0),
    (300.0, 330.0),
    (100.0, 270.0),
    (-100.0, 320.0),
    (-300.0, 250.0),
    (-440.0, 120.0),
    (-420.0, -60.0),
    (-280.0, -180.0),
    (-80.0, -160.0),
    (100.0, -230.0),
    (260.0, -350.0),
    (440.0, -390.0),
    (600.0, -390.0),
];

/// The village where the road turns back.
const VILLAGE: Area = Area { low: (550.0, 460.0), high: (770.0, 700.0) };

/// What people built at a spot of its own.
pub(super) const STANDING: [Standing; 0] = [];

/// Plants in rows.
pub(super) const FIELDS: [Field; 0] = [];

pub(super) fn plan() -> Plan {
    let zone = Zone { area: VILLAGE, layout: Layout::Winding, soil: Soil::RedClay };
    road_plan(&ROAD, 0.8, zone, (Region::LargeTown, Region::MountainTown))
}
