//! Closed shapes with soft edges, for the furniture of the bar: boxes, and what a potter turns.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};

/// Triangles of one material.
#[derive(Default)]
pub(super) struct Shapes {
    places: Vec<Vec3>,
    normals: Vec<Vec3>,
    /// Where the photo lies, in metres.
    photo: Vec<Vec2>,
    corners: Vec<u32>,
}

impl Shapes {
    fn corner(&mut self, place: Vec3, normal: Vec3, photo: Vec2) -> u32 {
        self.places.push(place);
        self.normals.push(normal);
        self.photo.push(photo);
        self.places.len() as u32 - 1
    }

    /// A box around `middle` whose edges have this radius, in metres.
    pub(super) fn cuboid(&mut self, middle: Vec3, size: Vec3, edge: f32) -> &mut Self {
        self.turned_cuboid(Transform::from_translation(middle), size, edge)
    }

    /// The same, turned.
    pub(super) fn turned_cuboid(&mut self, at: Transform, size: Vec3, edge: f32) -> &mut Self {
        /// Corners along each half of an edge.
        const ROUND: [f32; 3] = [0.0, 0.5, 1.0];
        let half = size / 2.0;
        let edge = edge.min(half.min_element() * 0.98);
        for axis in 0..3 {
            for side in [-1.0, 1.0] {
                let (across, along) = ((axis + 1) % 3, (axis + 2) % 3);
                // Each side has a grid: its flat middle, and a quarter of a circle on each edge.
                let line = |flat: f32| {
                    let low = ROUND.iter().rev().map(move |it| (-flat, -it));
                    low.chain(ROUND.iter().map(move |it| (flat, *it)))
                };
                let first = self.places.len() as u32;
                for (u, turn_u) in line(half[across] - edge) {
                    for (v, turn_v) in line(half[along] - edge) {
                        let mut normal = Vec3::ZERO;
                        normal[axis] = side;
                        normal[across] = turn_u;
                        normal[along] = turn_v;
                        let normal = normal.normalize();
                        let mut place = Vec3::ZERO;
                        place[axis] = side * (half[axis] - edge);
                        place[across] = u;
                        place[along] = v;
                        let place = place + normal * edge;
                        // The grain follows the longer way of the side.
                        let flat = Vec2::new(place[across], place[along]);
                        let photo = if size[across] > size[along] { flat.yx() } else { flat };
                        self.corner(at.transform_point(place), at.rotation * normal, photo);
                    }
                }
                let wide = 2 * ROUND.len() as u32;
                for u in 0..wide - 1 {
                    for v in 0..wide - 1 {
                        let [a, b] = [first + u * wide + v, first + (u + 1) * wide + v];
                        let square = if side > 0.0 {
                            [a, b, b + 1, a, b + 1, a + 1]
                        } else {
                            [a, b + 1, b, a, a + 1, b + 1]
                        };
                        self.corners.extend(square);
                    }
                }
            }
        }
        self
    }

    /// What a potter turns around the vertical through `at`: `profile` goes from the bottom to the top
    /// with the radius and the height of each ring. The first and the last ring close it when their
    /// radius is 0.
    pub(super) fn turned(
        &mut self,
        at: Transform,
        profile: &[(f32, f32)],
        sides: u32,
    ) -> &mut Self {
        let slope = |one: (f32, f32), other: (f32, f32)| {
            Vec2::new(other.1 - one.1, one.0 - other.0).normalize_or_zero()
        };
        for pair in profile.windows(2) {
            let place = profile.iter().position(|it| *it == pair[0]).unwrap_or(0);
            let own = slope(pair[0], pair[1]);
            // Neighbours that turn little share a soft normal, and a sharp edge stays sharp.
            let soft = |other: Option<Vec2>| {
                other.filter(|it| it.dot(own) > 0.6).map_or(own, |it| (it + own).normalize())
            };
            let below = place.checked_sub(1).map(|at| slope(profile[at], profile[at + 1]));
            let above = profile.get(place + 2).map(|it| slope(pair[1], *it));
            let first = self.places.len() as u32;
            for side in 0..=sides {
                let angle = TAU * side as f32 / sides as f32;
                let (sin, cos) = angle.sin_cos();
                for ((radius, height), lean) in [(pair[0], soft(below)), (pair[1], soft(above))] {
                    let place = Vec3::new(cos * radius, height, sin * radius);
                    let normal = Vec3::new(cos * lean.x, lean.y, sin * lean.x);
                    let photo = Vec2::new(angle * radius.max(0.01), height);
                    self.corner(at.transform_point(place), at.rotation * normal, photo);
                }
            }
            for side in 0..sides {
                let [a, b] = [first + 2 * side, first + 2 * side + 2];
                self.corners.extend([a, a + 1, b + 1, a, b + 1, b]);
            }
        }
        self
    }

    /// A round bar from one place to another.
    pub(super) fn bar(&mut self, from: Vec3, to: Vec3, radius: f32) -> &mut Self {
        let way = to - from;
        let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y));
        let at = Transform::from_translation(from).with_rotation(turn);
        let long = way.length();
        self.turned(at, &[(0.0, 0.0), (radius, 0.0), (radius, long), (0.0, long)], 10)
    }

    /// The mesh. A photo repeats after this many metres.
    pub(super) fn mesh(self, repeats: f32) -> Mesh {
        let photo: Vec<_> = self.photo.into_iter().map(|at| at / repeats).collect();
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, photo)
            .with_inserted_indices(Indices::U32(self.corners));
        // The relief of a photo needs them.
        mesh.clone().with_generated_tangents().unwrap_or(mesh)
    }

    #[cfg(test)]
    pub(super) fn triangles(&self) -> impl Iterator<Item = [(Vec3, Vec3); 3]> {
        let corner = |at: &u32| (self.places[*at as usize], self.normals[*at as usize]);
        self.corners.chunks_exact(3).map(move |it| [0, 1, 2].map(|at| corner(&it[at])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether the front of every triangle looks where its normals look.
    fn look_out(shapes: &Shapes) -> bool {
        shapes.triangles().all(|[a, b, c]| {
            let front = (b.0 - a.0).cross(c.0 - a.0);
            front.length() < 1e-9 || front.dot(a.1 + b.1 + c.1) > 0.0
        })
    }

    #[test]
    fn every_side_looks_out() {
        let mut shapes = Shapes::default();
        shapes.cuboid(Vec3::ONE, Vec3::new(1.0, 0.4, 0.2), 0.03);
        assert!(look_out(&shapes));
        let mut bottle = Shapes::default();
        bottle.turned(
            Transform::default(),
            &[(0.0, 0.0), (0.04, 0.0), (0.04, 0.2), (0.0, 0.3)],
            12,
        );
        assert!(look_out(&bottle));
    }

    #[test]
    fn a_box_is_as_large_as_asked() {
        let mut shapes = Shapes::default();
        shapes.cuboid(Vec3::ZERO, Vec3::new(2.0, 1.0, 0.5), 0.05);
        let reach = shapes.places.iter().fold(Vec3::ZERO, |reach, at| reach.max(at.abs()));
        assert!(reach.distance(Vec3::new(1.0, 0.5, 0.25)) < 1e-5);
    }
}
