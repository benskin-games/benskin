//! The market town, Mbouda: a national road for its main street, and one of the largest markets of the
//! highlands right beside it.
//!
//! It takes the spirit of the real town and is no copy of it. The market lies between the main street
//! and the street behind it, which come together at its end. Straight streets lie beside it, and
//! crooked lanes on the other side of the main street. The road of the other towns comes in through a
//! green valley, from where the whole town shows.

use super::{Area, Field, Gate, Plan, Point, Region, Standing, Zone, ground_beside, lane};
use crate::{
    map::{BuildingKind, BumpKind, Crop, Hill, Layout, Life, Place, PlaceKind, SpeedBump, Street},
    soil::Soil,
};

/// The market, and the straight streets around the main one.
const CENTRE: Area = Area { low: (-110.0, -520.0), high: (250.0, 620.0) };
/// Where the lanes wind, on the left of who comes from the gate.
const OLD: Area = Area { low: (-450.0, -340.0), high: (-110.0, 600.0) };
/// The newer houses, behind the market.
const NEW: Area = Area { low: (250.0, -240.0), high: (450.0, 580.0) };

/// Where the road from the mountain town comes in.
const GATE: [Point; 2] = [(400.0, -740.0), (240.0, -770.0)];

/// The two lanes of the market, along the main street.
const LANES: [f32; 2] = [55.0, 105.0];
/// Where the market starts and where it ends, along both of them.
const MARKET: (f32, f32) = (90.0, -230.0);

const LEFT: (f32, f32) = (-1.0, 0.0);
const RIGHT: (f32, f32) = (1.0, 0.0);
/// Where the roofs of the market stand along its lanes: five before the street across, five after it.
const ROOFS: [f32; 10] = [74.2, 43.1, 12.0, -19.1, -50.2, -89.9, -121.0, -152.1, -183.2, -214.3];
/// Two small stands fill the ground after a roof. A bike slips through beside each of them.
const AFTER_A_ROOF: [f32; 2] = [12.45, 18.65];

const fn at(kind: BuildingKind, x: f32, z: f32, towards: (f32, f32)) -> Standing {
    Standing { kind, at: (x, z), towards }
}

/// The roofs and the stands of the market, then the animals, then the high houses of the centre.
pub(super) const STANDING: [Standing; 114] = {
    use BuildingKind::{
        Bank, CattlePen, CattleRamp, CattleShed, DrumMonument, MarketShed, RiderMonument, Stall,
        TallBuilding,
    };
    // One row on each side of each lane: the front of a roof is 8 m from it, and of a stand 7 m.
    const SIDES: [(f32, (f32, f32)); 4] =
        [(LANES[0], RIGHT), (LANES[0], LEFT), (LANES[1], RIGHT), (LANES[1], LEFT)];
    let mut all = [at(Bank, 16.4, 121.0, LEFT); 114];
    let mut number = 0;
    while number < 4 * ROOFS.len() {
        let (lane, towards) = SIDES[number % 4];
        all[number] = at(MarketShed, lane - 12.2 * towards.0, ROOFS[number / 4], towards);
        number += 1;
    }
    let mut roof = 0;
    while roof < ROOFS.len() {
        let mut stand = 0;
        // No stand is on the street after the last roof of each half.
        while stand < 8 && roof % 5 != 4 {
            let (lane, towards) = SIDES[stand % 4];
            let z = ROOFS[roof] - AFTER_A_ROOF[stand / 4];
            all[number] = at(Stall, lane - 8.3 * towards.0, z, towards);
            number += 1;
            stand += 1;
        }
        roof += 1;
    }
    let rest = [
        at(CattleShed, 67.5, -262.0, LEFT),
        at(CattlePen, 67.0, -290.0, LEFT),
        at(CattlePen, 67.0, -302.0, LEFT),
        at(CattlePen, 43.0, -290.0, RIGHT),
        at(CattleRamp, 41.5, -274.0, RIGHT),
        // They show from the valley.
        at(TallBuilding, -17.0, 62.0, RIGHT),
        at(TallBuilding, -17.0, 118.0, RIGHT),
        at(TallBuilding, 17.0, 220.0, LEFT),
        // The landmark, on a corner of the crossroads with the road to the north.
        at(RiderMonument, 17.2, 543.5, LEFT),
        // On the corner where the main street comes to the market.
        at(DrumMonument, 17.2, 102.5, LEFT),
    ];
    let mut other = 0;
    while other < rest.len() {
        all[number + other] = rest[other];
        other += 1;
    }
    all
};

/// What grows in the valley, on both sides of the road.
pub(super) const FIELDS: [Field; 3] = [
    Field {
        plant: Crop::Banana,
        area: Area { low: (66.0, -676.0), high: (108.0, -650.0) },
        apart: 7.0,
    },
    Field {
        plant: Crop::Banana,
        area: Area { low: (28.0, -748.0), high: (76.0, -734.0) },
        apart: 7.0,
    },
    Field {
        plant: Crop::Banana,
        area: Area { low: (130.0, -794.0), high: (200.0, -784.0) },
        apart: 7.0,
    },
];

/// What people built at a spot of its own.
pub(super) const STANDING: [Standing; 0] = [];

/// Plants in rows.
pub(super) const FIELDS: [Field; 0] = [];

pub(super) fn plan() -> Plan {
    let mut lanes = vec![vec![
        Street::new((0.0, 600.0), (0.0, 300.0), 0.88, Life::Avenue).main(),
        Street::new((0.0, 300.0), (0.0, 90.0), 0.9, Life::Avenue).main(),
        // The banks and the offices look at the market.
        Street::new((0.0, 90.0), (0.0, -70.0), 0.9, Life::Axis).main(),
        Street::new((0.0, -70.0), (0.0, -560.0), 0.9, Life::Avenue).main(),
    ]];
    lanes.extend(market());
    lanes.extend(behind_the_market());
    lanes.extend(old());
    lanes.extend(back_lanes());
    // Down into the valley, and up to the gate.
    lanes.push(lane(
        &[(0.0, -560.0), (26.0, -650.0), (110.0, -730.0), GATE[1], GATE[0]],
        0.88,
        Life::OpenRoad,
    ));
    let zone = |area, layout, soil| Zone { area, layout, soil };
    let zones = vec![
        zone(CENTRE, Layout::Mixed, Soil::Laterite),
        zone(OLD, Layout::Winding, Soil::RedClay),
        zone(NEW, Layout::Grid, Soil::RedClay),
    ];
    Plan {
        open: ground_beside(&lanes, 40.0, &[CENTRE, OLD, NEW]),
        zones,
        places: vec![
            Place { kind: PlaceKind::Market, at: (LANES[0], -70.0) },
            Place { kind: PlaceKind::CattleMarket, at: (LANES[0], -300.0) },
            Place { kind: PlaceKind::BusStation, at: (0.0, 410.0) },
        ],
        lit: vec![(0.0, 530.0), (0.0, 300.0), (0.0, 90.0), (0.0, -70.0), (0.0, -230.0)],
        bumps: [115.0, -45.0, -205.0]
            .map(|z| SpeedBump { kind: BumpKind::Laid, at: (0.0, z), is_across: false })
            .to_vec(),
        gates: vec![Gate::new(GATE[0], GATE[1], Region::SecondRoad)],
        lanes,
        kiosk: Some((16.0, 150.0)),
        workshop: Some((-16.0, -180.0)),
        // The valley: a hill that goes down.
        hills: vec![Hill { middle: (62.0, -700.0), radius: 135.0, height: -9.5 }],
    }
}

/// Two lanes full of traders, and the ways that cross them. The cattle stand at the far end.
fn market() -> Vec<Vec<Street>> {
    let [left, right] = LANES;
    let (near, far) = MARKET;
    vec![
        lane(&[(left, near), (left, far)], 0.1, Life::Trade),
        lane(&[(right, near), (right, far)], 0.05, Life::Trade),
        lane(&[(0.0, near), (234.0, near)], 0.45, Life::Trade),
        lane(&[(0.0, -70.0), (184.615_38, -70.0)], 0.2, Life::Trade),
        lane(&[(0.0, far), (150.0, far)], 0.3, Life::Trade),
        lane(&[(left, far), (left, -340.0), (0.0, -350.0)], 0.1, Life::OldHomes),
    ]
}

/// The street that the trucks of the market take, straight streets, and newer houses.
fn behind_the_market() -> Vec<Vec<Street>> {
    vec![
        lane(
            &[
                (300.0, 530.0),
                (300.0, 300.0),
                (280.0, 200.0),
                (234.0, 90.0),
                (200.0, 10.0),
                (175.0, -120.0),
                (150.0, -230.0),
                (105.0, -400.0),
                (0.0, -480.0),
            ],
            0.55,
            Life::Homes,
        ),
        lane(&[(0.0, 530.0), (300.0, 530.0)], 0.5, Life::Homes),
        lane(&[(0.0, 410.0), (300.0, 410.0)], 0.35, Life::Homes),
        lane(&[(0.0, 300.0), (300.0, 300.0)], 0.4, Life::Homes),
        lane(&[(0.0, 200.0), (280.0, 200.0)], 0.3, Life::OldHomes),
        lane(&[(105.0, 90.0), (105.0, 530.0)], 0.25, Life::OldHomes),
        lane(&[(200.0, 200.0), (200.0, 530.0)], 0.2, Life::OldHomes),
        lane(
            &[
                (300.0, 410.0),
                (378.0, 400.0),
                (412.0, 300.0),
                (405.0, 180.0),
                (360.0, 80.0),
                (285.0, 30.0),
                (200.0, 10.0),
            ],
            0.2,
            Life::OldHomes,
        ),
        lane(&[(280.0, 200.0), (345.0, 192.0), (405.0, 180.0)], 0.15, Life::OldHomes),
        lane(
            &[(360.0, 80.0), (362.0, -30.0), (300.0, -120.0), (228.0, -175.0), (150.0, -230.0)],
            0.15,
            Life::OldHomes,
        ),
        lane(&[(285.0, 30.0), (274.0, -50.0), (300.0, -120.0)], 0.1, Life::OldHomes),
    ]
}

/// Narrow lanes through the middle of the blocks, so that houses stand there too and not only around
/// them.
fn back_lanes() -> Vec<Vec<Street>> {
    let lanes: [&[Point]; 28] = [
        // Behind the main street and the straight streets.
        &[(55.0, 90.0), (55.0, 530.0)],
        &[(152.0, 200.0), (152.0, 530.0)],
        &[(250.0, 200.0), (250.0, 530.0)],
        &[(234.0, 90.0), (300.0, 105.0), (345.0, 192.0)],
        &[(300.0, 300.0), (355.0, 296.0), (412.0, 300.0)],
        &[(55.0, -340.0), (62.0, -385.0), (105.0, -400.0)],
        // In the old quarter.
        &[(-305.0, -88.0), (-296.0, -5.0), (-290.0, 78.0), (-285.0, 150.0), (-300.0, 228.0)],
        &[(-208.0, -185.0), (-265.0, -160.0), (-305.0, -88.0)],
        &[(-92.0, -150.0), (-150.0, -160.0), (-208.0, -185.0)],
        &[(-145.0, -88.0), (-135.0, 0.0), (-160.0, 150.0)],
        &[(-90.0, 10.0), (-135.0, 0.0)],
        &[(-300.0, 228.0), (-310.0, 330.0), (-350.0, 470.0)],
        &[(-215.0, 340.0), (-310.0, 330.0), (-412.0, 280.0)],
        &[(-92.0, 410.0), (-150.0, 400.0), (-198.0, 430.0)],
        &[(-150.0, 290.0), (-150.0, 400.0)],
        &[(-88.0, 200.0), (-130.0, 205.0), (-205.0, 235.0)],
        // Through the middle of the blocks, so that none is empty inside.
        &[(-42.0, -294.0), (-40.0, -64.0), (-44.0, 86.0), (-42.0, 302.0), (-50.0, 538.0)],
        &[(-275.0, -251.0), (-322.0, -170.0), (-345.0, -99.0), (-350.0, 76.0)],
        &[(-350.0, 76.0), (-345.0, 196.0), (-360.0, 305.0), (-372.0, 426.0)],
        &[(-250.0, -76.0), (-240.0, 68.0), (-245.0, 231.0), (-258.0, 335.0), (-290.0, 502.0)],
        &[(-120.0, 119.0), (-120.0, 204.0)],
        &[(-162.0, -296.0), (-150.0, -160.0)],
        &[(-150.0, 400.0), (-165.0, 537.0)],
        &[(160.0, -70.0), (166.0, 90.0), (152.0, 200.0)],
        &[(222.0, -180.0), (228.0, -60.0), (245.0, 18.0)],
        &[(285.0, 30.0), (300.0, 105.0)],
        &[(345.0, 192.0), (355.0, 296.0)],
        &[(340.0, 297.0), (340.0, 404.0)],
    ];
    lanes.into_iter().map(|points| lane(points, 0.1, Life::OldHomes)).collect()
}

/// The road to the north, and the lanes on both sides of it.
fn old() -> Vec<Vec<Street>> {
    vec![
        lane(
            &[
                (0.0, 90.0),
                (-75.0, 84.0),
                (-160.0, 150.0),
                (-205.0, 235.0),
                (-300.0, 228.0),
                (-392.0, 165.0),
            ],
            0.65,
            Life::Avenue,
        ),
        lane(
            &[(0.0, 530.0), (-105.0, 545.0), (-240.0, 528.0), (-350.0, 470.0), (-402.0, 385.0)],
            0.7,
            Life::Homes,
        ),
        lane(&[(-402.0, 385.0), (-412.0, 280.0), (-392.0, 165.0)], 0.3, Life::Homes),
        lane(
            &[
                (-392.0, 165.0),
                (-404.0, 30.0),
                (-382.0, -110.0),
                (-325.0, -215.0),
                (-220.0, -290.0),
                (-110.0, -302.0),
                (0.0, -290.0),
            ],
            0.35,
            Life::Homes,
        ),
        lane(
            &[(-75.0, 84.0), (-88.0, 200.0), (-76.0, 305.0), (-92.0, 410.0), (-105.0, 545.0)],
            0.2,
            Life::OldHomes,
        ),
        lane(&[(0.0, 410.0), (-92.0, 410.0)], 0.4, Life::Station),
        lane(
            &[(0.0, 300.0), (-76.0, 305.0), (-150.0, 290.0), (-205.0, 235.0)],
            0.2,
            Life::OldHomes,
        ),
        lane(&[(0.0, 200.0), (-88.0, 200.0)], 0.3, Life::Homes),
        lane(
            &[(-205.0, 235.0), (-215.0, 340.0), (-198.0, 430.0), (-240.0, 528.0)],
            0.1,
            Life::OldHomes,
        ),
        lane(
            &[
                (0.0, -70.0),
                (-72.0, -60.0),
                (-145.0, -88.0),
                (-225.0, -70.0),
                (-305.0, -88.0),
                (-382.0, -110.0),
            ],
            0.2,
            Life::OldHomes,
        ),
        lane(
            &[
                (-75.0, 84.0),
                (-90.0, 10.0),
                (-72.0, -60.0),
                (-92.0, -150.0),
                (-84.0, -225.0),
                (-110.0, -302.0),
            ],
            0.1,
            Life::OldHomes,
        ),
        lane(
            &[(-160.0, 150.0), (-188.0, 60.0), (-225.0, -70.0), (-208.0, -185.0), (-220.0, -290.0)],
            0.1,
            Life::OldHomes,
        ),
        lane(&[(-188.0, 60.0), (-290.0, 78.0), (-400.0, 75.0)], 0.1, Life::OldHomes),
    ]
}
