//! The power station, the stores and the factories. Their gates are closed, so a rider goes around them.

use benskin_sim::map::BuildingKind;

use super::{NONE, Plan, UP};

/// The plan of this building, or `None` when it is solid as a whole.
pub(super) fn of(kind: BuildingKind) -> Option<&'static Plan> {
    match kind {
        BuildingKind::PowerStation => Some(&POWER_STATION),
        BuildingKind::Warehouse => Some(&WAREHOUSE),
        BuildingKind::Depot => Some(&DEPOT),
        BuildingKind::BottlingWorks => Some(&BOTTLING_WORKS),
        BuildingKind::Factory => Some(&FACTORY),
        _ => None,
    }
}

/// The hall, the office, the two towers of pipes, the ends of the two coolers, and the drums. A rider
/// gets through under the coolers.
const POWER_STATION: Plan = Plan {
    blocks: &[
        [-13.1, 13.1, -9.6, 1.35, UP],
        [-3.2, 3.2, 5.3, 9.3, UP],
        [-7.3, -5.5, 5.2, 7.1, UP],
        [5.5, 7.3, 5.2, 7.1, UP],
        [-14.4, -14.0, 5.8, 9.4, 3.8],
        [-9.1, -8.7, 5.8, 9.4, 3.8],
        [8.7, 9.1, 5.8, 9.4, 3.8],
        [14.0, 14.4, 5.8, 9.4, 3.8],
        [-14.4, -12.3, 2.2, 3.0, 1.0],
    ],
    // The legs of the towers, and the short posts beside the door.
    posts: (
        &[
            (-7.65, 4.95),
            (-5.15, 4.95),
            (-7.65, 7.45),
            (-5.15, 7.45),
            (5.15, 4.95),
            (7.65, 4.95),
            (5.15, 7.45),
            (7.65, 7.45),
            (-4.65, 9.7),
            (4.65, 9.7),
        ],
        0.15,
    ),
    over: &[[-14.4, -8.7, 5.8, 9.4, 2.6], [8.7, 14.4, 5.8, 9.4, 2.6]],
    ..NONE
};

/// The store, its dock with the goods on it, and the posts at the corners of the dock.
const WAREHOUSE: Plan = Plan {
    blocks: &[[-12.1, 12.1, -7.1, 4.7, UP], [-10.9, 10.7, 4.7, 7.2, 2.0]],
    posts: (&[(-11.4, 7.15), (10.95, 7.15), (11.75, 7.15)], 0.15),
    ..NONE
};

/// The store, the drums and the two posts beside its door.
const DEPOT: Plan = Plan {
    blocks: &[[-7.9, 7.95, -10.1, 9.3, UP], [6.7, 7.9, 9.3, 10.0, 1.0]],
    posts: (&[(-3.3, 10.0), (3.3, 10.0)], 0.2),
    ..NONE
};

/// The hall, the ladder, the low pipes, and the feet of the three tanks. The tanks stand on legs.
const BOTTLING_WORKS: Plan = Plan {
    blocks: &[
        [-13.1, 3.5, -7.8, 5.3, UP],
        [4.7, 5.9, -2.45, -1.2, UP],
        [8.0, 9.2, -2.45, -1.2, UP],
        [11.3, 12.5, -2.45, -1.2, UP],
        [12.45, 13.1, -0.7, 0.05, UP],
        [5.15, 5.45, -1.2, 1.1, 0.8],
        [8.45, 8.75, -1.2, 1.1, 0.8],
        [11.75, 12.05, -1.2, 1.1, 0.8],
        [4.4, 13.1, 1.1, 1.5, 0.8],
    ],
    posts: (
        &[
            (4.2, -1.15),
            (4.5, -2.95),
            (6.05, -0.8),
            (6.4, -2.65),
            (7.5, -1.15),
            (7.8, -2.95),
            (9.35, -0.8),
            (9.7, -2.65),
            (10.8, -1.15),
            (11.1, -2.95),
            (12.65, -0.8),
            (13.0, -2.65),
        ],
        0.15,
    ),
    over: &[[4.1, 13.1, -3.1, -0.6, 1.6]],
    ..NONE
};

/// The hall, its chimney, and the drums.
const FACTORY: Plan = Plan {
    blocks: &[
        [-11.1, 8.1, -7.35, 6.2, UP],
        [8.5, 11.3, -4.5, -1.7, UP],
        [8.6, 10.85, 1.95, 3.4, 1.0],
    ],
    ..NONE
};
