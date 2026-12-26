//! Where people live.

use super::{Block, NONE, Plan, UP};

const PLANK_FLOOR: &[Block] = &[[-3.67, 3.55, -3.23, 3.23, 0.34]];
pub(super) const HOUSES: [Plan; 5] = [
    Plan {
        floors: &[[-3.65, 3.65, -3.34, 3.66, 0.25]],
        blocks: &[[-3.57, 3.57, -3.26, 2.85, UP]],
        ..NONE
    },
    Plan {
        floors: PLANK_FLOOR,
        blocks: &[
            [-3.62, 3.5, -3.13, 2.0, UP],
            [-3.3, -1.45, 2.0, 2.85, 1.2],
            [3.78, 4.05, 0.44, 1.26, 0.47],
        ],
        ..NONE
    },
    Plan {
        floors: PLANK_FLOOR,
        blocks: &[
            [-3.62, 3.5, -3.12, 2.0, UP],
            [-2.05, -1.3, 2.0, 2.8, 1.2],
            [0.9, 1.75, 2.0, 2.9, 1.2],
            [3.78, 4.05, 0.44, 1.26, 0.47],
        ],
        posts: (&[(-3.45, 3.09), (3.33, 3.09)], 0.08),
        ..NONE
    },
    Plan {
        floors: &[[-3.65, 3.65, -2.79, 2.46, 0.22]],
        blocks: &[[-3.27, 3.27, -2.47, 2.05, UP], [2.11, 2.93, 2.67, 2.91, 0.71]],
        ..NONE
    },
    Plan {
        floors: &[[-3.7, 2.86, -2.83, 2.83, 0.22]],
        blocks: &[[-3.3, 2.43, -2.51, 2.42, UP], [2.67, 3.49, 2.64, 2.88, 0.71]],
        ..NONE
    },
];

/// The wall in front of the yard, with its closed gate.
const GATE_WALL: Block = [-6.35, 6.35, 5.7, 6.1, 2.7];
const VILLA_FLOOR: &[Block] = &[[-5.65, 5.65, -5.75, 3.95, 0.35]];
const VILLA: Block = [-5.6, 5.6, -5.65, 2.45, UP];
const VILLA_PILLARS: (&[(f32, f32)], f32) =
    (&[(-2.2, 3.65), (-0.75, 3.65), (0.75, 3.65), (2.2, 3.65)], 0.18);
/// Its porch lies between low walls.
const HIPPED_HOUSE: Plan = Plan {
    floors: &[[-4.5, 4.5, -5.3, 2.9, 0.5]],
    blocks: &[
        [-4.45, 4.45, -5.27, 0.45, UP],
        [-4.45, -3.75, 0.45, 2.8, UP],
        [3.75, 4.45, 0.45, 2.8, UP],
        [-3.75, -1.05, 2.1, 2.8, UP],
        [1.05, 3.75, 2.1, 2.8, UP],
        GATE_WALL,
    ],
    ..NONE
};
pub(super) const VILLAS: [Plan; 4] = [
    Plan { floors: VILLA_FLOOR, blocks: &[VILLA, GATE_WALL], posts: VILLA_PILLARS, ..NONE },
    HIPPED_HOUSE,
    HIPPED_HOUSE,
    // With the booth of the guard.
    Plan {
        floors: VILLA_FLOOR,
        blocks: &[VILLA, GATE_WALL, [2.42, 4.02, 4.33, 5.95, 2.4]],
        posts: VILLA_PILLARS,
        ..NONE
    },
];

pub(super) const TWO_STOREYS: [Plan; 3] = [
    Plan {
        floors: &[[-4.15, 4.15, -3.85, 4.05, 0.2]],
        blocks: &[[-4.07, 4.07, -3.77, 3.34, UP]],
        posts: (&[(-3.55, 4.24), (1.35, 4.24)], 0.1),
        over: &[[-4.1, 4.1, 3.34, 4.33, 3.0]],
    },
    Plan {
        floors: &[[-3.71, 3.71, -3.88, 4.03, 0.22]],
        blocks: &[[-3.61, 3.61, -3.78, 2.42, UP]],
        posts: (&[(-3.45, 3.75), (-1.72, 3.75), (0.0, 3.75), (1.72, 3.75), (3.45, 3.75)], 0.07),
        over: &[[-3.7, 3.7, 2.42, 3.9, 3.1]],
    },
    // Its balcony goes around the corner.
    Plan {
        floors: &[[-4.65, 4.68, -4.08, 4.24, 0.22]],
        blocks: &[[-4.55, 3.08, -3.98, 2.63, UP]],
        posts: (
            &[
                (-4.39, 3.96),
                (-2.19, 3.96),
                (0.02, 3.96),
                (2.22, 3.96),
                (4.42, 3.96),
                (4.4, 0.23),
                (4.4, -3.78),
            ],
            0.07,
        ),
        over: &[[-4.6, 4.6, 2.63, 4.1, 3.1], [3.08, 4.6, -4.0, 2.63, 3.1]],
    },
];

pub(super) const FLATS: Plan = Plan {
    floors: &[[-6.15, 6.15, -5.11, 4.69, 0.2]],
    blocks: &[[-6.02, 6.02, -5.03, 4.06, UP]],
    over: &[[-6.1, 6.1, 4.06, 5.0, 2.8]],
    ..NONE
};

/// Two homes in a house that nobody finished. The stairs are on the right.
const HALF_FINISHED: Plan = Plan {
    floors: &[[-4.7, 3.9, -3.76, 3.4, 0.3]],
    blocks: &[
        [-4.67, 3.84, -3.7, 2.5, UP],
        [3.84, 5.0, -2.72, 0.95, UP],
        [-4.67, -0.95, 2.5, 3.43, UP],
        [0.55, 3.84, 2.5, 3.43, UP],
    ],
    over: &[[-0.95, 0.55, 2.5, 3.4, 3.0]],
    ..NONE
};
pub(super) const UNFINISHED: [Plan; 3] = [
    // Walls on three sides and half of the front, with room to ride in between the posts.
    Plan {
        floors: &[[-5.0, 5.0, -4.15, 3.85, 0.2]],
        blocks: &[
            [-4.97, 4.97, -4.12, -3.75, UP],
            [-4.97, -4.65, -3.75, 3.82, UP],
            [4.65, 4.97, -3.75, 3.82, UP],
            [-4.65, -1.75, 3.4, 3.6, UP],
            [1.75, 4.65, 3.4, 3.6, UP],
            [-1.77, -1.43, 3.48, 3.82, UP],
            [1.43, 1.77, 3.48, 3.82, UP],
            [-1.77, -1.43, -0.32, 0.02, UP],
            [1.43, 1.77, -0.32, 0.02, UP],
        ],
        over: &[[-5.0, 5.0, -4.15, 3.85, 3.2]],
        ..NONE
    },
    HALF_FINISHED,
    HALF_FINISHED,
];

/// A row of doors, and a tap. The first row has a line of washing, the other one a fence.
pub(super) const ROOMS: [Plan; 2] = [
    Plan {
        floors: &[[-8.3, 8.3, -3.07, 2.53, 0.22]],
        blocks: &[
            [-8.13, 8.13, -2.99, 1.32, UP],
            [2.95, 6.25, 3.17, 3.28, 2.0],
            [7.33, 7.47, 2.73, 3.05, 1.0],
        ],
        ..NONE
    },
    Plan {
        floors: &[[-7.85, 8.75, -3.07, 2.53, 0.22]],
        blocks: &[
            [-7.68, 8.58, -2.99, 1.32, UP],
            [-8.92, -8.8, -1.92, 1.38, 2.0],
            [-7.32, -7.18, 2.73, 3.05, 1.0],
        ],
        ..NONE
    },
];
