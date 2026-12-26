//! Rain and dust drawn as one static mesh.

use bevy::{
    asset::RenderAssetUsages,
    math::DVec3,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

const X_STEP: f64 = 0.8191725;
const Z_STEP: f64 = 0.6710436;
const Y_STEP: f64 = 0.5497005;
const OWN_STEP: f64 = 0.6180340;
const REPEATS: i32 = 3;
const VERTICES_PER_STREAK: usize = 6;

/// A cloud of streaks that all move the same way.
#[derive(Debug, Clone, Copy)]
pub struct Shower {
    /// Streaks in one tile.
    pub count: u16,
    /// Size of a tile, in metres.
    pub tile: Vec3,
    /// Tiles stacked upwards: one or two.
    pub layers: u16,
    /// Length of a streak, in metres.
    pub length: f32,
    /// Width of a streak, in metres.
    pub width: f32,
    /// Metres per second, the way every streak moves.
    pub velocity: Vec3,
}

impl Shower {
    /// The mesh, around its origin in x and z, from y = 0 upwards.
    pub fn mesh(&self) -> Mesh {
        let axis =
            if self.velocity.length_squared() > 0.0 { self.velocity.normalize() } else { Vec3::Y };
        let reference = if axis.x.abs() < 0.9 { Vec3::X } else { Vec3::Z };
        let across = axis.cross(reference).normalize();
        let other = axis.cross(across).normalize();
        let half_length = axis * (self.length / 2.0);
        let half_width = self.width / 2.0;

        let streaks = usize::from(self.count) * 9 * usize::from(self.layers);
        let mut positions = Vec::with_capacity(streaks * VERTICES_PER_STREAK);
        let mut numbers = Vec::with_capacity(streaks * VERTICES_PER_STREAK);
        // Where each corner is across its streak. The shader makes the edges soft with it.
        let sides: Vec<_> =
            [1.0, -1.0, 0.0].map(|side| [side, 0.0]).repeat(streaks * VERTICES_PER_STREAK / 3);
        let mut indices = Vec::with_capacity(streaks * VERTICES_PER_STREAK);

        for layer in 0..self.layers {
            for iz in -1..REPEATS - 1 {
                for ix in -1..REPEATS - 1 {
                    for i in 0..self.count {
                        let x = (frac(i, X_STEP) - 0.5 + f64::from(ix)) as f32 * self.tile.x;
                        let y = (frac(i, Y_STEP) + f64::from(layer)) as f32 * self.tile.y;
                        let z = (frac(i, Z_STEP) - 0.5 + f64::from(iz)) as f32 * self.tile.z;
                        let center = Vec3::new(x, y, z);
                        let base = center - half_length;
                        let apex = center + half_length;

                        let first = positions.len() as u32;
                        positions.extend([
                            base + across * half_width,
                            base - across * half_width,
                            apex,
                            base + other * half_width,
                            base - other * half_width,
                            apex,
                        ]);
                        // Neighbours have far numbers, so a light rain is thin everywhere.
                        let own = frac(i, OWN_STEP) as f32;
                        // The second number is how far along the streak it is.
                        let ends = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
                        numbers.extend(ends.map(|along| [own, along]));
                        indices.extend([
                            first,
                            first + 1,
                            first + 2,
                            first + 3,
                            first + 4,
                            first + 5,
                        ]);
                    }
                }
            }
        }

        let normals = vec![Vec3::Y; positions.len()];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, numbers)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, sides)
        .with_inserted_indices(Indices::U32(indices))
    }

    /// Where the mesh goes so that it surrounds the camera while its streaks stay fixed in the
    /// world and move with `velocity`.
    pub fn place(&self, camera: Vec3, seconds: f32) -> Vec3 {
        let tile = self.tile.as_dvec3();
        let time = f64::from(seconds);
        let travel = DVec3::new(
            (f64::from(self.velocity.x) * time).rem_euclid(tile.x),
            (f64::from(self.velocity.y) * time).rem_euclid(tile.y),
            (f64::from(self.velocity.z) * time).rem_euclid(tile.z),
        );
        let wrap = |at: f32, travel: f64, tile: f64| {
            let offset = (f64::from(at) - travel).rem_euclid(tile);
            let offset = if offset > tile / 2.0 { offset - tile } else { offset };
            (f64::from(at) - offset) as f32
        };
        let x = wrap(camera.x, travel.x, tile.x);
        let z = wrap(camera.z, travel.z, tile.z);
        let y = if self.layers == 2 { (travel.y - tile.y) as f32 } else { 0.0 };
        Vec3::new(x, y, z)
    }
}

fn frac(i: u16, step: f64) -> f64 {
    (f64::from(i) * step).fract()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shower(layers: u16, velocity: Vec3) -> Shower {
        Shower {
            count: 9,
            tile: Vec3::new(8.0, 6.0, 10.0),
            layers,
            length: 0.7,
            width: 0.03,
            velocity,
        }
    }

    #[test]
    fn the_mesh_has_exactly_count_times_nine_times_layers_times_two_triangles() {
        for layers in [1, 2] {
            let shower = shower(layers, Vec3::new(1.0, -9.0, 2.0));
            let mesh = shower.mesh();
            let indices = mesh.indices().unwrap();
            let expected = usize::from(shower.count) * 9 * usize::from(layers) * 2;
            assert_eq!(indices.len(), expected * 3);
            let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
            assert_eq!(positions.len(), expected * 3);
        }
    }

    #[test]
    fn every_streak_is_as_long_as_length_and_lies_along_velocity() {
        let shower = shower(2, Vec3::new(3.0, -8.0, 5.0));
        let mesh = shower.mesh();
        let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let axis = shower.velocity.normalize();
        assert_eq!(positions.len() % VERTICES_PER_STREAK, 0);
        for streak in positions.chunks_exact(VERTICES_PER_STREAK) {
            let at = |i: usize| Vec3::from_array(streak[i]);
            let first_base = (at(0) + at(1)) * 0.5;
            let second_base = (at(3) + at(4)) * 0.5;
            let apex = at(2);
            assert!((apex - at(5)).length() < 1e-4);
            assert!((apex - first_base).distance(axis * shower.length) < 1e-4);
            assert!((apex - second_base).distance(axis * shower.length) < 1e-4);
            assert!(((at(0) - at(1)).length() - shower.width).abs() < 1e-4);
            assert!(((at(3) - at(4)).length() - shower.width).abs() < 1e-4);
            let first = (at(0) - at(1)).normalize();
            let second = (at(3) - at(4)).normalize();
            assert!(first.dot(axis).abs() < 1e-4);
            assert!(second.dot(axis).abs() < 1e-4);
            assert!(first.dot(second).abs() < 1e-4);
        }
    }

    #[test]
    fn place_keeps_the_mesh_within_half_a_tile_of_the_camera() {
        let tile = Vec3::new(8.0, 6.0, 10.0);
        let cameras =
            [-1000.0, -999.9, -123.456, -4.0, -0.001, 0.0, 0.001, 4.0, 123.456, 999.9, 1000.0];
        let hours = [0.0, 0.01, 0.5, 1.0, 10.0];
        for layers in [1, 2] {
            let shower = shower(layers, Vec3::new(3.7, -8.3, 1.9));
            for &x in &cameras {
                for &z in &cameras {
                    let camera = Vec3::new(x, 4.0, z);
                    for &hour in &hours {
                        let place = shower.place(camera, hour * 3600.0);
                        assert!(
                            (place.x - camera.x).abs() <= tile.x / 2.0 + 1e-3,
                            "{place:?} is too far from {camera:?}"
                        );
                        assert!(
                            (place.z - camera.z).abs() <= tile.z / 2.0 + 1e-3,
                            "{place:?} is too far from {camera:?}"
                        );
                        if layers == 2 {
                            assert!(place.y <= 0.0 && place.y >= -tile.y - 1e-4, "{place:?}");
                        } else {
                            assert_eq!(place.y, 0.0);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_streak_followed_across_a_jump_moves_by_velocity_times_step() {
        let tile = Vec3::new(8.0, 6.0, 8.0);
        let camera = Vec3::new(0.0, 4.0, 0.0);
        let start = 0.79;
        let step = 0.02;
        for layers in [1, 2] {
            let velocity =
                if layers == 2 { Vec3::new(5.0, -9.0, 4.0) } else { Vec3::new(5.0, 0.0, 4.0) };
            let shower = Shower { count: 1, tile, layers, length: 0.7, width: 0.03, velocity };
            let before = shower.place(camera, start);
            let after = shower.place(camera, start + step);
            let moved = after - before;
            let expected = velocity * step;
            assert!(moved.x.abs() > tile.x / 2.0, "the step must cross a jump: {moved:?}");
            let around = |delta: f32, tile: f32| {
                let rest = delta.rem_euclid(tile);
                rest.min(tile - rest)
            };
            let difference = moved - expected;
            assert!(around(difference.x, tile.x) < 1e-3, "{moved:?} against {expected:?}");
            assert!(around(difference.z, tile.z) < 1e-3, "{moved:?} against {expected:?}");
            if layers == 2 {
                assert!(around(difference.y, tile.y) < 1e-3, "{moved:?} against {expected:?}");
            }
        }
    }

    #[test]
    fn moving_the_camera_without_time_moves_the_mesh_by_whole_tiles() {
        let shower = shower(2, Vec3::new(3.7, -8.3, 1.9));
        let seconds = 1234.5;
        let first = shower.place(Vec3::new(1.0, 4.0, 2.0), seconds);
        let cameras = [
            Vec3::new(2.3, 4.0, 5.7),
            Vec3::new(-999.9, 4.0, 321.123),
            Vec3::new(1000.0, 4.0, -1000.0),
        ];
        for camera in cameras {
            let moved = shower.place(camera, seconds) - first;
            for (value, tile) in
                [(moved.x, shower.tile.x), (moved.y, shower.tile.y), (moved.z, shower.tile.z)]
            {
                let whole = value / tile;
                assert!(
                    (whole - whole.round()).abs() < 1e-3,
                    "{moved:?} is not a whole number of {tile} metre tiles"
                );
            }
        }
    }
}
