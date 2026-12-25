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

/// The seats, and the steps before them.
const PARADE_STAND: Plan =
    Plan { blocks: &[[-11.1, 11.1, -4.4, 3.2, UP], [-6.1, 6.3, 3.2, 4.45, 0.8]], ..NONE };

/// What hangs under the wagon, and its body over the rails.
const OLD_WAGON: Plan = Plan {
    blocks: &[[-3.95, 3.95, -1.2, 1.2, UP]],
    over: &[[-8.5, 8.5, -1.29, 1.29, 1.6]],
    ..NONE
};
