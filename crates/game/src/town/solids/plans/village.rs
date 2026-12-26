//! The houses of the forest village. Their eaves hang lower than the head of a rider.

use benskin_sim::map::BuildingKind;

use super::{NONE, Plan, UP};

/// The plan of this house, or `None` for a building of another kind.
pub(super) fn of(kind: BuildingKind, variant: u8) -> Option<&'static Plan> {
    match kind {
        BuildingKind::EarthHouse => HOUSES.get(usize::from(variant) % HOUSES.len()),
        BuildingKind::OpenHut => Some(&HUT),
        _ => None,
    }
}

const HOUSES: [Plan; 2] = [
    Plan {
        floors: &[[-3.67, 3.67, -2.68, 2.68, 0.19]],
        blocks: &[[-3.27, 3.27, -2.27, 2.27, UP]],
        ..NONE
    },
    Plan {
        floors: &[[-3.87, 3.87, -2.48, 2.48, 0.22]],
        blocks: &[[-3.47, 3.47, -2.07, 2.07, UP]],
        posts: (&[(-3.35, 2.59), (-1.11, 2.59), (1.13, 2.59), (3.35, 2.59)], 0.07),
        over: &[[-3.76, 3.76, 2.07, 2.72, 1.5], [-3.76, 3.76, -2.72, -2.07, 1.5]],
        ..NONE
    },
];

/// A rider gets in under the two gables. The benches and the logs of the fire lie on the ground.
const HUT: Plan = Plan {
    blocks: &[
        [-2.7, 2.7, 1.61, 1.88, 0.65],
        [-2.7, 2.7, -1.89, -1.62, 0.65],
        [-0.83, 0.94, -0.64, 1.0, 0.23],
    ],
    posts: (
        &[
            (-3.1, 2.1),
            (-1.03, 2.1),
            (1.04, 2.1),
            (3.1, 2.1),
            (-3.1, -2.1),
            (-1.03, -2.1),
            (1.04, -2.1),
            (3.1, -2.1),
        ],
        0.07,
    ),
    over: &[[-3.65, 3.65, 2.1, 2.87, 1.48], [-3.65, 3.65, -2.87, -2.1, 1.48]],
    ..NONE
};
