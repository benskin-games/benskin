//! The houses, the mast and the market of the hill. Clients climb the stairs of the houses, and a rider
//! goes around them.

use benskin_sim::map::BuildingKind;

use super::{NONE, Plan, UP};

/// The plan of this building, or `None` when it is solid as a whole.
pub(super) fn of(kind: BuildingKind, variant: u8) -> Option<&'static Plan> {
    match kind {
        BuildingKind::HillHouse => HOUSES.get(usize::from(variant) % HOUSES.len()),
        BuildingKind::HillMast => Some(&MAST),
        BuildingKind::HillShed => Some(&SHED),
        _ => None,
    }
}

/// The base of stones, and the stairs up to it.
const HOUSES: [Plan; 3] = [
    Plan { blocks: &[[-4.0, 4.0, -3.6, 2.7, UP], [-2.8, -0.4, 2.7, 3.6, 1.15]], ..NONE },
    Plan {
        blocks: &[
            [-3.8, 3.8, -2.95, 2.6, UP],
            [-3.8, -0.5, 2.6, 3.2, UP],
            [0.5, 3.8, 2.6, 3.2, UP],
        ],
        ..NONE
    },
    Plan { blocks: &[[-3.75, 3.75, -3.35, 2.65, UP], [0.8, 3.9, 2.65, 3.6, 2.1]], ..NONE },
];

/// The wall of its yard, and the gate.
const MAST: Plan =
    Plan { blocks: &[[-4.7, 4.7, -4.55, 3.75, 2.6], [-1.4, 1.4, 3.75, 4.0, 2.6]], ..NONE };

/// The floor, the six tables, what stands between them, and the posts of the roof.
const SHED: Plan = Plan {
    floors: &[[-4.7, 4.7, -2.9, 2.9, 0.15]],
    blocks: &[
        [-4.2, -1.6, -2.2, -1.2, 1.2],
        [-1.2, 1.2, -2.2, -1.2, 1.2],
        [1.6, 4.2, -2.2, -1.2, 1.2],
        [-4.2, -1.6, 1.0, 2.2, 1.2],
        [-1.2, 1.2, 1.0, 2.2, 1.2],
        [1.6, 4.2, 1.0, 2.2, 1.2],
        [-3.7, -2.9, -0.4, 0.3, 1.0],
        [0.4, 1.2, -0.6, 0.1, 1.0],
        [2.9, 3.9, -0.4, 0.3, 1.0],
    ],
    posts: (
        &[
            (-4.2, -2.5),
            (-1.4, -2.5),
            (1.4, -2.5),
            (4.2, -2.5),
            (-4.2, 2.5),
            (-1.4, 2.5),
            (1.4, 2.5),
            (4.2, 2.5),
        ],
        0.08,
    ),
    ..NONE
};
