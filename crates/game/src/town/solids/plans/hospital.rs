//! What is solid at the hospital and at the lycée, where a bike rides through the gates and under the
//! roofs.

use benskin_sim::map::BuildingKind;

use super::super::{Block, Plan, UP};
use super::NONE;

pub(super) fn of(kind: BuildingKind) -> Option<&'static Plan> {
    Some(match kind {
        BuildingKind::Hospital => &HOSPITAL,
        BuildingKind::Emergency => &EMERGENCY,
        BuildingKind::Ward => &WARD,
        BuildingKind::Pharmacy => &PHARMACY,
        BuildingKind::Lycee => &LYCEE,
        BuildingKind::Classrooms => &CLASSROOMS,
        BuildingKind::HospitalGate => &HOSPITAL_GATE,
        BuildingKind::Walkway => &WALKWAY,
        BuildingKind::LyceeGate => &LYCEE_GATE,
        BuildingKind::FlagMast => &FLAG_MAST,
        _ => return None,
    })
}

/// The house with its tower, the hedges in their boxes, the step, the rails beside the ramps, and the
/// four posts of the canopy.
const HOSPITAL: Plan = Plan {
    floors: &[[-3.6, 3.6, 4.7, 5.5, 0.16]],
    blocks: &[
        [-19.6, 19.6, -10.9, 4.4, 16.0],
        [-3.9, 3.9, 0.9, 4.8, 20.0],
        [-16.0, -6.25, 4.7, 5.55, 1.1],
        [6.2, 15.95, 4.7, 5.55, 1.1],
        [-5.48, -5.38, 4.4, 9.0, 1.4],
        [5.38, 5.48, 4.4, 9.0, 1.4],
        [-4.7, -4.1, 6.2, 6.8, 3.8],
        [4.1, 4.7, 6.2, 6.8, 3.8],
        [-4.7, -4.1, 9.6, 10.2, 3.8],
        [4.1, 4.7, 9.6, 10.2, 3.8],
    ],
    ..NONE
};
/// The ramps beside the steps of the hospital: from the left to the right, how far they are out at
/// their top and at their foot, and how high they go.
pub(in crate::town::solids) const RAMPS: [Block; 2] =
    [[-5.4, -3.75, 4.4, 9.4, 0.6], [3.75, 5.4, 4.4, 9.4, 0.6]];

/// The house, the step in front of it with its benches, the signs, and the four posts of the wide
/// roof.
const EMERGENCY: Plan = Plan {
    floors: &[[-9.5, 9.5, 0.7, 2.6, 0.25]],
    blocks: &[
        [-9.1, 9.1, -8.1, 0.7, 4.3],
        [-8.1, -5.1, 1.05, 1.6, 0.75],
        [5.1, 8.1, 1.05, 1.6, 0.75],
        [-5.55, -5.05, 1.95, 2.45, 3.7],
        [5.05, 5.55, 1.95, 2.45, 3.7],
        [-5.55, -5.05, 6.95, 7.45, 3.7],
        [5.05, 5.55, 6.95, 7.45, 3.7],
    ],
    posts: (&[(-7.65, 3.6), (-6.9, 3.6), (7.3, 3.6), (8.0, 3.6)], 0.13),
    ..NONE
};

/// The house, its gallery between the low walls, with benches, and the pipe for the rain.
const WARD: Plan = Plan {
    floors: &[[-11.4, 11.4, -5.8, 5.45, 0.45]],
    blocks: &[
        [-11.05, 10.95, -5.35, 3.2, UP],
        [-10.5, -8.4, 3.2, 3.65, 0.9],
        [-4.2, -2.1, 3.2, 3.65, 0.9],
        [8.4, 10.5, 3.2, 3.65, 0.9],
        [-11.1, -7.7, 4.95, 5.25, 1.35],
        [-4.9, -1.4, 4.95, 5.25, 1.35],
        [1.4, 4.9, 4.95, 5.25, 1.35],
        [7.65, 11.0, 4.95, 5.25, 1.35],
        [-11.4, -11.2, 5.35, 5.7, UP],
    ],
    ..NONE
};

/// The house, and the bench under its roof.
const PHARMACY: Plan = Plan {
    floors: &[[-4.9, 4.9, -5.0, 4.65, 0.3]],
    blocks: &[[-4.7, 4.65, -4.75, 3.15, UP], [-3.65, -1.4, 3.65, 4.2, 0.76]],
    ..NONE
};

/// The house, its gallery with benches and two open doors, the stairs at its end, and the pipe for
/// the rain.
const LYCEE: Plan = Plan {
    floors: &[[-20.0, 20.4, -6.1, 5.75, 0.45]],
    blocks: &[
        [-19.55, 16.6, -5.5, 3.25, UP],
        [-11.6, -9.4, 3.4, 4.0, 0.95],
        [1.9, 4.1, 3.4, 4.0, 0.95],
        [-12.25, -11.8, 3.25, 4.2, 2.4],
        [9.3, 9.75, 3.25, 4.2, 2.4],
        [16.95, 18.35, 0.6, 3.8, 2.0],
        [-19.85, -19.6, 5.3, 5.75, UP],
    ],
    posts: (
        &[
            (-19.35, 5.1),
            (-15.85, 5.1),
            (-12.25, 5.1),
            (-8.7, 5.1),
            (-5.05, 5.1),
            (-1.5, 5.1),
            (2.1, 5.1),
            (5.7, 5.1),
            (9.3, 5.1),
            (12.9, 5.1),
            (16.35, 5.1),
            (16.95, 5.1),
            (19.8, 5.1),
            (16.95, -1.75),
            (19.8, -1.75),
        ],
        0.2,
    ),
    over: &[[16.9, 19.9, -1.8, 0.6, 2.0], [18.45, 19.9, 0.6, 5.2, 3.0]],
};

/// The house, and its gallery with benches and an open door.
const CLASSROOMS: Plan = Plan {
    floors: &[[-13.1, 13.0, -4.85, 4.8, 0.3]],
    blocks: &[
        [-12.7, 12.65, -4.5, 2.85, UP],
        [-5.65, -4.3, 3.0, 3.75, 1.0],
        [2.75, 4.1, 3.0, 3.75, 1.0],
        [-4.05, -3.6, 2.85, 3.75, 2.2],
    ],
    posts: (
        &[
            (-12.7, 4.45),
            (-9.1, 4.45),
            (-5.45, 4.45),
            (-1.8, 4.45),
            (1.8, 4.45),
            (5.45, 4.45),
            (9.1, 4.45),
            (12.7, 4.45),
        ],
        0.18,
    ),
    ..NONE
};

/// The walls on both sides, the barrier that is half up, and the house of the guard. People on foot
/// have their own small door, which is open.
const HOSPITAL_GATE: Plan = Plan {
    blocks: &[
        [-14.5, -3.75, -0.3, 0.3, 2.4],
        [-4.2, -2.3, 1.45, 1.6, 1.3],
        [-3.4, -2.9, 0.95, 1.55, 1.1],
        [3.75, 4.65, -0.45, 0.45, 4.9],
        [4.7, 5.3, -1.35, 0.0, 2.2],
        [6.2, 6.8, -0.3, 0.3, 2.9],
        [6.8, 10.2, -1.7, 1.7, 3.1],
        [10.2, 14.5, -0.3, 0.3, 2.4],
    ],
    ..NONE
};

/// The floor, the bench and the four posts of a piece of the covered way.
const WALKWAY: Plan = Plan {
    floors: &[[-3.0, 3.0, -1.15, 1.15, 0.22]],
    blocks: &[[-1.6, 1.6, -0.8, -0.45, 0.7]],
    posts: (&[(-2.2, -0.95), (2.2, -0.95), (-2.2, 0.95), (2.2, 0.95)], 0.12),
    ..NONE
};

/// The walls with their pencils, and the shut leaf. The open one stands across, see `solids.rs`.
const LYCEE_GATE: Plan = Plan {
    blocks: &[
        [-11.3, -2.65, -1.25, -0.65, 2.5],
        [2.65, 11.3, -1.25, -0.65, 2.5],
        [0.0, 2.65, -1.1, -0.9, 2.5],
    ],
    ..NONE
};

/// The mast on its round step.
const FLAG_MAST: Plan = Plan {
    floors: &[[-1.5, 1.5, -1.5, 1.5, 0.25]],
    blocks: &[[-0.1, 0.1, -0.1, 0.1, 7.4]],
    ..NONE
};
