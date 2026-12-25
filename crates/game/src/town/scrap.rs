//! What is solid in a scrapyard, where a bike rides through the gate and into the shed. The places are
//! those of the models in `benskin-assets`.

use avian3d::prelude::Collider;
use benskin_sim::map::BuildingKind;
use bevy::prelude::*;

use super::arena::solid;

/// What is solid of this building, or `None` when it does not belong to a scrapyard or is solid as a whole.
pub(super) fn solids(kind: BuildingKind) -> Option<Vec<(Vec3, Quat, Collider)>> {
    match kind {
        BuildingKind::ScrapGate => Some(gate()),
        BuildingKind::MechanicShed => Some(shed()),
        BuildingKind::WreckHatchback => Some(hatchback()),
        BuildingKind::PartsShop => Some(shop()),
        _ => None,
    }
}

/// The two feet of the gate, with the engines and tyres beside them. Nobody reaches the car above.
fn gate() -> Vec<(Vec3, Quat, Collider)> {
    vec![solid((-4.6, -0.55), (-2.8, 0.55), 4.4), solid((2.8, -0.55), (4.6, 0.55), 4.4)]
}

/// The two posts in front, the walls, the bench and the tyres along the back, the engine on its chain
/// and the drums. The rest is open.
fn shed() -> Vec<(Vec3, Quat, Collider)> {
    vec![
        solid((-4.1, 2.75), (-3.9, 2.95), 3.3),
        solid((3.9, 2.75), (4.1, 2.95), 3.3),
        solid((-4.15, -3.15), (4.15, -2.95), 2.6),
        solid((-4.15, -2.95), (3.5, -2.1), 1.0),
        solid((-4.15, -2.1), (-4.0, -0.2), 2.4),
        solid((-3.1, -0.4), (-1.6, 1.0), 1.6),
        solid((3.4, -1.15), (4.05, 0.9), 0.9),
    ]
}

/// The body of the small wreck. Its open door gives way.
fn hatchback() -> Vec<(Vec3, Quat, Collider)> {
    vec![solid((-1.75, -0.85), (1.75, 0.85), 1.2)]
}

/// The container with its counter, and the posts of the roof in front.
fn shop() -> Vec<(Vec3, Quat, Collider)> {
    let posts = [-2.95, 0.0, 2.95].map(|x| solid((x - 0.08, 1.7), (x + 0.08, 1.9), 2.4));
    [solid((-3.05, -2.3), (3.05, 0.55), 2.8)].into_iter().chain(posts).collect()
}
