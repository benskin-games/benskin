//! The ground without its bumps: yards, and streets as they look from far.

use std::collections::{BTreeMap, HashMap};

use benskin_sim::{
    map::{Area, Map},
    relief::Relief,
};
use bevy::prelude::*;

use super::ground_mesh::{earth_mesh, hill_slope};
use crate::{
    ground::{self, PIECE_LENGTH, YARD_CELLS},
    ground_look,
};

/// Side of a part of the land under a whole map, in metres. A quarter of a part of the far ground, so that
/// none is cut into more pieces: each one costs a draw call.
const PART: f32 = 340.0;

/// The squares on level ground, by their middle, row by row. Those on the hills come from
/// [`hill_looks`].
pub(super) fn off_the_hills(map: &Map, squares: &[(f32, f32)]) -> Vec<(f32, f32)> {
    squares.iter().copied().filter(|&middle| slope_under(middle, map).is_none()).collect()
}

/// These squares on each hill and on each part of the land, around its middle: with their shape, and as
/// they look from far. Yards and streets change at the same distance, so their corners always meet:
/// else the sky shows between the two.
pub(super) fn hill_looks(
    relief: &Relief,
    map: &Map,
    squares: &[(f32, f32)],
    known: &mut KnownCorners,
) -> Vec<((f32, f32), [Mesh; 2])> {
    let mut slopes: BTreeMap<Slope, Vec<(f32, f32)>> = BTreeMap::new();
    for &square in squares {
        if let Some(slope) = slope_under(square, map) {
            slopes.entry(slope).or_default().push(square);
        }
    }
    let on = |(slope, own): (Slope, Vec<(f32, f32)>)| {
        let (x, z) = match slope {
            Slope::Hill(number) => map.hills[number].middle,
            Slope::Land(row, column) => ((column as f32 + 0.5) * PART, (row as f32 + 0.5) * PART),
        };
        let grids = [ground::smooth_grid(relief, &own, YARD_CELLS), ground::far_grid(relief, &own)];
        let looks = grids.map(|(corners, triangles)| {
            level(relief, corners, triangles, known).translated_by(-Vec3::new(x, 0.0, z))
        });
        ((x, z), looks)
    };
    slopes.into_iter().map(on).collect()
}

/// What a square of the ground belongs to when it is not level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Slope {
    /// The hill with this number.
    Hill(usize),
    /// The part of the land in this row and column.
    Land(i32, i32),
}

/// The first hill that lifts this square of the ground, or the part of the land.
fn slope_under(middle: (f32, f32), map: &Map) -> Option<Slope> {
    let half = PIECE_LENGTH / 2.0;
    let square = Area::around(middle, (half, half));
    let hill = map.hills.iter().position(|hill| hill.touches(&square)).map(Slope::Hill);
    hill.or_else(|| {
        let part = |at: f32| (at / PART).floor() as i32;
        // The ground behind a gate lies on the land of the next map.
        let behind = || map.joins().find(|(join, _)| join.over_there(middle).is_some());
        let has_land = map.land.is_some() || behind().is_some_and(|(_, it)| it.land.is_some());
        has_land.then(|| Slope::Land(part(middle.1), part(middle.0)))
    })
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
