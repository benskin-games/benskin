//! The zebus and goats who are for sale at a cattle market: in its pens, and tied under its shed.

use super::{Home, Kind};
use crate::{
    chase::Place,
    map::{Building, BuildingKind},
};

/// One pen after so many has goats.
const GOATS_EVERY: usize = 3;
/// The floor of the shed above the ground, in metres.
const FLOOR: f32 = 0.18;

/// Seen from the middle of a pen, the way of each zebu: how far along the front, then the end near
/// the gate and the end near the hay or the trough. They are far enough apart to turn around.
const ZEBUS: [(f32, f32, f32); 3] = [(-2.4, 1.75, 0.2), (0.0, 1.7, -1.75), (2.4, 1.75, -0.7)];
/// The same for each goat.
const GOATS: [(f32, f32, f32); 6] = [
    (-2.9, 2.3, -0.4),
    (-1.8, 1.6, -0.4),
    (-0.7, 2.4, -2.3),
    (0.4, 1.2, -1.3),
    (1.5, 2.4, -1.3),
    (2.6, 1.9, -1.3),
];
/// Where each zebu is tied in the shed: along its front, and ahead of its middle. All of them look at
/// the buyers. The part with the gap to ride in stays free.
const TIED: [Place; 6] =
    [(-5.0, 0.1), (-3.7, 0.0), (-2.15, 1.55), (-0.75, 1.5), (3.7, 0.0), (5.0, 0.1)];

/// The homes of the animals who are for sale in these buildings.
pub(super) fn homes(buildings: &[Building]) -> Vec<Home> {
    let of = |kind| buildings.iter().filter(move |it: &&Building| it.kind == kind);
    let pens = of(BuildingKind::CattlePen).enumerate().flat_map(|(number, pen)| {
        let (kind, ways) = if number % GOATS_EVERY == 1 {
            (Kind::Goat, GOATS.as_slice())
        } else {
            (Kind::Zebu, ZEBUS.as_slice())
        };
        ways.iter().map(move |&(along, front, back)| {
            Home::new(kind, vec![seen_from(pen, along, front), seen_from(pen, along, back)])
        })
    });
    let tied = of(BuildingKind::CattleShed).flat_map(|shed| {
        TIED.map(|(along, ahead)| Home {
            towards: Some(shed.towards),
            floor: FLOOR,
            ..Home::new(Kind::Zebu, vec![seen_from(shed, along, ahead)])
        })
    });
    pens.chain(tied).collect()
}

/// A place in a building, from its middle.
fn seen_from(building: &Building, along: f32, ahead: f32) -> Place {
    let ((x, z), (ahead_x, ahead_z)) = (building.area.middle(), building.towards);
    (x + ahead_x * ahead + ahead_z * along, z + ahead_z * ahead - ahead_x * along)
}
