//! The buildings of the fishing village. Bikes ride between the tables of the fish shelter.

use benskin_sim::map::BuildingKind;

use super::{NONE, Plan, UP};

/// The plan of this building, or `None` when it does not belong to the village.
pub(super) fn of(kind: BuildingKind) -> Option<&'static Plan> {
    match kind {
        BuildingKind::BoardHouse => Some(&BOARD_HOUSE),
        BuildingKind::BlockHouse => Some(&BLOCK_HOUSE),
        BuildingKind::FishersBar => Some(&FISHERS_BAR),
        BuildingKind::FishShelter => Some(&FISH_SHELTER),
        BuildingKind::Smokehouse => Some(&SMOKEHOUSE),
        _ => None,
    }
}

/// The two doorsteps, its walls, the open door, the boards that lean beside it, and the bench on its right side.
const BOARD_HOUSE: Plan = Plan {
    floors: &[[-3.21, -2.2, 2.04, 2.35, 0.1], [1.03, 2.04, 2.04, 2.35, 0.1]],
    blocks: &[
        [-4.53, 4.4, -2.67, 2.15, UP],
        [1.2, 1.9, 2.15, 2.75, 2.0],
        [2.6, 4.4, 2.6, 2.93, 1.6],
        [4.4, 5.1, 0.6, 0.95, 1.6],
    ],
    posts: (&[(-4.45, 2.75), (-2.5, 2.75), (-0.3, 2.75), (1.9, 2.75), (4.3, 2.75)], 0.06),
    ..NONE
};

/// The two doorsteps, its walls, and the water barrel at the corner.
const BLOCK_HOUSE: Plan = Plan {
    floors: &[[-0.19, 0.81, 2.05, 2.36, 0.1], [1.91, 2.91, 2.05, 2.36, 0.1]],
    blocks: &[[-3.6, 3.58, -2.22, 2.12, UP], [-4.05, -3.5, 2.05, 2.7, 0.95]],
    ..NONE
};

/// The doorstep, its two rooms, the counter, the stools and a table.
const FISHERS_BAR: Plan = Plan {
    floors: &[[-1.0, 0.0, 1.06, 1.38, 0.1]],
    blocks: &[
        [-4.11, 4.1, -2.65, 1.15, UP],
        [0.3, 4.0, 1.15, 1.55, 1.1],
        [0.8, 3.0, 1.6, 2.0, 0.75],
        [-3.4, -1.8, 1.65, 2.6, 0.95],
    ],
    posts: (&[(-4.05, 2.75), (-1.5, 2.75), (1.3, 2.75), (3.95, 2.75)], 0.07),
    ..NONE
};

const FISH_SHELTER: Plan = Plan {
    blocks: &[
        [-3.0, -0.25, -1.6, -0.65, 0.95],
        [0.8, 3.55, -1.6, -0.65, 0.95],
        [-4.0, 4.0, 0.6, 1.55, 0.95],
    ],
    posts: (
        &[
            (-4.2, -2.3),
            (-1.4, -2.3),
            (1.4, -2.3),
            (4.2, -2.3),
            (-4.2, 2.3),
            (-1.4, 2.3),
            (1.4, 2.3),
            (4.2, 2.3),
        ],
        0.08,
    ),
    ..NONE
};

/// The drums with the fish on them.
const SMOKEHOUSE: Plan = Plan {
    blocks: &[[-2.2, 2.2, -0.8, 0.15, 1.0]],
    posts: (&[(-2.25, -1.4), (2.25, -1.4), (-2.25, 1.4), (2.25, 1.4)], 0.07),
    ..NONE
};
