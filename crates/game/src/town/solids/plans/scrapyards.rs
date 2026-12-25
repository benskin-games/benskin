//! What stands in the scrapyards. A bike rides through the gate and into the shed.

use benskin_sim::map::BuildingKind;

use super::{NONE, Plan, UP};

/// The plan of this thing, or `None` when it is solid as a whole.
pub(super) fn of(kind: BuildingKind) -> Option<&'static Plan> {
    match kind {
        BuildingKind::ScrapGate => Some(&GATE),
        BuildingKind::MechanicShed => Some(&SHED),
        BuildingKind::WreckHatchback => Some(&HATCHBACK),
        BuildingKind::ScrapHeap => Some(&HEAP),
        BuildingKind::PartsShop => Some(&SHOP),
        _ => None,
    }
}

/// The two feet of the gate, with the engines and tyres beside them. The car above is out of reach.
const GATE: Plan =
    Plan { blocks: &[[-4.6, -2.8, -0.55, 0.55, 4.4], [2.8, 4.6, -0.55, 0.55, 4.4]], ..NONE };

/// The two posts in front, the walls, the tyres and the bench along the back, the engine on its chain
/// and the drums. The rest is open.
const SHED: Plan = Plan {
    blocks: &[
        [-4.1, -3.9, 2.75, 2.95, 3.3],
        [3.9, 4.1, 2.75, 2.95, 3.3],
        [-4.15, 4.15, -3.15, -2.95, 2.6],
        [-4.15, -2.7, -2.95, -2.1, 1.0],
        [-0.2, 3.35, -2.95, -2.1, 1.1],
        [0.4, 1.4, -2.95, -2.1, 1.6],
        [-4.15, -4.0, -2.95, -0.2, 2.4],
        [-2.8, -1.6, -0.4, 0.6, 1.6],
        [-3.1, -2.0, 0.3, 1.0, 1.6],
        [3.4, 4.05, -1.15, 0.9, 0.9],
    ],
    ..NONE
};

/// The body of the small wreck, and its open door.
const HATCHBACK: Plan =
    Plan { blocks: &[[-1.75, 1.75, -0.85, 0.85, 1.2], [-0.6, 0.25, -1.6, -0.85, 1.05]], ..NONE };

/// The heap is round, so its corners are free.
const HEAP: Plan =
    Plan { blocks: &[[-1.3, 1.3, -1.15, 0.95, 1.0], [-1.6, 1.8, -0.6, 0.6, 1.0]], ..NONE };

/// The container: its shelf, its walls, the counter, what leans on it, and the posts of the roof in
/// front. A driver on foot goes in by the door beside the counter.
const SHOP: Plan = Plan {
    blocks: &[
        [-3.05, 3.05, -2.3, -1.7, UP],
        [-3.05, -2.85, -1.7, 0.0, UP],
        [2.8, 3.05, -1.7, 0.0, UP],
        [-3.05, 0.7, -0.05, 0.55, 1.15],
        [-3.05, -2.2, -0.05, 0.3, UP],
        [1.45, 3.05, -0.05, 0.25, UP],
        [-2.9, -2.3, 0.55, 1.0, 0.7],
        [2.3, 3.05, 0.25, 1.0, 0.75],
    ],
    posts: (&[(-2.95, 1.8), (0.0, 1.8), (2.95, 1.8)], 0.08),
    ..NONE
};
