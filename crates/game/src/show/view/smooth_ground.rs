//! The ground without its bumps: yards, and streets as they look from far.

use std::collections::BTreeMap;

use benskin_sim::{
    map::{Area, Map},
    relief::Relief,
};
use bevy::{platform::collections::HashMap, prelude::*};

use super::{
    ground_mesh::{earth_mesh, hill_slope},
    hanging_edge::{curved_borders, hang},
};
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

/// The ground of a hill, or of a part of the land, around its middle.
pub(super) struct HillLook {
    pub(super) middle: (f32, f32),
    /// With its shape, and as it looks from far.
    pub(super) looks: [Mesh; 2],
    /// The same ground. That of all hills becomes one mesh.
    pub(super) squares: Vec<Square>,
}

/// A square of the ground: its middle and its four corners.
#[derive(Debug, Clone, Copy)]
pub(super) struct Square {
    middle: (f32, f32),
    corners: [Corner; 4],
}

/// Where a corner is, which way the ground looks there, and its marks.
type Corner = (Vec3, Vec3, [f32; 2]);

/// These squares on each hill and on each part of the land. Yards and streets change at the same distance, so
/// their corners always meet: else the sky shows between the two.
pub(super) fn hill_looks(
    relief: &Relief,
    map: &Map,
    squares: &[(f32, f32)],
    known: &mut KnownCorners,
) -> Vec<HillLook> {
    let mut slopes: BTreeMap<Slope, Vec<(f32, f32)>> = BTreeMap::new();
    for &square in squares {
        if let Some(slope) = slope_under(square, map) {
            slopes.entry(slope).or_default().push(square);
        }
    }
    let on = |(slope, own): (Slope, Vec<(f32, f32)>)| {
        let middle = match slope {
            Slope::Hill(number) => map.hills[number].middle,
            Slope::Land(row, column) => ((column as f32 + 0.5) * PART, (row as f32 + 0.5) * PART),
        };
        let (mut corners, mut triangles) = ground::near_grid(relief, &own);
        let borders = curved_borders(relief, &corners, &triangles, |at| at.y);
        let (low, hanging) = hang(&borders, &corners, corners.len() as u32);
        corners.extend(low.into_iter().map(|(_, at)| at));
        triangles.extend(hanging);
        let mut near = level(relief, corners, triangles, known);
        let squares = known.squares(relief, own.iter().copied());
        let mut far = from_far(squares.iter(), ground::FAR_BULGE);
        let to_the_middle = -Vec3::new(middle.0, 0.0, middle.1);
        near.translate_by(to_the_middle);
        far.translate_by(to_the_middle);
        HillLook { middle, looks: [near, far], squares }
    };
    slopes.into_iter().map(on).collect()
}

/// One mesh of all these squares from far, where they are on the map, with at most this bulge. The more of
/// them lie beside each other, the fewer triangles it has.
pub(super) fn from_far<'a>(squares: impl Iterator<Item = &'a Square> + Clone, bulge: f32) -> Mesh {
    let place = |x: f32, z: f32| [x, z].map(|it| (it * 8.0).round() as i32);
    let corners = squares.clone().flat_map(|it| it.corners);
    let corners: HashMap<_, Corner> = corners.map(|it| (place(it.0.x, it.0.z), it)).collect();
    let height = |x, z| corners.get(&place(x, z)).map_or(0.0, |it| it.0.y);
    let squares: Vec<_> = squares.map(|it| it.middle).collect();
    let (all, triangles) = ground::far_grid(height, &squares, bulge);
    let look =
        |at: &Vec3| corners.get(&place(at.x, at.z)).map_or((Vec3::Y, [0.0; 2]), |it| (it.1, it.2));
    let (normals, marks) = all.iter().map(look).unzip();
    earth_mesh(all, normals, marks, triangles)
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
        let has_land = map.land.as_ref().is_some_and(|land| land.touches(&square))
            || behind().is_some_and(|(_, it)| it.land.is_some());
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

    pub(super) fn squares(
        &mut self,
        relief: &Relief,
        middles: impl Iterator<Item = (f32, f32)>,
    ) -> Vec<Square> {
        let half = PIECE_LENGTH / 2.0;
        let square = |middle: (f32, f32)| {
            let corners = [(-half, -half), (half, -half), (-half, half), (half, half)];
            let corners = corners.map(|(x, z)| {
                let (x, z) = (middle.0 + x, middle.1 + z);
                let at = Vec3::new(x, relief.lifted(x, z), z);
                let (up, marks) = self.look(relief, at);
                (at, up, marks)
            });
            Square { middle, corners }
        };
        middles.map(square).collect()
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
            let meshes = std::iter::once(level).chain(hills.into_iter().flat_map(|it| it.looks));
            let all = meshes.map(|mesh| format!("{:?}", mesh.attributes().collect::<Vec<_>>()));
            all.collect::<Vec<_>>()
        };
        let mut known = KnownCorners::default();
        make(&yards[..yards.len() / 2], &mut known);
        let again = make(&yards, &mut known);
        assert!(again.len() > 1 && again == make(&yards, &mut KnownCorners::default()));
    }
}
