//! Shapes that the game makes itself, ring by ring: a tube, a cone, a shell. A file holds few sides,
//! to stay small. These have as many as a level can show.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{Soup, Triangle};
use crate::{finish::Stuff, smooth};

/// Two faces that turn more than this from one to the next meet at a sharp edge, in radians. Even a
/// tube of five sides looks round.
const SHARP: f32 = 1.3;

/// The corners around a shape at one place of its length.
pub(crate) type Ring = Vec<Vec3>;

/// The colour of a shape, and what it is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Skin(pub(crate) Color, pub(crate) Stuff);

/// A ring around `middle` that looks along `way`, with these half sizes: along `z`, and across it. A
/// `corner` of 2 gives an ellipse, and a larger one a square with round corners.
pub(crate) fn ring(middle: Vec3, way: Vec3, half: Vec2, corner: f32, sides: u8) -> Ring {
    let up = Vec3::Z.cross(way).normalize_or(Vec3::Y);
    (0..sides)
        .map(|side| {
            let turn = Vec2::from_angle(TAU * f32::from(side) / f32::from(sides));
            let away = turn.abs().powf(corner).element_sum().powf(-1.0 / corner);
            let at = turn * away * half;
            middle + Vec3::Z * at.x + up * at.y
        })
        .collect()
}

impl Soup {
    /// The skin over rings that follow each other, closed at the last one. The
    /// first one is open, for something always hides it.
    pub(crate) fn over(rings: &[Ring], Skin(color, stuff): Skin) -> Self {
        let mut corners: Vec<[Vec3; 3]> = Vec::new();
        for pair in rings.windows(2) {
            let (low, high) = (&pair[0], &pair[1]);
            for at in 0..low.len().min(high.len()) {
                let next = (at + 1) % low.len();
                corners.push([low[at], high[at], low[next]]);
                corners.push([low[next], high[at], high[next]]);
            }
        }
        if let Some(last) = rings.last() {
            corners.extend(last.windows(2).skip(1).map(|side| [last[0], side[1], side[0]]));
        }
        let normals = smooth::normals(&corners, |_| SHARP);
        let color = color.to_linear().to_f32_array();
        let triangles = corners.into_iter().zip(normals).map(|(corners, normals)| Triangle {
            stuff,
            // Or the game would guess what a plain part is made of.
            is_known: stuff == Stuff::Plain,
            ..Triangle::new(corners, normals, color)
        });
        Self(triangles.filter(|it| it.cross() != Vec3::ZERO).collect())
    }

    /// A tube along these places, which lie in one plane with `x` and `y`, each with its radius.
    pub(crate) fn tube(path: &[(Vec3, f32)], sides: u8, skin: Skin) -> Self {
        let rings: Vec<Ring> = (0..path.len())
            .map(|step| {
                let (at, radius) = path[step];
                let (last, next) = (step.saturating_sub(1), (step + 1).min(path.len() - 1));
                let way = path[next].0 - path[last].0;
                ring(at, way, Vec2::splat(radius), 2.0, sides)
            })
            .collect();
        Self::over(&rings, skin)
    }

    /// Adds another one where it is.
    pub(crate) fn join(&mut self, other: Self) {
        self.0.extend(other.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GREY: Skin = Skin(Color::WHITE, Stuff::Steel);

    #[test]
    fn a_tube_looks_outwards_and_round_with_five_sides() {
        let tube = Soup::tube(&[(Vec3::ZERO, 1.0), (Vec3::Y * 4.0, 1.0)], 5, GREY);
        assert_eq!(tube.len(), 5 * 2 + 3);
        for triangle in &tube.0 {
            let away = triangle.corners.iter().sum::<Vec3>() / 3.0 - Vec3::Y * 2.0;
            assert!(triangle.cross().dot(away) > 0.0, "{triangle:?}");
            let is_an_end = triangle.cross().normalize().y.abs() > 0.9;
            for (corner, normal) in triangle.corners.iter().zip(triangle.normals) {
                let out = Vec3::new(corner.x, 0.0, corner.z).normalize();
                assert!(is_an_end || out.dot(normal) > 0.99, "{corner} looks to {normal}");
            }
        }
    }

    #[test]
    fn a_tube_that_bends_keeps_its_width() {
        let path = [Vec3::ZERO, Vec3::Y, Vec3::new(1.0, 2.0, 0.0), Vec3::new(2.0, 2.0, 0.0)];
        let tube = Soup::tube(&path.map(|at| (at, 0.1)), 8, GREY);
        let near =
            |corner: Vec3| path.iter().map(|at| at.distance(corner)).fold(f32::MAX, f32::min);
        let far = tube.0.iter().flat_map(|it| it.corners).map(near).fold(0.0, f32::max);
        assert!((far - 0.1).abs() < 1e-3, "{far}");
    }
}
