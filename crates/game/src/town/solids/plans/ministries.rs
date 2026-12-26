//! The ministries. The gate of an office stands open, so a rider gets into its yard, and between the
//! pillars around the house.

use benskin_sim::map::BuildingKind;

use super::{Block, NONE, Plan, UP};

/// The plan of this ministry, or `None` when it is solid as a whole.
pub(super) fn of(kind: BuildingKind, variant: u8) -> Option<&'static Plan> {
    let one_of = |plans: &'static [Plan; 2]| plans.get(usize::from(variant) % plans.len());
    match kind {
        BuildingKind::MinistryTower => Some(&TOWER),
        BuildingKind::MinistrySlab => one_of(&SLABS),
        BuildingKind::MinistryOffice => one_of(&OFFICES),
        _ => None,
    }
}

/// The house, its blades of concrete on all four sides, the pillars at its corners, and what stands
/// on both sides of its door.
const TOWER: Plan = Plan {
    blocks: &[
        [-8.95, 8.8, -7.6, 7.6, UP],
        [-9.85, -8.7, -7.95, -6.85, UP],
        [-9.85, -8.7, 6.85, 7.95, UP],
        [8.75, 9.87, -7.95, -6.85, UP],
        [8.75, 9.87, 6.85, 7.95, UP],
        [-5.6, -4.65, -10.45, 10.45, UP],
        [-2.1, -1.15, -10.45, 10.45, UP],
        [1.4, 2.35, -10.45, 10.45, UP],
        [4.4, 5.85, -10.45, 10.45, UP],
        [-11.33, 11.37, -3.75, -2.75, UP],
        [-11.33, 11.37, -0.75, 0.8, UP],
        [-11.33, 11.37, 2.8, 3.8, UP],
        [-5.6, -3.15, 8.25, 9.25, 1.5],
        [3.3, 5.4, 8.25, 9.25, 1.5],
    ],
    ..NONE
};

const SLABS: [Plan; 2] = [
    // The body, the stairs under their roof, a flower bed, and the poles of three flags.
    Plan {
        blocks: &[
            [-17.55, 17.6, -9.65, 4.0, UP],
            [-5.75, 5.65, 4.0, 10.7, UP],
            [-12.7, -10.4, 4.0, 4.7, 1.2],
        ],
        posts: (&[(7.5, 6.78), (10.8, 6.78), (14.1, 6.78)], 0.1),
        ..NONE
    },
    // Its two ends, the body behind the pillars, the roof over the door, and the flower beds.
    Plan {
        blocks: &[
            [-18.85, -14.6, -6.85, 7.6, UP],
            [14.4, 18.9, -6.85, 7.6, UP],
            [-14.6, 14.4, -5.15, 4.45, UP],
            [-9.85, -6.5, 6.45, 7.3, 1.2],
            [6.55, 9.9, 6.45, 7.3, 1.2],
            [-13.05, -11.0, 6.75, 7.4, 1.2],
            [12.15, 14.2, 6.75, 7.4, 1.2],
            [-5.35, -4.05, 7.85, 9.55, UP],
            [-4.75, -4.0, 9.35, 10.1, UP],
            [3.75, 5.3, 7.95, 9.3, UP],
            [4.05, 4.8, 9.3, 10.1, UP],
            [7.38, 7.58, 9.67, 9.87, UP],
            [10.68, 10.88, 9.67, 9.87, UP],
            [14.0, 14.25, 9.67, 9.87, UP],
        ],
        posts: (
            &[
                (-13.62, 5.07),
                (-9.72, 5.07),
                (-5.82, 5.07),
                (-1.92, 5.07),
                (1.98, 5.07),
                (5.88, 5.07),
                (9.68, 5.07),
                (13.58, 5.07),
            ],
            0.4,
        ),
        ..NONE
    },
];

/// The pillars before and behind the first office: each is as deep as two posts.
const PILLARS: [(f32, f32); 40] = {
    let mut posts = [(0.0, 0.0); 40];
    let (mut one, mut x) = (0, -12.44);
    while one < 40 {
        posts[one] = (x, 2.96);
        posts[one + 1] = (x, 4.06);
        posts[one + 2] = (x, -9.34);
        posts[one + 3] = (x, -10.44);
        one += 4;
        x += 2.756;
    }
    posts
};

/// The railings on both sides of the gate and the bushes behind them, its two open leaves, and the
/// booth of the guard.
const fn yard(railings: f32) -> [Block; 7] {
    let (back, front) = (railings - 0.3, railings + 0.3);
    [
        [-13.35, -1.95, back, front, 2.4],
        [1.95, 13.35, back, front, 2.4],
        [-12.4, -4.1, railings - 1.7, back, 1.4],
        [5.3, 12.4, railings - 1.7, back, 1.4],
        [-2.65, -2.05, railings - 2.1, back, 2.4],
        [1.95, 2.3, railings - 2.1, back, 2.4],
        [2.95, 5.3, railings - 2.45, back, 2.4],
    ]
}

const OFFICES: [Plan; 2] = [
    Plan {
        blocks: &{
            let [a, b, c, d, e, f, g] = yard(10.26);
            [
                a,
                b,
                c,
                d,
                e,
                f,
                g,
                [-11.65, 11.65, -8.25, 1.7, UP],
                // What hangs on the walls, and what stands beside the door.
                [-12.95, -12.3, 1.05, 1.5, 2.4],
                [12.35, 13.0, -7.95, -7.5, 2.4],
                [-4.4, -2.7, 2.9, 4.1, 1.5],
                [2.5, 4.4, 2.9, 4.1, 1.5],
                [-2.15, -1.7, 4.55, 4.97, 1.5],
                [1.65, 2.07, 4.55, 4.97, 1.5],
            ]
        },
        posts: (&PILLARS, 0.3),
        ..NONE
    },
    // The house, and the porch before its door.
    Plan {
        blocks: &{
            let [a, b, c, d, e, f, g] = yard(9.96);
            [a, b, c, d, e, f, g, [-13.05, 13.07, -10.65, 3.55, UP], [-3.1, 3.3, 3.55, 4.25, UP]]
        },
        ..NONE
    },
];
