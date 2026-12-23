//! Low-poly clouds in a ring around the player, far beyond the street.

use std::{f32::consts::TAU, ops::Range};

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology, SphereKind},
    prelude::*,
};
use fastrand::Rng;

/// From the player to the nearest and to the furthest cloud, in metres.
const DISTANCE: Range<f32> = 380.0..600.0;

/// Clouds of one kind, all around the player. No two of them are alike.
pub struct Clouds {
    /// The same seed always gives the same clouds.
    pub seed: u64,
    /// How many of them.
    pub count: u16,
    /// Half the width of the smallest and of the largest cloud, in metres.
    pub half_width: Range<f32>,
    /// From the eye of the player up to the flat bottom of the lowest and of the highest cloud, in
    /// degrees.
    pub above: Range<f32>,
}

/// The clouds of an ordinary day.
pub const FAIR: Clouds = Clouds { seed: 5, count: 30, half_width: 22.0..130.0, above: 2.8..7.5 };
/// Dark and wide clouds that hide most of the sky.
pub const STORM: Clouds = Clouds { seed: 8, count: 30, half_width: 60.0..200.0, above: 3.2..7.5 };

impl Clouds {
    /// All the clouds as one mesh, around the eye of the player.
    #[must_use]
    pub fn mesh(&self) -> Mesh {
        let ball: Vec<Triangle3d> = Sphere::new(1.0)
            .mesh()
            .kind(SphereKind::Ico { subdivisions: 1 })
            .build()
            .triangles()
            .map(Iterator::collect)
            .unwrap_or_default();
        let mut rng = Rng::with_seed(self.seed);
        let faces: Vec<_> =
            (0..self.count).flat_map(|number| self.cloud(number, &ball, &mut rng)).collect();
        let normals: Vec<_> = faces
            .iter()
            .flat_map(|[a, b, c]| [(b - a).cross(c - a).normalize_or(Vec3::Y); 3])
            .collect();
        let corners = Indices::U32((0..normals.len() as u32).collect());
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_indices(corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, faces.into_flattened())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    }

    /// A few round heaps on one flat bottom, without the half below it.
    fn cloud(&self, number: u16, ball: &[Triangle3d], rng: &mut Rng) -> Vec<[Vec3; 3]> {
        let distance = between(&DISTANCE, rng);
        let bottom = distance * between(&self.above, rng).to_radians().tan();
        // Anywhere in its own share of the sky, so no side of the street stays empty.
        let turn = TAU * (f32::from(number) + rng.f32()) / f32::from(self.count);
        let place = Transform::from_rotation(Quat::from_rotation_y(turn))
            * Transform::from_xyz(0.0, bottom, -distance);

        // Many small clouds and a few large ones.
        let large = rng.f32() * rng.f32();
        let half_width =
            self.half_width.start + (self.half_width.end - self.half_width.start) * large;
        let flatness = between(&(0.35..0.75), rng);
        let mut faces = Vec::new();
        for _ in 0..rng.u8(3..=5) {
            let side = between(&(-1.0..1.0), rng);
            let share = between(&(0.6..1.0), rng) * (1.0 - 0.6 * side.abs());
            let size = 0.6 * half_width * share * Vec3::new(1.0, flatness, 0.8);
            let turned = Quat::from_rotation_y(rng.f32() * TAU);
            let at = Vec3::new(side, 0.0, between(&(-0.3..0.3), rng)) * 0.7 * half_width;
            let top = ball.iter().filter(|face| face.vertices.iter().any(|at| at.y > 1e-3));
            faces.extend(top.map(|face| {
                face.vertices.map(|corner| {
                    let corner = turned * corner.with_y(corner.y.max(0.0));
                    place.transform_point(at + corner * size)
                })
            }));
        }
        faces
    }
}

fn between(range: &Range<f32>, rng: &mut Rng) -> f32 {
    range.start + (range.end - range.start) * rng.f32()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_KIND: [Clouds; 2] = [FAIR, STORM];

    fn corners(clouds: &Clouds) -> Vec<Vec3> {
        let mesh = clouds.mesh();
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        corners.iter().copied().map(Vec3::from).collect()
    }

    /// The corners of each cloud alone. The heaps are not all as many, so this makes them again.
    fn each_cloud(clouds: &Clouds) -> Vec<Vec<Vec3>> {
        let ball: Vec<_> = Sphere::new(1.0).mesh().ico(1).unwrap().triangles().unwrap().collect();
        let mut rng = Rng::with_seed(clouds.seed);
        (0..clouds.count)
            .map(|number| clouds.cloud(number, &ball, &mut rng).into_flattened())
            .collect()
    }

    fn degrees_above(corner: Vec3) -> f32 {
        (corner.y / corner.xz().length()).atan().to_degrees()
    }

    #[test]
    fn the_same_seed_gives_the_same_clouds_and_another_seed_gives_others() {
        assert_eq!(corners(&FAIR), corners(&FAIR));
        assert_ne!(corners(&FAIR), corners(&Clouds { seed: FAIR.seed + 1, ..FAIR }));
    }

    #[test]
    fn clouds_stand_beyond_the_street_and_inside_the_view_of_the_camera() {
        let far = PerspectiveProjection::default().far;
        for corner in EVERY_KIND.iter().flat_map(corners) {
            let away = corner.xz().length();
            assert!(away > 300.0 && corner.length() < far, "a cloud at {corner}");
        }
    }

    #[test]
    fn no_cloud_touches_the_ground() {
        let lowest =
            EVERY_KIND.iter().flat_map(corners).map(degrees_above).fold(f32::MAX, f32::min);
        assert!(lowest > 2.0, "the lowest cloud is {lowest} degrees above the horizon");
    }

    #[test]
    fn clouds_differ_in_size_height_and_the_gap_between_them() {
        let spread = |values: Vec<f32>| {
            let most = values.iter().copied().fold(f32::MIN, f32::max);
            most / values.iter().copied().fold(f32::MAX, f32::min)
        };
        let bottom = |cloud: &Vec<Vec3>| cloud.iter().map(|at| at.y).fold(f32::MAX, f32::min);
        let top = |cloud: &Vec<Vec3>| cloud.iter().map(|at| at.y).fold(f32::MIN, f32::max);
        let middle = |cloud: &Vec<Vec3>| {
            let sum: Vec3 = cloud.iter().sum();
            sum.xz().normalize()
        };
        for kind in &EVERY_KIND {
            let clouds = each_cloud(kind);
            let gaps = clouds.windows(2).map(|it| middle(&it[0]).angle_to(middle(&it[1])).abs());
            let bottoms = clouds.iter().map(bottom);
            let heights = clouds.iter().map(|cloud| top(cloud) - bottom(cloud));
            let spreads =
                [spread(gaps.collect()), spread(bottoms.collect()), spread(heights.collect())];
            assert!(spreads.iter().all(|&spread| spread > 2.0), "{spreads:?}");
        }
    }

    #[test]
    fn there_is_a_cloud_in_every_direction() {
        let corners = corners(&FAIR);
        for step in 0..4u8 {
            let direction = Vec2::from_angle(f32::from(step) * TAU / 4.0);
            let near = corners.iter().any(|at| at.xz().normalize().dot(direction) > 0.8);
            assert!(near, "no cloud towards {direction}");
        }
    }
}
