//! A copy for so far away that its small triangles would be smaller than a pixel.

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use super::Soup;

impl Soup {
    /// The same shape with no detail finer than `step`, in metres: corners that lie in the same cube of
    /// this size become one, and what is left of a triangle without a surface goes. Unlike
    /// [`simpler`](Self::simpler), it leaves out no part, so nobody loses a head.
    pub(crate) fn coarser(&self, step: f32) -> Self {
        let cube = |corner: Vec3| (corner / step).floor().as_ivec3();
        let mut cubes: HashMap<IVec3, (Vec3, f32)> = HashMap::new();
        for corner in self.0.iter().flat_map(|it| it.corners) {
            let (sum, count) = cubes.entry(cube(corner)).or_default();
            *sum += corner;
            *count += 1.0;
        }
        let area = |it: &super::Triangle| {
            let [a, b, c] = it.corners;
            (b - a).cross(c - a).length()
        };
        // Where several fall together, the largest gives its colour: a wheel keeps its light rim.
        let mut largest_first: Vec<_> = self.0.iter().collect();
        largest_first.sort_by(|one, other| area(other).total_cmp(&area(one)));
        let mut known = HashSet::new();
        let kept = largest_first.into_iter().filter_map(|triangle| {
            let mut at = triangle.corners.map(cube);
            let has_a_surface = at[0] != at[1] && at[1] != at[2] && at[2] != at[0];
            let corners =
                at.map(|it| cubes.get(&it).map_or(Vec3::ZERO, |(sum, count)| sum / count));
            // The same triangle may start at another corner, but it looks to the same side.
            let first = (0..3).min_by_key(|&it| at[it].to_array()).unwrap_or(0);
            at.rotate_left(first);
            (has_a_surface && known.insert(at)).then_some(super::Triangle { corners, ..*triangle })
        });
        Self(kept.collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coarse_copy_keeps_the_size_and_loses_most_triangles() {
        let ball = Sphere::new(1.0).mesh().uv(64, 64);
        let ball = Soup::read(&ball, |_| [1.0; 4]).unwrap();
        let coarse = ball.coarser(0.25);
        assert!(coarse.len() * 4 < ball.len(), "{} of {}", coarse.len(), ball.len());
        let top = |soup: &Soup| {
            soup.0.iter().flat_map(|it| it.corners).map(|it| it.y).fold(f32::MIN, f32::max)
        };
        assert!((top(&coarse) - top(&ball)).abs() < 0.25);
    }

    #[test]
    fn a_coarse_copy_keeps_large_parts_as_they_are() {
        let house = Soup::boxed(Vec3::Y, Vec3::splat(2.0), [1.0; 4]);
        let coarse = house.coarser(0.1);
        assert_eq!(coarse.len(), house.len());
        assert!(house.0.iter().all(|it| coarse.0.contains(it)));
    }

    #[test]
    fn the_largest_of_those_that_fall_together_gives_its_colour() {
        let large = Soup::boxed(Vec3::splat(0.5), Vec3::splat(0.9), [1.0; 4]);
        let mut both = Soup::boxed(Vec3::splat(0.5), Vec3::splat(0.8), [0.0; 4]);
        both.add(&large, Transform::IDENTITY);
        let coarse = both.coarser(0.5);
        assert_eq!(coarse.len(), large.len());
        assert!(coarse.0.iter().all(|it| it.color == large.0[0].color), "{coarse:?}");
    }
}
