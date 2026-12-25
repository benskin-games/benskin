//! The shapes that the detail of a house is made of.

use bevy::prelude::*;

use super::super::Triangle;
use crate::finish::Stuff;

/// The way a wall looks, and what is to its right and up, seen from the street.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Wall {
    pub(super) out: Vec3,
    pub(super) right: Vec3,
}

impl Wall {
    pub(super) fn new(out: Vec3) -> Self {
        Self { out, right: Vec3::Y.cross(out).normalize_or(Vec3::X) }
    }

    /// The place this far to the right, up and out of the wall.
    pub(super) fn at(self, right: f32, up: f32, out: f32) -> Vec3 {
        self.right * right + Vec3::Y * up + self.out * out
    }
}

/// How the light falls on a surface, and what it is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Paint {
    pub(super) color: [f32; 4],
    pub(super) stuff: Stuff,
}

impl Paint {
    pub(super) fn new(color: Color, stuff: Stuff) -> Self {
        Self { color: color.to_linear().to_f32_array(), stuff }
    }

    /// The same, this many times as bright.
    pub(super) fn times(self, light: f32) -> Self {
        let [red, green, blue, opacity] = self.color;
        Self { color: [red * light, green * light, blue * light, opacity], ..self }
    }
}

/// New triangles.
#[derive(Default)]
pub(super) struct Pieces(pub(super) Vec<Triangle>);

impl Pieces {
    /// A flat face. Its corners go round it to the left, seen from where it shows.
    pub(super) fn face(&mut self, corners: [Vec3; 4], paint: Paint) {
        let [a, b, c, d] = corners;
        let normal = (c - a).cross(d - b).normalize_or_zero();
        self.bent_face(corners, [normal; 4], paint);
    }

    /// A face over which the light flows.
    pub(super) fn bent_face(&mut self, corners: [Vec3; 4], normals: [Vec3; 4], paint: Paint) {
        for at in [[0, 1, 2], [0, 2, 3]] {
            let new =
                Triangle::new(at.map(|it| corners[it]), at.map(|it| normals[it]), paint.color);
            self.0.push(Triangle { stuff: paint.stuff, is_known: true, ..new });
        }
    }

    /// A box with these half sides. Nobody sees its side `hidden`, so it has none there.
    pub(super) fn board(&mut self, middle: Vec3, half: [Vec3; 3], hidden: Vec3, paint: Paint) {
        for at in 0..3 {
            let (one, other) = (half[(at + 1) % 3], half[(at + 2) % 3]);
            for out in [half[at], -half[at]] {
                if out.normalize_or_zero().dot(hidden) > 0.9 {
                    continue;
                }
                let turns_left = one.cross(other).dot(out) > 0.0;
                let (one, other) = if turns_left { (one, other) } else { (other, one) };
                let at = middle + out;
                self.face(
                    [at - one - other, at + one - other, at + one + other, at - one + other],
                    paint,
                );
            }
        }
    }

    /// A box on a wall: how wide, how high and how thick it is, with its back at `at`.
    pub(super) fn on_a_wall(&mut self, wall: Wall, at: Vec3, size: Vec3, paint: Paint) {
        let half = [wall.right * size.x / 2.0, Vec3::Y * size.y / 2.0, wall.out * size.z / 2.0];
        self.board(at + half[2], half, -wall.out, paint);
    }
}
