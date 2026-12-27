//! The port. A bike rides through the gate, under the cranes, along the gallery of the customs and to
//! the tables of the bars.

use benskin_sim::map::BuildingKind;

use super::{NONE, Plan, UP};

/// The plan of this thing of the port, or `None` when it is solid as a whole.
pub(super) fn of(kind: BuildingKind) -> Option<&'static Plan> {
    match kind {
        BuildingKind::PortGate => Some(&GATE),
        BuildingKind::QuayCrane => Some(&QUAY_CRANE),
        BuildingKind::YardCrane => Some(&YARD_CRANE),
        BuildingKind::CustomsHouse => Some(&CUSTOMS),
        BuildingKind::DockerBar => Some(&DOCKER_BAR),
        BuildingKind::BeachTerrace => Some(&BEACH_TERRACE),
        BuildingKind::OpenContainer => Some(&OPEN_CONTAINER),
        BuildingKind::PortGoods => Some(&GOODS),
        BuildingKind::ContainerLifter => Some(&LIFTER),
        _ => None,
    }
}

/// Three islands with their pillars, the booth, the wings of the fence, and the arm of the barrier. It
/// is down on the side of the exit. The other lane is open.
const GATE: Plan = Plan {
    floors: &[
        [-9.2, -6.8, -5.26, 5.21, 0.22],
        [-1.6, 1.6, -5.26, 5.21, 0.22],
        [6.8, 9.2, -5.26, 5.21, 0.22],
    ],
    blocks: &[
        [-13.2, -8.2, -5.3, -4.9, 2.4],
        [8.2, 13.2, -5.3, -4.9, 2.4],
        [-8.5, -7.5, -3.9, -3.05, UP],
        [-8.5, -7.5, 2.95, 3.85, UP],
        [-8.35, -7.65, -4.7, -4.3, 1.2],
        [-8.35, -7.65, 4.15, 4.55, 1.2],
        [-0.5, 0.5, -3.9, -3.05, UP],
        [-0.5, 0.5, 2.95, 3.85, UP],
        [-0.35, 0.35, -4.7, -4.3, 1.2],
        [-0.35, 0.35, 4.15, 4.55, 1.2],
        [7.5, 8.5, -3.9, -3.05, UP],
        [7.5, 8.5, 2.95, 3.85, UP],
        [7.65, 8.35, -4.7, -4.3, 1.2],
        [7.65, 8.35, 4.15, 4.55, 1.2],
        [-1.25, 1.25, -1.3, 1.8, 3.0],
        [-1.25, -0.6, 1.8, 3.0, 1.4],
        [0.6, 1.25, 1.8, 3.0, 1.4],
        [1.2, 8.3, 2.55, 3.0, 1.4],
    ],
    ..NONE
};

/// The two pairs of legs of the high crane, with their wheels.
const QUAY_CRANE: Plan = Plan {
    blocks: &[
        [-9.65, -3.35, -16.5, -15.3, UP],
        [3.35, 9.65, -16.5, -15.3, UP],
        [-9.65, -3.35, -1.5, -0.3, UP],
        [3.35, 9.65, -1.5, -0.3, UP],
    ],
    ..NONE
};

/// The two sides of the crane of the yard. A truck gets through between them.
const YARD_CRANE: Plan = Plan {
    blocks: &[
        [-12.0, -10.8, -5.9, 5.9, 5.0],
        [11.2, 12.4, -5.9, 5.9, 5.0],
        [12.4, 13.2, 3.2, 5.0, 5.0],
    ],
    ..NONE
};

/// The house, its gallery, the open doors, and the flag beside it.
const CUSTOMS: Plan = Plan {
    floors: &[[-9.53, 6.27, -5.7, 5.3, 0.35]],
    blocks: &[
        [-9.2, 5.9, -5.35, 2.75, UP],
        [5.9, 6.35, -1.9, -0.9, UP],
        [-9.0, -5.1, 2.75, 3.55, 2.0],
        [-2.95, -2.45, 2.75, 3.85, 2.8],
        [-0.95, -0.3, 2.75, 3.85, 2.8],
    ],
    posts: (
        &[
            (-8.88, 4.75),
            (-5.98, 4.75),
            (-3.08, 4.75),
            (-0.18, 4.75),
            (2.72, 4.75),
            (5.62, 4.75),
            (7.47, 4.9),
        ],
        0.25,
    ),
    ..NONE
};

/// Three walls, the shelf, the counter with its stools, the ice box, a drum, and two tables. The way
/// behind the counter is open.
const DOCKER_BAR: Plan = Plan {
    floors: &[[-2.5, 3.55, -2.73, 2.73, 0.16]],
    blocks: &[
        [-2.55, 3.55, -2.8, -2.6, UP],
        [-2.55, -2.35, -2.7, -0.2, UP],
        [3.35, 3.55, -2.7, -0.2, UP],
        [-2.4, 3.4, -1.85, -1.5, 2.2],
        [-2.4, 1.05, -0.6, 0.0, 1.6],
        [1.9, 3.55, -0.5, -0.25, UP],
        [2.7, 3.4, -0.3, 0.45, 1.0],
        [-3.6, -2.7, -1.1, -0.6, 1.0],
        [-1.9, -0.7, 1.0, 1.9, 0.9],
        [1.3, 2.5, 0.9, 1.8, 0.9],
        [-1.3, 0.7, 0.1, 0.55, 0.8],
    ],
    posts: (&[(-2.35, 2.5), (0.55, 2.5), (3.45, 2.5)], 0.08),
    ..NONE
};

/// The wall behind the counter, the counter, the ice box, the loudspeakers and five tables with their chairs. The sand is
/// its floor, so a bike gets in under the roof.
const BEACH_TERRACE: Plan = Plan {
    blocks: &[
        [-4.75, 4.75, -5.3, -5.0, 2.3],
        [-3.35, 2.35, -4.05, -3.4, 1.1],
        [-2.58, 1.38, -3.2, -2.82, 0.72],
        [2.66, 3.45, -4.9, -3.9, 1.75],
        [-4.52, -3.88, -4.5, -3.65, 1.55],
        [-3.45, -2.55, -1.6, -0.7, 0.75],
        [-0.35, 0.55, -1.5, -0.6, 0.75],
        [2.75, 3.65, -1.7, -0.8, 0.75],
        [-4.05, -3.15, 2.4, 3.3, 0.75],
        [2.15, 3.05, 2.7, 3.6, 0.75],
        // The chairs around them.
        [-3.35, -2.85, -2.35, -1.85, 0.9],
        [-0.35, 0.15, -2.25, -1.75, 0.9],
        [-4.45, -3.95, -1.20, -0.70, 0.9],
        [-3.15, -2.65, -0.35, 0.15, 0.9],
        [-0.25, 0.25, -0.25, 0.25, 0.9],
        [0.75, 1.25, -1.20, -0.70, 0.9],
        [1.65, 2.15, -1.35, -0.85, 0.9],
        [3.15, 3.65, -0.40, 0.10, 0.9],
        [-4.95, -4.45, 2.75, 3.25, 0.9],
        [-3.75, -3.25, 3.50, 4.00, 0.9],
        [-3.05, -2.65, 3.20, 3.75, 0.9],
        [2.35, 2.75, -1.35, -0.6, 0.9],
        [1.25, 1.75, 2.75, 3.25, 0.9],
        [2.25, 2.75, 3.75, 4.25, 0.9],
    ],
    posts: (
        &[
            (-4.6, 0.29),
            (-1.55, 0.29),
            (1.55, 0.29),
            (4.6, 0.29),
            (-4.6, -5.0),
            (4.6, -5.0),
            (-3.6, 3.79),
            (2.6, 4.04),
        ],
        0.07,
    ),
    ..NONE
};

/// Its walls, up to the sacks inside, and its two open doors.
const OPEN_CONTAINER: Plan = Plan {
    blocks: &[
        [-4.14, 1.6, -1.32, 1.15, UP],
        [1.6, 2.05, -1.32, -1.15, UP],
        [1.6, 2.05, 0.95, 1.15, UP],
        [2.0, 3.2, -1.6, -1.35, UP],
        [2.0, 2.5, 1.05, 1.35, UP],
        [2.4, 3.15, 1.25, 1.6, UP],
    ],
    ..NONE
};

/// Crates, drums, sacks and bales, with narrow ways between them.
const GOODS: Plan = Plan {
    blocks: &[
        [-3.0, -1.3, -1.35, 0.0, UP],
        [-1.2, 0.0, -1.5, -0.25, UP],
        [0.3, 0.95, -1.1, 0.45, UP],
        [-3.0, -1.5, 0.2, 1.6, UP],
        [-1.3, 0.1, 0.3, 1.65, UP],
        [1.2, 2.9, 0.3, 1.0, UP],
        [1.7, 2.6, -0.3, 1.35, UP],
    ],
    ..NONE
};

/// The machine between its large wheels.
const LIFTER: Plan = Plan {
    blocks: &[
        [-2.75, 5.45, -1.35, 1.4, UP],
        [-2.5, -0.4, -2.75, 2.75, 2.0],
        [2.5, 4.4, -2.0, 2.0, 2.0],
    ],
    ..NONE
};
