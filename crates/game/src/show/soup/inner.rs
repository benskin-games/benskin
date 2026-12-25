//! The far look of a house is always drawn, also behind its nearer looks. Two faces at the same place
//! take turns from one picture to the next, so the far one stands a little inside.

use std::collections::HashMap;

use bevy::prelude::*;

use super::{Part, SAME, Soup, Spare};

/// How far inside, in metres. The curve of `soft.rs` takes less than this off an edge, and the waves
/// of a sheet go less than this under the flat one of the file.
const DEPTH: f32 = 0.02;
/// Each side of a thin part goes in by this share of its thickness at most, or a pole would be gone.
const SHARE: f32 = 0.25;
/// A face that looks up more than this may go down through its part: 1 is straight up. Nobody sees
/// the far look of a roof from below.
const UP: f32 = 0.3;

impl Soup {
    /// [`Soup::simpler`] for the look that is always drawn.
    pub(crate) fn simpler_inside(&self, most: usize, spare: Spare) -> Self {
        let inner = self.parts().iter().flat_map(|part| shrunk(part).triangles).collect();
        Self(inner).simpler(most, spare)
    }
}

/// The same part with each of its faces moved in.
fn shrunk(part: &Part) -> Part {
    let name = |corner: Vec3| (corner / SAME).round().as_ivec3();
    let corners = || part.triangles.iter().flat_map(|it| it.corners);
    let depth = |normal: Vec3| {
        if normal.y > UP {
            return DEPTH;
        }
        let along = || corners().map(|corner| corner.dot(normal));
        let thick = along().fold(f32::MIN, f32::max) - along().fold(f32::MAX, f32::min);
        DEPTH.min(SHARE * thick)
    };
    // The faces around each corner, and how far each of them goes in.
    let mut faces: Vec<(Vec3, f32)> = Vec::new();
    let mut around: HashMap<IVec3, Vec<usize>> = HashMap::new();
    for triangle in &part.triangles {
        let normal = triangle.cross().normalize_or_zero();
        let known = faces.iter().position(|it| it.0.dot(normal) > 0.9999);
        let face = known.unwrap_or_else(|| {
            faces.push((normal, depth(normal)));
            faces.len() - 1
        });
        for corner in triangle.corners {
            let its = around.entry(name(corner)).or_default();
            if !its.contains(&face) {
                its.push(face);
            }
        }
    }
    let moved = |corner: Vec3| {
        let its = &around[&name(corner)];
        let mut step = Vec3::ZERO;
        // The first round is exact for a box. The others are for edges that are not square.
        for &face in its.iter().cycle().take(4 * its.len()) {
            let (normal, depth) = faces[face];
            step -= normal * (step.dot(normal) + depth).max(0.0);
        }
        corner + step.clamp_length_max(2.0 * DEPTH)
    };
    let mut new = part.triangles.clone();
    for triangle in &mut new {
        triangle.corners = triangle.corners.map(moved);
    }
    Part::new(new)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [f32; 4] = [1.0; 4];
    const ALL: Spare = Spare::Small;

    fn size(soup: &Soup) -> Vec3 {
        soup.parts()[0].size()
    }

    #[test]
    fn every_face_of_a_wall_goes_in() {
        let wall = Soup::boxed(Vec3::Y, Vec3::new(6.0, 2.0, 0.2), WHITE);
        let inner = size(&wall.simpler_inside(12, ALL));
        assert!((inner - Vec3::new(5.96, 1.96, 0.16)).length() < 1e-4, "{inner}");
    }

    #[test]
    fn a_thin_pole_keeps_half_of_its_width() {
        let pole = Soup::boxed(Vec3::Y, Vec3::new(0.02, 2.0, 0.02), WHITE);
        let inner = size(&pole.simpler_inside(12, ALL));
        assert!((inner.x - 0.01).abs() < 1e-4 && (inner.z - 0.01).abs() < 1e-4, "{inner}");
    }

    #[test]
    fn a_thin_roof_goes_down_all_the_way() {
        let turn = Quat::from_rotation_x(0.3);
        let mut roof = Soup::default();
        let sheet = Soup::boxed(Vec3::ZERO, Vec3::new(1.0, 0.024, 3.0), WHITE);
        roof.add(&sheet, Transform::from_rotation(turn));
        let top = |soup: &Soup| {
            let corners = soup.0.iter().flat_map(|it| it.corners);
            corners.map(|it| it.dot(turn * Vec3::Y)).fold(f32::MIN, f32::max)
        };
        let up: Vec<_> = roof.simpler_inside(12, ALL).0;
        let up = Soup(up.into_iter().filter(|it| it.normals[0].y > 0.5).collect());
        assert!((top(&roof) - top(&up) - DEPTH).abs() < 1e-3);
    }
}
