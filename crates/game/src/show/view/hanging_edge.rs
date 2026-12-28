//! The hanging edge of the ground beside the streets, on a hill.
//!
//! A street follows the curve of its hill. The yards and the banks beside it are straight from corner to
//! corner, so their border can be a few centimetres higher than the street, and the sky shows below it.

use benskin_sim::relief::Relief;
use bevy::{platform::collections::HashSet, prelude::*};

use super::ground_mesh::SKIRT;

/// Less than this between a straight border and the hill opens no gap that one sees, in metres.
const SEEN: f32 = 0.004;
/// Where the hill is asked along a border, as shares of its length.
const ASKED: [f32; 3] = [0.25, 0.5, 0.75];

/// The borders that only one of these triangles has, where the hill curves between its two corners. The ground
/// is on the left of who goes along one. `corners` are where they are on the map, and `lies` says how high the
/// hill lifts one of them.
pub(crate) fn curved_borders(
    relief: &Relief,
    corners: &[Vec3],
    triangles: &[[u32; 3]],
    lies: impl Fn(Vec3) -> f32,
) -> Vec<[u32; 2]> {
    let place = |corner: u32| {
        let at = corners[corner as usize];
        [at.x, at.z].map(|it| (it * 100.0).round() as i32)
    };
    let sides = || triangles.iter().flat_map(|&[a, b, c]| [[a, b], [b, c], [c, a]]);
    let beside: HashSet<_> = sides().map(|side| side.map(place)).collect();
    let is_border = |&[from, to]: &[u32; 2]| !beside.contains(&[place(to), place(from)]);
    let curves = |&[from, to]: &[u32; 2]| {
        let [from, to] = [from, to].map(|corner| corners[corner as usize]);
        let bends = |x: f32, z: f32, straight: f32| (relief.lifted(x, z) - straight).abs() > SEEN;
        let (start, end) = (lies(from), lies(to));
        ASKED.iter().any(|&share| {
            let at = from.lerp(to, share);
            bends(at.x, at.z, start + (end - start) * share)
        })
    };
    sides().filter(is_border).filter(curves).collect()
}

/// The corners below these borders, each with the number of the one above it, and the triangles between them.
/// They face away from the ground. `first` is the number of the first new corner.
pub(crate) fn hang(
    borders: &[[u32; 2]],
    corners: &[Vec3],
    first: u32,
) -> (Vec<(u32, Vec3)>, Vec<[u32; 3]>) {
    let below = |top: u32| (top, corners[top as usize] - Vec3::Y * SKIRT);
    let low = borders.iter().flatten().map(|&top| below(top)).collect();
    let faces = (0..).step_by(2).zip(borders).flat_map(|(at, &[top, next])| {
        let (low, next_low) = (first + at, first + at + 1);
        [[top, low, next], [next, low, next_low]]
    });
    (low, faces.collect())
}

#[cfg(test)]
mod tests {
    use benskin_sim::map::Hill;

    use super::*;
    use crate::ground;

    /// Four squares around the top of a round hill, or of level ground.
    fn squares(height: f32) -> (Relief, Vec<Vec3>, Vec<[u32; 3]>) {
        let hill = Hill { middle: (20.0, 20.0), radius: 100.0, height };
        let relief = Relief::flat().on_hills(vec![hill]);
        let squares = [(10.0, 10.0), (30.0, 10.0), (10.0, 30.0), (30.0, 30.0)];
        let (corners, triangles) = ground::near_grid(&relief, &squares);
        (relief, corners, triangles)
    }

    #[test]
    fn the_ground_hangs_down_all_around_where_its_hill_curves() {
        let (relief, corners, triangles) = squares(20.0);
        let borders = curved_borders(&relief, &corners, &triangles, |at| at.y);
        let long = |&[from, to]: &[u32; 2]| {
            corners[from as usize].xz().distance(corners[to as usize].xz())
        };
        let around: f32 = borders.iter().map(long).sum();
        assert!((around - 160.0).abs() < 0.1, "{around} m of 160 m");
        let (low, faces) = hang(&borders, &corners, corners.len() as u32);
        let all: Vec<Vec3> = corners.iter().copied().chain(low.iter().map(|it| it.1)).collect();
        for face in faces {
            let [one, two, three] = face.map(|corner| all[corner as usize]);
            let out = (one + two + three) / 3.0 - Vec3::new(20.0, one.y, 20.0);
            assert!((two - one).cross(three - one).dot(out) > 0.0, "it looks inwards");
        }
    }

    #[test]
    fn level_ground_has_no_hanging_edge() {
        let (relief, corners, triangles) = squares(0.0);
        assert_eq!(
            curved_borders(&relief, &corners, &triangles, |at| at.y),
            Vec::<[u32; 2]>::new()
        );
    }
}
