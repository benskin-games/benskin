//! The four neighbourhoods around the first three, and the roads through open land between them.
//!
//! The roads make a ring around the town, so two ways lead to every place. All borders lie on the
//! squares of the ground, 20 metres wide, and most straight roads lie in the middle of a square.

use fastrand::Rng;

use super::{Point, lane, minus, paved, winding};
use crate::{
    map::{Area, Layout, Life, Place, PlaceKind, Street, Zone},
    soil::Soil,
};

/// The market, in the south. The main street ends there.
const MARKET: Area = Area { low: (-190.0, 300.0), high: (190.0, 620.0) };
/// The bus station, in the north, at the end of the road out.
const STATION: Area = Area { low: (-190.0, -1160.0), high: (190.0, -860.0) };
/// The housing estate, in the north-east.
const ESTATE: Area = Area { low: (550.0, -680.0), high: (970.0, -340.0) };
/// The lowland, in the south-west.
const LOWLAND: Area = Area { low: (-770.0, 300.0), high: (-450.0, 700.0) };

/// The ground of the roads between the neighbourhoods. The earth roads bend, so they need more. No
/// two of them overlap, or the bank at the edge would be there twice.
const OPEN: [Area; 10] = [
    // From the heavy axis to the estate, and from there to the bus station.
    Area { low: (510.0, -180.0), high: (730.0, -120.0) },
    Area { low: (730.0, -340.0), high: (790.0, -120.0) },
    Area { low: (730.0, -1040.0), high: (790.0, -680.0) },
    Area { low: (190.0, -1040.0), high: (730.0, -980.0) },
    // Through the bush, from the bus station to the lowland.
    Area { low: (-550.0, -1060.0), high: (-190.0, -960.0) },
    Area { low: (-650.0, -1060.0), high: (-550.0, 300.0) },
    // From there to the old quarter.
    Area { low: (-550.0, -60.0), high: (-510.0, 0.0) },
    // From the market to the lowland and to the new quarter.
    Area { low: (-450.0, 400.0), high: (-190.0, 460.0) },
    Area { low: (190.0, 400.0), high: (290.0, 460.0) },
    Area { low: (290.0, 200.0), high: (350.0, 460.0) },
];

/// Where the ways enter the lowland.
const INTO_THE_LOWLAND: [(Point, Life); 2] =
    [((-600.0, 300.0), Life::Lowland), ((-450.0, 430.0), Life::Lowland)];
/// Where the way from the bush enters the old quarter.
const INTO_THE_OLD: Point = (-510.0, -30.0);

pub(super) fn zones() -> [Zone; 4] {
    [
        Zone { area: MARKET, layout: Layout::Mixed, soil: Soil::Laterite },
        Zone { area: STATION, layout: Layout::Mixed, soil: Soil::Laterite },
        Zone { area: ESTATE, layout: Layout::Grid, soil: Soil::RedClay },
        // Water stands there after every rain.
        Zone { area: LOWLAND, layout: Layout::Winding, soil: Soil::ValleyClay },
    ]
}

/// The ground between the neighbourhoods.
pub(crate) fn open_land() -> [Area; 10] {
    OPEN
}

/// The middle of each neighbourhood, where its landmark stands.
pub(crate) fn places() -> [Place; 4] {
    [
        Place { kind: PlaceKind::Market, at: (0.0, 430.0) },
        Place { kind: PlaceKind::BusStation, at: (0.0, -1010.0) },
        Place { kind: PlaceKind::HousingEstate, at: (760.0, -470.0) },
        Place { kind: PlaceKind::Lowland, at: (-600.0, 300.0) },
    ]
}

/// Every lane. `old` are those of the old quarter, where one of the roads ends.
pub(super) fn lanes(seed: u32, old: &[Vec<Street>]) -> Vec<Vec<Street>> {
    let mut lanes = market();
    lanes.extend(station());
    lanes.extend(estate());
    lanes.extend(roads(old));
    let mut rng = Rng::with_seed(u64::from(seed) ^ 0x10e);
    lanes.extend(winding(&LOWLAND, &INTO_THE_LOWLAND, &mut rng, |rng| match rng.u8(0..10) {
        0 | 1 => Life::Quiet,
        _ => Life::Lowland,
    }));
    lanes
}

/// Two straight streets that traders filled, and crooked lanes between them.
fn market() -> Vec<Vec<Street>> {
    vec![
        lane(&[(0.0, 300.0), (0.0, 430.0)], 0.2, Life::Trade),
        lane(&[(0.0, 430.0), (0.0, 510.0)], 0.2, Life::Homes),
        // The stalls are west and north of the hall. All four sides are too much for a phone.
        lane(&[(-190.0, 430.0), (0.0, 430.0)], 0.15, Life::Trade),
        lane(&[(0.0, 430.0), (190.0, 430.0)], 0.15, Life::OldHomes),
        lane(&[(-140.0, 350.0), (140.0, 350.0)], 0.1, Life::Homes),
        lane(&[(-140.0, 510.0), (140.0, 510.0)], 0.05, Life::OldHomes),
        lane(
            &[(-140.0, 350.0), (-152.0, 390.0), (-140.0, 430.0), (-128.0, 470.0), (-140.0, 510.0)],
            0.1,
            Life::OldHomes,
        ),
        lane(
            &[(140.0, 350.0), (152.0, 390.0), (140.0, 430.0), (128.0, 470.0), (140.0, 510.0)],
            0.3,
            Life::Homes,
        ),
        lane(&[(-70.0, 350.0), (-60.0, 390.0), (-70.0, 430.0)], 0.05, Life::OldHomes),
        lane(&[(70.0, 430.0), (60.0, 470.0), (70.0, 510.0)], 0.05, Life::OldHomes),
        lane(&[(0.0, 510.0), (-10.0, 550.0), (0.0, 590.0)], 0.1, Life::Quiet),
    ]
}

/// Broken asphalt around the place where the buses stop.
fn station() -> Vec<Vec<Street>> {
    vec![
        lane(&[(0.0, -860.0), (0.0, -1110.0)], 0.35, Life::Station),
        lane(&[(190.0, -1010.0), (-190.0, -1010.0)], 0.3, Life::Station),
        lane(&[(-120.0, -910.0), (120.0, -910.0)], 0.25, Life::Homes),
        lane(&[(-120.0, -1110.0), (120.0, -1110.0)], 0.15, Life::Trade),
        lane(&[(120.0, -910.0), (120.0, -1110.0)], 0.2, Life::Homes),
        lane(
            &[
                (-120.0, -910.0),
                (-132.0, -960.0),
                (-120.0, -1010.0),
                (-108.0, -1060.0),
                (-120.0, -1110.0),
            ],
            0.1,
            Life::OldHomes,
        ),
    ]
}

/// Smooth streets between villas.
fn estate() -> Vec<Vec<Street>> {
    let across = |z| paved(lane(&[(600.0, z), (920.0, z)], 0.75, Life::Estate));
    let along = |x| paved(lane(&[(x, -390.0), (x, -630.0)], 0.75, Life::Estate));
    vec![
        lane(&[(760.0, -340.0), (760.0, -680.0)], 0.95, Life::Estate),
        across(-390.0),
        across(-470.0),
        across(-550.0),
        across(-630.0),
        along(600.0),
        along(920.0),
    ]
}

/// The ring. The good road in the east is the fast one, and the police know it.
fn roads(old: &[Vec<Street>]) -> Vec<Vec<Street>> {
    let mut to_the_old = vec![(-600.0, -30.0), INTO_THE_OLD];
    to_the_old.extend(nearest_stop(old, INTO_THE_OLD));
    vec![
        lane(&[(480.0, -150.0), (760.0, -150.0), (760.0, -340.0)], 0.9, Life::OpenRoad),
        lane(&[(760.0, -680.0), (760.0, -1010.0), (190.0, -1010.0)], 0.9, Life::OpenRoad),
        lane(
            &[(-190.0, -1010.0), (-300.0, -1000.0), (-430.0, -1022.0), (-600.0, -1010.0)],
            0.15,
            Life::OpenRoad,
        ),
        lane(
            &[
                (-600.0, -1010.0),
                (-596.0, -900.0),
                (-610.0, -740.0),
                (-592.0, -560.0),
                (-612.0, -380.0),
                (-588.0, -200.0),
                (-600.0, -30.0),
            ],
            0.1,
            Life::OpenRoad,
        ),
        lane(
            &[(-600.0, -30.0), (-606.0, 60.0), (-590.0, 170.0), (-600.0, 300.0)],
            0.1,
            Life::OpenRoad,
        ),
        lane(&to_the_old, 0.2, Life::OldHomes),
        lane(&[(-190.0, 430.0), (-320.0, 420.0), (-450.0, 430.0)], 0.15, Life::OpenRoad),
        lane(&[(320.0, 150.0), (320.0, 430.0), (190.0, 430.0)], 0.4, Life::OpenRoad),
    ]
}

/// The nearest crossing, bend or end of these lanes.
fn nearest_stop(lanes: &[Vec<Street>], to: Point) -> Option<Point> {
    let away = |at: &Point| super::length(minus(*at, to));
    let ends = lanes.iter().flatten().flat_map(|street| [street.from, street.to]);
    ends.min_by(|one, other| away(one).total_cmp(&away(other)))
}
