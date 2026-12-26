//! What is solid at the quarry, measured on the models at the height of a rider.

use benskin_sim::map::BuildingKind;

use super::{NONE, Plan, UP};

/// The plan of a rock wall or a machine.
pub(super) fn of(kind: BuildingKind) -> Option<&'static Plan> {
    match kind {
        BuildingKind::QuarryFace => Some(&FACE),
        BuildingKind::QuarryCorner => Some(&CORNER),
        BuildingKind::StoneCrusher => Some(&CRUSHER),
        BuildingKind::StoneScreen => Some(&SCREEN),
        BuildingKind::Conveyor => Some(&CONVEYOR),
        BuildingKind::Weighbridge => Some(&WEIGHBRIDGE),
        BuildingKind::StoneBreakers => Some(&BREAKERS),
        BuildingKind::GravelHeap => Some(&GRAVEL),
        BuildingKind::SandHeap => Some(&SAND),
        BuildingKind::Boulders => Some(&BOULDERS),
        BuildingKind::Digger => Some(&DIGGER),
        BuildingKind::WheelLoader => Some(&LOADER),
        _ => None,
    }
}

/// A straight piece of the wall.
const FACE: Plan = Plan {
    blocks: &[
        [-15.7, 14.8, -9.7, 7.6, UP],
        [-0.7, 15.8, -8.8, 8.1, UP],
        [-11.9, -7.0, -10.0, 9.5, UP],
        [6.4, 11.3, -10.3, 9.6, UP],
        [-0.7, 4.4, -10.0, 9.4, UP],
        [-5.3, 1.6, -10.4, 7.3, UP],
        [-0.6, 12.7, -10.0, 8.7, UP],
        [-12.4, -5.5, -10.1, 8.6, UP],
        [8.7, 10.6, -4.1, 10.2, UP],
        [1.8, 3.1, -9.9, 10.0, UP],
        [-11.3, -8.1, 3.4, 9.8, UP],
    ],
    ..NONE
};
/// The end of the pit. The ground inside its bend stays free.
const CORNER: Plan = Plan {
    blocks: &[
        [-3.7, 2.6, -11.5, 4.4, UP],
        [8.4, 24.5, 1.2, 7.7, UP],
        [-22.2, -9.1, -2.1, 9.0, UP],
        [-8.9, 9.2, -10.7, 2.6, UP],
        [-25.1, -20.3, 2.2, 7.5, UP],
        [-12.4, 13.1, -9.4, 2.5, UP],
        [13.4, 17.1, -7.4, 10.9, UP],
        [-17.1, -13.0, -6.9, 11.0, UP],
        [8.4, 23.1, -1.3, 8.4, UP],
        [24.3, 25.6, 3.1, 6.9, UP],
        [-14.3, 15.2, -8.5, -1.4, UP],
        [-20.2, 20.7, -4.2, 2.3, UP],
        [-18.7, 19.2, -5.7, 1.8, UP],
        [-23.9, -9.0, 0.1, 8.2, UP],
        [-6.6, 6.3, -11.4, 2.5, UP],
        [12.4, 21.3, -3.5, 9.2, UP],
        [9.6, 11.1, -10.1, 9.7, UP],
        [-25.3, -7.3, 6.0, 7.3, UP],
        [-21.2, -6.3, -3.3, 4.4, UP],
        [5.4, 18.3, -6.5, 3.2, UP],
        [-19.7, -12.8, -4.9, 10.0, UP],
        [-12.0, -9.9, -9.6, 9.8, UP],
        [-15.8, -4.4, -7.7, 3.5, UP],
        [13.0, 19.5, -5.4, 9.9, UP],
        [-25.7, -11.8, 4.1, 6.6, UP],
        [-0.0, 2.1, -2.7, 5.2, UP],
        [7.7, 24.2, 5.3, 7.8, UP],
        [-23.5, 23.8, -0.2, 2.3, UP],
        [8.1, 22.2, -2.2, 3.5, UP],
        [-14.9, -13.1, 1.9, 11.5, UP],
        [-10.5, -7.6, -10.2, 4.9, UP],
        [-22.9, -9.2, -1.3, 8.4, UP],
        [13.6, 15.3, 6.2, 11.4, UP],
        [-15.8, -8.3, 5.8, 8.3, UP],
        [7.1, 25.2, 2.1, 3.8, UP],
        [-24.6, -9.1, 1.4, 7.7, UP],
        [-17.8, -13.3, -6.2, 10.7, UP],
        [-21.4, -12.9, -2.8, 9.3, UP],
    ],
    ..NONE
};
/// The hopper, its jaws, and the legs of the belt and of the cabin. Its ramp is in `town/quarry.rs`.
const CRUSHER: Plan = Plan {
    blocks: &[
        [-6.1, -1.9, 1.2, 8.7, UP],
        [-7.7, -0.8, 1.2, 5.7, UP],
        [3.7, 3.9, 6.1, 8.3, UP],
        [-0.4, -0.1, 6.3, 8.1, UP],
        [-6.4, -1.4, 7.4, 8.7, UP],
        [-0.1, 0.2, 11.7, 12.0, UP],
        [1.7, 2.0, 11.7, 12.0, UP],
        [-0.1, 0.2, 10.2, 10.5, UP],
        [1.7, 2.0, 10.2, 10.5, UP],
    ],
    ..NONE
};
/// The feet of the tower, and its heaps of gravel and of sand.
const SCREEN: Plan = Plan {
    blocks: &[
        [-7.8, -2.6, 2.6, 7.9, 1.6],
        [1.9, 8.2, -7.4, -2.4, 1.6],
        [3.1, 7.2, -8.2, -1.7, 1.6],
        [-6.5, -3.9, 1.3, 8.5, 1.6],
        [-8.5, -2.2, 3.7, 6.8, 1.6],
        [-7.3, -3.2, -3.6, -3.2, UP],
        [-7.3, -3.2, -6.8, -6.4, UP],
        [1.4, 8.5, -6.3, -3.8, 1.6],
        [-6.7, -6.1, -2.6, -2.4, UP],
    ],
    ..NONE
};
/// The heap, the low end of the belt, and its two wheels.
const CONVEYOR: Plan = Plan {
    blocks: &[
        [2.8, 9.7, -3.6, 3.4, 1.6],
        [-11.1, -6.7, -0.9, 0.7, UP],
        [2.1, 10.7, -1.9, 2.3, 1.6],
        [4.2, 8.5, -4.6, 4.1, 1.6],
        [-2.4, -1.4, -2.3, 2.1, 1.6],
        [-3.2, -1.2, -1.8, -0.9, 1.6],
        [-3.2, -1.2, 0.7, 1.6, 1.7],
        [3.1, 9.2, -4.2, 3.1, 1.6],
        [5.5, 7.2, 0.9, 4.5, 1.6],
        [2.1, 10.2, -2.7, 2.4, 1.6],
    ],
    ..NONE
};
/// The hut, the board, the barrier, and the rails of the scales.
const WEIGHBRIDGE: Plan = Plan {
    blocks: &[
        [-2.1, 2.4, -3.7, 0.2, UP],
        [-5.9, 6.1, 3.3, 3.6, 1.6],
        [-7.6, -7.1, -1.5, 4.0, 1.6],
        [-6.0, 6.1, -0.4, 0.2, 1.6],
        [-6.7, -6.5, -1.7, -1.5, UP],
        [-4.0, -3.8, -1.7, -1.5, UP],
    ],
    ..NONE
};
/// The posts of the two roofs, and what lies in front of them.
const BREAKERS: Plan = Plan {
    blocks: &[
        [3.9, 5.8, -3.3, -1.6, 1.6],
        [-0.1, 1.2, 1.9, 3.2, 1.6],
        [-6.4, -5.1, 2.0, 3.2, 1.6],
        [-3.1, -2.0, 2.4, 3.1, 1.6],
        [3.1, 4.2, 2.1, 2.8, 1.6],
        [6.6, 6.9, -2.2, -1.9, 1.6],
        [-5.7, -5.4, -1.5, -1.3, UP],
        [2.1, 2.3, -1.8, -1.6, 1.8],
        [1.8, 2.0, 0.3, 0.5, UP],
        [-0.8, -0.6, -0.1, 0.1, UP],
        [4.7, 4.9, -1.1, -0.8, 1.6],
        [-0.6, -0.4, -2.2, -2.0, 1.8],
        [-5.4, -5.2, 0.7, 0.8, UP],
        [-2.7, -2.5, -1.8, -1.6, UP],
        [-2.4, -2.2, 0.3, 0.5, UP],
    ],
    ..NONE
};
/// Three loads beside each other.
const GRAVEL: Plan = Plan {
    blocks: &[
        [-4.6, 5.5, -1.1, 2.6, 2.4],
        [-2.8, 2.1, -3.2, 2.7, 2.4],
        [-5.8, 1.1, 0.3, 3.2, 2.4],
        [2.6, 5.9, -0.5, 2.8, 2.4],
        [-3.7, 2.8, -2.1, 2.6, 2.4],
    ],
    ..NONE
};
/// The same of sand.
const SAND: Plan = Plan {
    blocks: &[
        [-4.7, 5.5, -1.1, 2.7, 2.4],
        [-3.0, 2.0, -3.2, 2.8, 2.4],
        [-5.9, 1.3, 0.4, 3.2, 2.4],
        [-3.9, 2.8, -2.2, 1.0, 2.4],
        [3.7, 6.1, 0.1, 2.2, 2.4],
    ],
    ..NONE
};
/// Blocks that fell off the wall.
const BOULDERS: Plan = Plan {
    blocks: &[
        [-2.6, 1.9, -1.3, 1.1, 1.6],
        [-0.8, 3.3, -0.5, 1.0, 1.6],
        [-1.2, 0.7, -1.3, 1.9, 1.9],
    ],
    ..NONE
};
/// Its house on the tracks, and its bucket. A bike rides below the arm.
const DIGGER: Plan =
    Plan { blocks: &[[0.4, 4.85, -1.4, 1.45, UP], [-4.7, -3.4, -0.6, 0.7, UP]], ..NONE };
/// The wheel loader with its shovel.
const LOADER: Plan = Plan { blocks: &[[-3.8, 4.05, -1.3, 1.4, UP]], ..NONE };
