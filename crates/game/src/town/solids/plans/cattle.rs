//! What stands at a cattle market and beside a plantation.

use benskin_sim::map::BuildingKind;

use super::{NONE, Plan, UP};

/// The plan of this building, or `None` when it is solid as a whole.
pub(super) fn of(kind: BuildingKind) -> Option<&'static Plan> {
    match kind {
        BuildingKind::ZebuStatue => Some(&ZEBU_STATUE),
        BuildingKind::CattleShed => Some(&CATTLE_SHED),
        BuildingKind::CattleRamp => Some(&CATTLE_RAMP),
        BuildingKind::CocoaDryer => Some(&COCOA_DRYER),
        BuildingKind::BananaShed => Some(&BANANA_SHED),
        _ => None,
    }
}

/// Its oval foot, as three boxes.
const ZEBU_STATUE: Plan = Plan {
    blocks: &[[-2.6, 2.6, -0.8, 0.8, UP], [-2.1, 2.1, -1.4, 1.4, UP], [-1.4, 1.4, -1.9, 1.9, UP]],
    ..NONE
};

/// The rails before the animals with a gap to ride in, the posts of the roof, and two troughs. The
/// rails between the animals stop nobody, because the light copy of the model leaves them out.
const CATTLE_SHED: Plan = Plan {
    blocks: &[
        [-5.98, 0.15, 2.98, 3.25, 1.6],
        [2.75, 5.98, 2.98, 3.25, 1.6],
        [-5.32, -3.38, 1.29, 1.92, 0.7],
        [3.37, 5.31, 1.29, 1.92, 0.7],
    ],
    posts: (&[(-5.8, -3.05), (-2.9, -3.05), (0.0, -3.05), (2.9, -3.05), (5.8, -3.05)], 0.1),
    ..NONE
};

/// The high part of the ramp, and the rails beside the low one.
const CATTLE_RAMP: Plan = Plan {
    blocks: &[
        [-1.01, 2.91, -1.26, 1.26, UP],
        [-2.62, -1.01, -1.26, -1.0, 1.5],
        [-2.62, -1.01, 0.9, 1.2, 1.5],
    ],
    ..NONE
};

/// Its table under the roof, and the posts around it.
const COCOA_DRYER: Plan = Plan { blocks: &[[-4.45, 4.7, -1.4, 1.4, UP]], ..NONE };

/// The wall at the back, two tables, two heaps, the posts of the roof, and the bananas that hang from it.
const BANANA_SHED: Plan = Plan {
    floors: &[],
    blocks: &[
        [-6.33, 6.33, -3.68, -3.34, UP],
        [-5.2, -2.0, -1.87, 0.0, 1.35],
        [-0.9, 2.3, -1.87, 0.0, 1.35],
        [3.3, 5.3, -1.45, -0.55, 1.15],
        [4.11, 5.31, 0.48, 1.37, 0.5],
    ],
    posts: (&[(-6.25, 3.6), (-2.08, 3.6), (2.08, 3.6), (6.25, 3.6)], 0.08),
    over: &[[-6.02, 0.63, 2.37, 2.94, 1.28]],
};
