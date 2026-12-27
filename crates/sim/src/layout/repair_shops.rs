//! The repair shops of every map, but for the one on the main street of each town. A driver whose bike
//! breaks finds the next one without a ride through the whole town.

use super::{Point, Standing};
use crate::{map::BuildingKind, region::Region};

/// From the middle of its ground to where the driver stands at the counter, towards the street, in metres.
const COUNTER: f32 = 0.64;

/// Spread so that no street of the large town is much more than 500 m from a shop.
const LARGE_TOWN: [Standing; 10] = [
    // Between the centre and the market.
    shop((19.8, 281.6), (-0.9885, 0.1512)),
    // The new quarter.
    shop((461.9, -103.9), (0.0088, 1.0)),
    // The old quarter, and the lowland.
    shop((-363.0, -150.9), (-0.2835, -0.9590)),
    shop((-626.8, 279.7), (-0.9877, 0.1561)),
    // Between the hill and the university.
    shop((-317.9, -743.5), (-0.4797, 0.8774)),
    // The factories, and the housing estate.
    shop((360.3, -738.0), (1.0, 0.0)),
    shop((876.7, -609.9), (-0.5381, 0.8429)),
    // The mosque, the port and the fishermen.
    shop((904.1, 84.8), (-0.9189, -0.3945)),
    shop((902.5, 483.9), (-0.8094, 0.5873)),
    shop((541.4, 579.3), (0.9890, 0.1481)),
];

/// Before the first village, on the way to the second one, and behind the third one.
const FIRST_ROAD: [Standing; 3] = [
    shop((-374.2, 785.7), (0.3162, 0.9487)),
    shop((462.7, 746.7), (0.3162, 0.9487)),
    shop((-88.1, -149.0), (0.0995, -0.9950)),
];

const MOUNTAIN_TOWN: [Standing; 3] = [
    shop((403.1, 548.4), (0.8607, -0.5091)),
    shop((-143.2, -499.6), (0.8771, -0.4803)),
    shop((-211.9, 386.6), (-0.9921, -0.1251)),
];

/// Before each of the two villages, and on the way down to the market town.
const SECOND_ROAD: [Standing; 3] = [
    shop((445.4, -611.6), (0.2425, -0.9701)),
    shop((-413.2, -109.6), (0.9048, 0.4258)),
    shop((108.4, 292.2), (-0.3032, 0.9529)),
];

const MARKET_TOWN: [Standing; 3] = [
    shop((341.5, 398.9), (0.0316, -0.9995)),
    shop((-461.2, 241.4), (-0.1785, 0.9839)),
    shop((271.2, -501.6), (0.3069, 0.9517)),
];

const SLOPE_TOWN: [Standing; 2] = [
    // Beside the stadium.
    shop((174.8, 561.8), (0.9938, 0.1111)),
    shop((-255.4, -402.9), (0.9303, 0.3667)),
];

/// On firm land: beside the road to Grand Tchop, west of the market, and where the boardwalks start.
const LAKE_TOWN: [Standing; 3] = [
    shop((-20.5, -447.9), (0.9409, -0.3388)),
    shop((-310.8, -250.9), (0.1221, 0.9925)),
    shop((10.4, 53.0), (-1.0, 0.0)),
];

const fn shop(at: Point, towards: Point) -> Standing {
    Standing { kind: BuildingKind::RepairShop, at, towards }
}

/// The shops of this map. Only paths lead to the village in the forest, and nobody repairs bikes there.
pub(super) fn standing(region: Region) -> &'static [Standing] {
    match region {
        Region::LargeTown => &LARGE_TOWN,
        Region::FirstRoad => &FIRST_ROAD,
        Region::MountainTown => &MOUNTAIN_TOWN,
        Region::SecondRoad => &SECOND_ROAD,
        Region::MarketTown => &MARKET_TOWN,
        Region::ForestVillage => &[],
        Region::SlopeTown => &SLOPE_TOWN,
        Region::LakeTown => &LAKE_TOWN,
    }
}

/// Where a driver stands at the counter of each of them.
pub(crate) fn counters(region: Region) -> impl Iterator<Item = Point> + Clone {
    standing(region).iter().map(|Standing { at, towards, .. }| {
        (at.0 + COUNTER * towards.0, at.1 + COUNTER * towards.1)
    })
}
