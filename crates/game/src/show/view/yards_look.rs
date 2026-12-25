//! How the ground between the streets looks. Level ground is one mesh for the whole map. Each hill has
//! three of its own, so that only the hill around the camera has all its triangles.

use std::collections::BTreeSet;

use benskin_sim::{
    map::{Area, Hill, Map},
    relief::Relief,
};
use bevy::{camera::visibility::VisibilityRange, prelude::*};

use super::ground_mesh::{OUT_OF_SIGHT, level, smooth_mesh};
use crate::ground::{PIECE_LENGTH, yards};

/// From the foot of a hill, how far away the camera still sees its fine mesh, in metres.
const FINE_BESIDE: f32 = 40.0;
/// Cells on each side of a square of a hill: from near, as many as the wheels feel.
const FINE: u16 = 2;
const COARSE: u16 = 1;
/// From here on, four squares together have two triangles, in metres. They are up to a metre off, and
/// nobody sees that from so far.
const DISTANT: f32 = 400.0;

/// One mesh of a hill, around its middle.
pub(super) struct HillLook {
    pub(super) mesh: Mesh,
    pub(super) place: Transform,
    pub(super) range: VisibilityRange,
}

/// The yards of the map: the level ones, and the ones on each hill.
pub(super) fn yards_looks(relief: &Relief, map: &Map) -> (Mesh, Vec<HillLook>) {
    let mut level = yards(map);
    let mut looks = Vec::new();
    for hill in &map.hills {
        let own: Vec<_> = level.extract_if(.., |square| touches(hill, *square)).collect();
        if !own.is_empty() {
            looks.extend(hill_looks(relief, hill, &own));
        }
    }
    (smooth_mesh(relief, &level, FINE), looks)
}

fn touches(hill: &Hill, square: (f32, f32)) -> bool {
    hill.touches(&Area::around(square, (PIECE_LENGTH / 2.0, PIECE_LENGTH / 2.0)))
}

fn hill_looks(relief: &Relief, hill: &Hill, squares: &[(f32, f32)]) -> [HillLook; 3] {
    let (x, z) = hill.middle;
    let place = Transform::from_xyz(x, 0.0, z);
    let near = hill.radius + FINE_BESIDE;
    [
        (smooth_mesh(relief, squares, FINE), 0.0, near),
        (smooth_mesh(relief, squares, COARSE), near, DISTANT),
        (distant_mesh(relief, squares), DISTANT, OUT_OF_SIGHT),
    ]
    .map(|(mesh, from, until)| HillLook {
        mesh: mesh.translated_by(-place.translation),
        place,
        range: VisibilityRange::abrupt(from, until),
    })
}

/// These squares with two triangles for each four that lie together, and for each other one.
fn distant_mesh(relief: &Relief, squares: &[(f32, f32)]) -> Mesh {
    // Squares by the number of their column and of their row.
    let number = |at: f32| (at / PIECE_LENGTH).floor() as i32;
    let mut left: BTreeSet<_> = squares.iter().map(|&(x, z)| (number(x), number(z))).collect();
    let (mut corners, mut triangles) = (Vec::new(), Vec::new());
    while let Some((column, row)) = left.pop_first() {
        let others = [(column + 1, row), (column, row + 1), (column + 1, row + 1)];
        let is_whole = others.iter().all(|other| left.contains(other));
        if is_whole {
            left.retain(|square| !others.contains(square));
        }
        let size = if is_whole { 2 } else { 1 };
        let first = corners.len() as u32;
        corners.extend([(0, 0), (size, 0), (0, size), (size, size)].map(|(right, down)| {
            let (x, z) =
                ((column + right) as f32 * PIECE_LENGTH, (row + down) as f32 * PIECE_LENGTH);
            Vec3::new(x, relief.lifted(x, z), z)
        }));
        triangles.push([first, first + 2, first + 1]);
        triangles.push([first + 1, first + 2, first + 3]);
    }
    level(relief, corners, triangles)
}

#[cfg(test)]
mod tests {
    use benskin_sim::region::Region;

    use super::*;

    #[test]
    fn every_yard_is_in_one_look_from_any_distance() {
        let map = Map::of(Region::LargeTown, 21);
        let relief = Relief::of(&map);
        let (level, hills) = yards_looks(&relief, &map);
        let area = |mesh: &Mesh| -> f32 {
            let flat = |at: Vec3| at.with_y(0.0);
            mesh.triangles()
                .unwrap()
                .map(|it| {
                    let [a, b, c] = it.vertices.map(flat);
                    (b - a).cross(c - a).length() / 2.0
                })
                .sum()
        };
        let all = yards(&map).len() as f32 * PIECE_LENGTH * PIECE_LENGTH;
        for far in [0, 1, 2] {
            let seen = area(&level)
                + hills.iter().skip(far).step_by(3).map(|it| area(&it.mesh)).sum::<f32>();
            assert!((seen / all - 1.0).abs() < 1e-3, "{seen} of {all} square metres");
        }
        assert_eq!(hills.len(), 3 * map.hills.len());
    }
}
