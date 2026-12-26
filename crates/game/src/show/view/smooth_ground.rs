//! The ground without its bumps: yards, and streets as they look from far.

use std::collections::HashMap;

use benskin_sim::{
    map::{Area, Hill, Map},
    relief::Relief,
};
use bevy::prelude::*;

use super::ground_mesh::{earth_mesh, hill_slope};
use crate::{
    ground::{self, PIECE_LENGTH, YARD_CELLS},
    ground_look,
};

/// The squares on level ground, by their middle, row by row. Those on the hills come from
/// [`hill_looks`].
pub(super) fn off_the_hills(map: &Map, squares: &[(f32, f32)]) -> Vec<(f32, f32)> {
    squares.iter().copied().filter(|&middle| hill_under(middle, map).is_none()).collect()
}

/// These squares on each hill, around its middle: with their shape, and as they look from far. Yards
/// and streets change at the same distance, so their corners always meet: else the sky shows between
/// the two.
pub(super) fn hill_looks(
    relief: &Relief,
    map: &Map,
    squares: &[(f32, f32)],
    known: &mut KnownCorners,
) -> Vec<((f32, f32), [Mesh; 2])> {
    let on = |(number, hill): (usize, &Hill)| {
        let own = squares.iter().copied().filter(|&it| hill_under(it, map) == Some(number));
        let own: Vec<_> = own.collect();
        let (x, z) = hill.middle;
        let looks = [YARD_CELLS, 1].map(|cells| {
            let (corners, triangles) = ground::smooth_grid(relief, &own, cells);
            level(relief, corners, triangles, known).translated_by(-Vec3::new(x, 0.0, z))
        });
        (!own.is_empty()).then_some((hill.middle, looks))
    };
    map.hills.iter().enumerate().filter_map(on).collect()
}

/// The number of the first hill that lifts this square of the ground.
fn hill_under(middle: (f32, f32), map: &Map) -> Option<usize> {
    let half = PIECE_LENGTH / 2.0;
    let square = Area::around(middle, (half, half));
    map.hills.iter().position(|hill| hill.touches(&square))
}

/// Pieces of streets, or yards, without a hanging edge and without bumps, by their middle, row by row.
pub(super) fn level_mesh(
    relief: &Relief,
    squares: &[(f32, f32)],
    known: &mut KnownCorners,
) -> Mesh {
    let (corners, triangles) = ground::smooth_grid(relief, squares, YARD_CELLS);
    level(relief, corners, triangles, known)
}

/// Which way corners of the smooth ground look, and their marks, by where they are. To ask the ground
/// takes long, and the same corners come back each time that a street near them gets its ruts.
#[derive(Debug, Default)]
pub(super) struct KnownCorners(HashMap<[u32; 2], (Vec3, [f32; 2])>);

impl KnownCorners {
    fn look(&mut self, relief: &Relief, at: Vec3) -> (Vec3, [f32; 2]) {
        *self.0.entry([at.x, at.z].map(f32::to_bits)).or_insert_with(|| {
            let up = (Vec3::Y + hill_slope(relief, at.x, at.z)).normalize();
            (up, ground_look::marks(relief, at.x, at.z))
        })
    }

    /// For another map, whose corners look different.
    pub(super) fn forget(&mut self) {
        self.0.clear();
    }
}

fn level(
    relief: &Relief,
    corners: Vec<Vec3>,
    triangles: Vec<[u32; 3]>,
    known: &mut KnownCorners,
) -> Mesh {
    let (normals, marks) = corners.iter().map(|&at| known.look(relief, at)).unzip();
    earth_mesh(corners, normals, marks, triangles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street;

    #[test]
    fn a_known_corner_looks_as_when_the_ground_is_asked() {
        let (map, relief) = (street::map(), street::relief());
        let yards = ground::yards(&map);
        let make = |squares: &[(f32, f32)], known: &mut KnownCorners| {
            let level = level_mesh(&relief, &off_the_hills(&map, squares), known);
            let hills = hill_looks(&relief, &map, squares, known);
            let meshes = std::iter::once(level).chain(hills.into_iter().flat_map(|it| it.1));
            let all = meshes.map(|mesh| format!("{:?}", mesh.attributes().collect::<Vec<_>>()));
            all.collect::<Vec<_>>()
        };
        let mut known = KnownCorners::default();
        make(&yards[..yards.len() / 2], &mut known);
        let again = make(&yards, &mut known);
        assert!(again.len() > 1 && again == make(&yards, &mut KnownCorners::default()));
    }
}
