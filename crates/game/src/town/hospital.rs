//! What is solid at the hospital and at the lycée, where a bike rides through the gates and stops
//! under the roofs. The places are those of the models in `benskin-assets`.

use avian3d::prelude::Collider;
use benskin_sim::map::BuildingKind;
use bevy::prelude::*;

use super::{FOOT, arena::solid};

type Solid = (Vec3, Quat, Collider);

/// The solid parts of a building that is more than one box.
pub(super) fn solids(kind: BuildingKind) -> Option<Vec<Solid>> {
    Some(match kind {
        BuildingKind::Hospital => main_block(),
        BuildingKind::Emergency => emergency(),
        BuildingKind::HospitalGate => gate(),
        BuildingKind::Walkway => walkway(),
        BuildingKind::LyceeGate => lycee_gate(),
        BuildingKind::FlagMast => flag_mast(),
        _ => return None,
    })
}

/// A round post, as a box: its middle and half its width.
fn post((x, z): (f32, f32), half: f32, top: f32) -> Solid {
    solid((x - half, z - half), (x + half, z + half), top)
}

/// The house with its tower, the steps, and the four posts of the canopy.
fn main_block() -> Vec<Solid> {
    let mut parts = vec![
        solid((-19.6, -10.9), (19.6, 4.7), 16.0),
        solid((-3.9, 0.9), (3.9, 4.7), 20.0),
        solid((-3.6, 4.7), (3.6, 5.6), 0.2),
    ];
    parts.extend([(-4.4, 6.5), (4.4, 6.5), (-4.4, 9.9), (4.4, 9.9)].map(|at| post(at, 0.3, 3.8)));
    parts
}

/// The house, the step in front of it, and the four posts of the wide roof.
fn emergency() -> Vec<Solid> {
    let mut parts =
        vec![solid((-9.5, -8.3), (9.5, 0.7), 4.3), solid((-9.5, 0.7), (9.5, 2.6), 0.25)];
    parts.extend([(-5.3, 2.2), (5.3, 2.2), (-5.3, 7.2), (5.3, 7.2)].map(|at| post(at, 0.4, 3.7)));
    parts
}

/// The walls on both sides, the barrier that is half up, and the house of the guard. People on foot
/// have their own small door.
fn gate() -> Vec<Solid> {
    vec![
        solid((-14.5, -0.3), (-3.75, 0.3), 2.4),
        solid((-3.4, 0.95), (-2.9, 1.55), 1.1),
        solid((3.75, -0.45), (4.65, 0.45), 4.9),
        solid((6.2, -0.3), (6.8, 0.3), 2.9),
        solid((6.8, -1.7), (10.2, 1.7), 3.1),
        solid((10.2, -0.3), (14.5, 0.3), 2.4),
    ]
}

/// The floor, the bench and the four posts of a piece of the covered way.
fn walkway() -> Vec<Solid> {
    let mut parts =
        vec![solid((-3.0, -1.15), (3.0, 1.15), 0.22), solid((-1.6, -0.8), (1.6, -0.45), 0.7)];
    parts.extend(
        [(-2.2, -0.95), (2.2, -0.95), (-2.2, 0.95), (2.2, 0.95)].map(|at| post(at, 0.12, 2.6)),
    );
    parts
}

/// The walls with their pencils, the shut leaf, and the open one that stands towards the street.
fn lycee_gate() -> Vec<Solid> {
    const TOP: f32 = 2.5;
    let turn = Quat::from_rotation_y(-1.25);
    let hinge = Vec3::new(-2.68, 0.0, -1.0);
    let leaf = Collider::cuboid(2.6, TOP + FOOT, 0.1);
    vec![
        solid((-11.3, -1.25), (-2.65, -0.65), TOP),
        solid((2.65, -1.25), (11.3, -0.65), TOP),
        solid((0.0, -1.1), (2.65, -0.9), TOP),
        (hinge + turn * Vec3::X * 1.3 + Vec3::Y * (TOP - FOOT) / 2.0, turn, leaf),
    ]
}

/// The mast on its round step.
fn flag_mast() -> Vec<Solid> {
    vec![post((0.0, 0.0), 1.5, 0.25), post((0.0, 0.0), 0.1, 7.4)]
}

#[cfg(test)]
mod tests {
    use avian3d::collision::collider::contact_query::intersection_test;

    use super::*;

    /// Whether a rider, 1 m wide and 2 m high, meets nothing on the way from `front` to `back` at `x`.
    fn is_free(solids: &[Solid], x: f32, (back, front): (f32, f32)) -> bool {
        let way = Collider::cuboid(1.0, 1.7, front - back);
        let middle = Vec3::new(x, 1.15, back.midpoint(front));
        solids.iter().all(|(at, turn, solid)| {
            !intersection_test(solid, *at, *turn, &way, middle, Quat::IDENTITY).unwrap()
        })
    }

    #[test]
    fn a_rider_passes_both_gates() {
        assert!(is_free(&gate(), 0.0, (-6.0, 6.0)) && is_free(&gate(), 2.5, (-6.0, 6.0)));
        assert!(is_free(&lycee_gate(), -1.0, (-6.0, 6.0)));
        assert!(!is_free(&lycee_gate(), 1.0, (-6.0, 6.0)), "one leaf is shut");
    }

    #[test]
    fn a_rider_stops_under_the_roofs_in_front_of_the_doors() {
        assert!(
            is_free(&main_block(), 0.0, (5.7, 14.0)) && !is_free(&main_block(), 0.0, (0.0, 5.0))
        );
        assert!(is_free(&emergency(), 0.0, (2.7, 12.0)) && !is_free(&emergency(), 0.0, (0.0, 2.0)));
    }
}
