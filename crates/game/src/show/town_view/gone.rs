//! What a bike broke also leaves the far looks. Without this, a flat copy of a table would stay
//! where the table stood, because the far looks are always there.

use std::collections::HashMap;

use benskin_sim::{fallen_pole::Fall, map::Lot};
use bevy::{
    mesh::{Indices, VertexAttributeValues},
    prelude::*,
};

use super::FarTown;
use crate::{fallen_poles::FallenPoles, town::Things};

/// How far a parasol reaches over the edge of its lot, in metres.
const OVER_THE_EDGE: f32 = 0.4;
/// Half the length of the beam of a pole, in metres, and a little more.
const HALF_BEAM: f32 = 0.95;

/// The corners of each far mesh as they were before anything broke.
#[derive(Default)]
pub(super) struct Before(HashMap<AssetId<Mesh>, Vec<u32>>);

/// Runs its work only when something broke, when the traders put things back, or when a far mesh is
/// new.
pub(super) fn hide_the_broken(
    things: Option<Res<Things>>,
    poles: Option<Res<FallenPoles>>,
    far: Query<(&Mesh3d, &Transform), With<FarTown>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut before: Local<Before>,
    new: Query<(), Added<FarTown>>,
    mut known: Local<usize>,
) {
    let Some(things) = things else { return };
    let down = || poles.iter().flat_map(|poles| &poles.0).map(|it| stood(&it.fall));
    let now = things.broken().count() + down().count();
    if *known == now && new.is_empty() {
        return;
    }
    *known = now;
    before.0.retain(|id, _| meshes.contains(*id));
    let lots: Vec<Lot> =
        things.broken().map(|lot| lot.grown(OVER_THE_EDGE)).chain(down()).collect();
    for (mesh, place) in &far {
        let Some(old) = meshes.get(&mesh.0) else { continue };
        let Some(order) = order_of(old) else { continue };
        let whole = before.0.entry(mesh.id()).or_insert_with(|| order.clone());
        let left = without(old, whole, place.translation, &lots);
        // Most parts of the map have nothing broken, and must not go to the graphics chip again.
        if left != order
            && let Some(mut mesh) = meshes.get_mut(&mesh.0)
        {
            mesh.insert_indices(Indices::U32(left));
        }
    }
}

/// The ground under the whole pole as it stood, with the beam that carries its cables.
fn stood(fall: &Fall) -> Lot {
    Lot::around(fall.foot, (HALF_BEAM, HALF_BEAM), (1.0, 0.0))
}

fn order_of(mesh: &Mesh) -> Option<Vec<u32>> {
    Some(mesh.indices()?.iter().map(|corner| corner as u32).collect())
}

/// The triangles of a mesh that do not stand on these lots.
fn without(mesh: &Mesh, order: &[u32], origin: Vec3, lots: &[Lot]) -> Vec<u32> {
    let Some(VertexAttributeValues::Float32x3(corners)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return order.to_vec();
    };
    let is_on = |lot: &Lot, corner: &u32| {
        let [x, _, z] = corners[*corner as usize];
        lot.contains(x + origin.x, z + origin.z)
    };
    let stays =
        |triangle: &&[u32]| !lots.iter().any(|lot| triangle.iter().all(|it| is_on(lot, it)));
    order.chunks_exact(3).filter(stays).flatten().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_stands_on_a_lot_leaves_the_mesh() {
        let boxed =
            |x: f32| Mesh::from(Cuboid::new(2.0, 1.0, 1.0)).translated_by(Vec3::new(x, 0.5, 0.0));
        let mut both = boxed(0.0);
        both.merge(&boxed(10.0)).unwrap();
        let order = order_of(&both).unwrap();
        let origin = Vec3::new(100.0, 0.0, 50.0);
        let lot = |x: f32| Lot::around((x, 50.0), (1.2, 0.7), (1.0, 0.0));
        assert_eq!(without(&both, &order, origin, &[]), order);
        let left = without(&both, &order, origin, &[lot(110.0)]);
        assert_eq!(left, order[..order.len() / 2]);
        assert!(without(&both, &order, origin, &[lot(100.0), lot(110.0)]).is_empty());
    }
}
