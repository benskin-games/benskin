//! The hill, north of the old quarter: small houses on bases of stones, close to each other. One lane
//! goes round half way up, others climb straight over the top, and the market is at the foot.

use super::{Area, Point, Quarter, Rng, Standing, Zone, lane};
use crate::{
    map::{BuildingKind, Hill, Layout, Life, Place, PlaceKind},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (-510.0, -620.0), high: (-110.0, -200.0) };
/// The hill itself. Everybody finds their way by the mast on its top.
pub(crate) const HILLS: [Hill; 1] =
    [Hill { middle: (-281.0, -386.0), radius: 165.0, height: 12.0 }];
/// Where the lanes meet on the top.
const TOP: Point = (-268.0, -392.0);
/// The two roofs of the market, on both sides of its street.
pub(super) const STANDING: [Standing; 2] = [
    Standing { kind: BuildingKind::HillShed, at: (-292.0, -582.0), towards: (0.0, -1.0) },
    Standing { kind: BuildingKind::HillShed, at: (-250.0, -605.0), towards: (0.0, 1.0) },
];

/// How many numbers of lanes the quarter takes. The bumps of a road depend on its number, so a new lane
/// here must not change that of any other quarter: an empty lane only takes a number.
const NUMBERS: usize = 26;

/// The lanes on the slopes: narrow, dark and in a bad state.
const CLIMBS: [&[Point]; 7] = [
    // To the west, over the top.
    &[TOP, (-318.0, -412.0), (-366.0, -420.0), (-415.0, -408.0), (-465.0, -412.0)],
    // To the east.
    &[TOP, (-215.0, -408.0), (-178.0, -400.0), (-142.0, -408.0)],
    // Half way up, around the west side.
    &[
        (-225.0, -335.0),
        (-270.0, -312.0),
        (-325.0, -325.0),
        (-360.0, -370.0),
        (-366.0, -420.0),
        (-340.0, -465.0),
        (-295.0, -485.0),
        (-245.0, -478.0),
    ],
    // From there down to the road around the hill.
    &[(-360.0, -370.0), (-398.0, -340.0), (-435.0, -300.0)],
    &[(-325.0, -325.0), (-318.0, -285.0), (-310.0, -240.0)],
    &[(-340.0, -465.0), (-375.0, -510.0), (-400.0, -570.0)],
    &[(-295.0, -485.0), (-288.0, -535.0), (-270.0, -593.0)],
];

pub(super) fn quarter(rng: &mut Rng) -> Quarter {
    let mut lanes = vec![
        // Straight over the hill: shorter than the main street and the boulevard, but dark.
        lane(
            &[
                (-120.0, -150.0),
                (-150.0, -230.0),
                (-170.0, -265.0),
                (-190.0, -300.0),
                (-225.0, -335.0),
                TOP,
                (-245.0, -478.0),
                (-205.0, -540.0),
                (-180.0, -590.0),
                (-150.0, -650.0),
            ],
            0.15,
            Life::OldHomes,
        ),
        lane(&[(-350.0, -650.0), (-352.0, -600.0)], 0.5, Life::Homes),
        // The corner towards the large river.
        lane(
            &[(-440.0, -520.0), (-484.0, -545.0), (-468.0, -588.0), (-400.0, -570.0)],
            0.2,
            Life::Quiet,
        ),
        // The market, at the foot of the hill.
        lane(&[(-180.0, -590.0), (-270.0, -593.0), (-352.0, -600.0)], 0.3, Life::Trade),
        // The good road around the hill.
        lane(
            &[
                (-352.0, -600.0),
                (-400.0, -570.0),
                (-440.0, -520.0),
                (-465.0, -465.0),
                (-465.0, -412.0),
                (-462.0, -360.0),
                (-435.0, -300.0),
                (-385.0, -255.0),
                (-310.0, -240.0),
                (-230.0, -245.0),
                (-170.0, -265.0),
                (-146.0, -330.0),
                (-142.0, -408.0),
                (-152.0, -480.0),
                (-180.0, -590.0),
            ],
            0.5,
            Life::Homes,
        ),
    ];
    lanes.extend(CLIMBS.map(|points| lane(points, 0.05 + 0.2 * rng.f32(), Life::OldHomes)));
    lanes.resize(NUMBERS, Vec::new());
    let places = vec![
        Place { kind: PlaceKind::Hill, at: TOP },
        Place { kind: PlaceKind::SmallMarket, at: (-270.0, -593.0) },
    ];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Winding, soil: Soil::RedClay },
        lanes,
    }
}
