//! The landmarks of Nkongsamba. Their doors are closed, so a rider goes around them.

use benskin_sim::map::BuildingKind;

use super::{NONE, Plan, UP};

/// The plan of this landmark, or `None` when it is solid as a whole.
pub(super) fn of(kind: BuildingKind) -> Option<&'static Plan> {
    match kind {
        BuildingKind::RailwayStation => Some(&RAILWAY_STATION),
        BuildingKind::GoodsShed => Some(&GOODS_SHED),
        BuildingKind::MarketGate => Some(&MARKET_GATE),
        BuildingKind::CoveredMarket => Some(&COVERED_MARKET),
        BuildingKind::LeleMonument => Some(&LELE_MONUMENT),
        BuildingKind::TownHall => Some(&TOWN_HALL),
        BuildingKind::Cathedral => Some(&CATHEDRAL),
        BuildingKind::ParadeStand => Some(&PARADE_STAND),
        BuildingKind::OldWagon => Some(&OLD_WAGON),
        _ => None,
    }
}

/// The house, its porch, and the bench beside it.
const RAILWAY_STATION: Plan = Plan {
    blocks: &[
        [-7.2, 7.2, -5.65, 4.7, UP],
        [-2.0, 1.4, 4.7, 5.7, UP],
        [-2.0, -1.55, 5.7, 6.2, UP],
        [1.0, 1.4, 5.7, 6.2, UP],
        [3.3, 6.7, 5.75, 6.2, 1.7],
    ],
    ..NONE
};

/// The shed on its platform, and the steps up to it.
const GOODS_SHED: Plan =
    Plan { blocks: &[[-13.5, 13.4, -5.25, 6.1, UP], [-12.6, -10.6, 6.1, 7.2, 1.0]], ..NONE };

/// The two sides of the gate tower of a market. Its roof is wider.
const MARKET_GATE: Plan =
    Plan { blocks: &[[-3.5, -1.7, -2.4, 2.4, UP], [1.7, 3.5, -2.4, 2.4, UP]], ..NONE };

/// The hall, and the walls beside its steps.
const COVERED_MARKET: Plan = Plan {
    blocks: &[
        [-14.0, 14.1, -5.75, 5.65, UP],
        [-12.45, -11.65, 5.65, 6.6, 0.8],
        [-1.6, -0.75, 5.65, 6.6, 0.8],
        [1.05, 1.9, 5.65, 6.6, 0.8],
        [8.8, 9.65, 5.65, 6.6, 0.8],
    ],
    ..NONE
};

/// Its round foot, as three boxes.
const LELE_MONUMENT: Plan = Plan {
    blocks: &[
        [-2.85, 2.85, -1.2, 1.2, UP],
        [-2.35, 2.35, -1.95, 1.95, UP],
        [-1.6, 1.6, -2.7, 2.7, UP],
    ],
    ..NONE
};

/// The house between its two wings, the porch, the steps of the right wing, and the pole of the flag.
const TOWN_HALL: Plan = Plan {
    blocks: &[
        [-7.3, 7.4, -5.3, 3.2, UP],
        [-13.3, -7.1, -4.6, 4.2, UP],
        [7.0, 13.4, -4.6, 4.2, UP],
        [-1.75, 1.65, 3.2, 4.4, UP],
        [-1.75, -1.1, 4.4, 5.0, UP],
        [1.2, 1.65, 4.4, 5.0, UP],
        [8.75, 11.4, 4.2, 6.0, 0.95],
    ],
    posts: (&[(-2.95, 5.7)], 0.1),
    ..NONE
};

/// The nave, which gets wider towards its front, the two walls and the two pillars of the porch on its
/// floor, and the two blades of the bell tower.
const CATHEDRAL: Plan = Plan {
    floors: &[[-5.9, 10.9, 8.8, 13.3, 0.48]],
    blocks: &[
        [-3.6, 8.8, -13.1, -7.2, UP],
        [-4.15, 9.4, -7.2, -4.0, UP],
        [-4.7, 9.9, -4.0, 1.5, UP],
        [-5.1, 10.3, 1.5, 5.0, UP],
        [-5.4, 10.6, 5.0, 8.95, UP],
        [-6.1, -5.3, 8.6, 12.4, UP],
        [10.5, 11.2, 8.6, 12.4, UP],
        [-1.8, -1.2, 11.6, 12.2, UP],
        [6.4, 7.0, 11.6, 12.2, UP],
        [-11.0, -10.4, 6.2, 8.8, UP],
        [-8.8, -8.2, 6.2, 8.8, UP],
    ],
    ..NONE
};

/// The round hall as boxes, the porch, the ring of pillars, and the four pillars
/// of the bell tower.
pub(crate) const ROUND_CHURCH: Plan = Plan {
    floors: &[[-1.4, 5.2, 9.1, 11.7, 0.59]],
    blocks: &[
        [-6.0, 9.8, -3.35, 1.65, UP],
        [-5.4, 9.1, -5.25, 3.55, UP],
        [-4.3, 8.1, -6.75, 5.05, UP],
        [-3.0, 6.7, -7.85, 6.15, UP],
        [-1.4, 5.2, -8.7, 7.0, UP],
        [-1.4, -0.3, 9.4, 12.1, UP],
        [4.1, 5.1, 9.4, 12.1, UP],
    ],
    posts: (
        &[
            (-0.2, -11.1),
            (3.9, -11.1),
            (-3.9, -9.5),
            (7.6, -9.5),
            (-6.8, -6.7),
            (10.6, -6.7),
            (-8.3, -2.9),
            (12.1, -2.9),
            (-8.3, 1.1),
            (12.1, 1.1),
            (-6.8, 4.9),
            (10.6, 4.9),
            (-3.9, 7.7),
            (7.6, 7.7),
            (-0.2, 9.4),
            (3.9, 9.4),
            (-13.2, 4.1),
            (-10.2, 4.1),
            (-13.2, 7.1),
            (-10.2, 7.1),
        ],
        0.45,
    ),
    ..NONE
};

/// The seats, and the steps before them.
const PARADE_STAND: Plan =
    Plan { blocks: &[[-11.1, 11.1, -4.4, 3.2, UP], [-6.1, 6.3, 3.2, 4.45, 0.8]], ..NONE };

/// What hangs under the wagon, and its body over the rails.
const OLD_WAGON: Plan = Plan {
    blocks: &[[-3.95, 3.95, -1.2, 1.2, UP]],
    over: &[[-8.5, 8.5, -1.29, 1.29, 1.6]],
    ..NONE
};
