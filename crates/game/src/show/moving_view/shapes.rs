//! Rounded surfaces, with their colours in their corners, as for the town. So whatever is built from
//! them shares its material.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::finish::PLACE;

/// Strips of inner tube hold every load.
const RUBBER: Color = Color::srgb(0.10, 0.09, 0.09);
/// Width of a strip of rubber, and how far it lies above what it holds, in metres.
const STRIP: f32 = 0.028;
const ABOVE: f32 = 0.005;

/// The outline of a box with round corners, from this half size: each point and where it looks.
fn outline(half: Vec2, radius: f32, above: f32) -> Vec<(Vec2, Vec2)> {
    const BENDS: u8 = 4;
    let corners = [Vec2::ONE, Vec2::new(-1.0, 1.0), Vec2::NEG_ONE, Vec2::new(1.0, -1.0)];
    let mut around = Vec::new();
    for (quarter, side) in (0u8..).zip(corners) {
        for bend in 0..=BENDS {
            let turn = (f32::from(quarter) + f32::from(bend) / f32::from(BENDS)) * FRAC_PI_2;
            let out = Vec2::from_angle(turn);
            around.push((side * (half - radius) + out * (radius + above), out));
        }
    }
    around
}

/// Surfaces that become one mesh.
#[derive(Default)]
pub(super) struct Shape {
    pub(super) corners: Vec<Vec3>,
    pub(super) normals: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
}

impl Shape {
    /// Four corners in turn, seen from outside, each with its normal.
    pub(super) fn face(&mut self, four: [(Vec3, Vec3); 4], color: Color) {
        let [red, green, blue, _] = color.to_linear().to_f32_array();
        for at in [0, 1, 2, 0, 2, 3] {
            // At the middle of an end, two of the four are the same.
            self.corners.push(four[at].0);
            self.normals.push(four[at].1);
            // No opacity: the shader reads it as "plain".
            self.colors.push([red, green, blue, 0.0]);
        }
    }

    pub(super) fn add(&mut self, other: &Self, place: Transform) {
        self.corners.extend(other.corners.iter().map(|&it| place.transform_point(it)));
        self.normals.extend(other.normals.iter().map(|&it| place.rotation * it));
        self.colors.extend(&other.colors);
    }

    /// A box with round edges. `cells` says how many stripes each side has, and `color` gives the
    /// colour of the cell with these numbers.
    pub(super) fn rounded(
        size: Vec3,
        radius: f32,
        (steps, cells): (u8, UVec3),
        color: impl Fn(Vec3, UVec2) -> Color,
    ) -> Self {
        let half = size / 2.0;
        let inner = half - radius;
        let marks = |side: usize| {
            let (inner, count) = (inner[side], cells[side].max(1));
            let bends = (1..=steps).map(|step| {
                let turn = f32::from(step) / f32::from(steps) * PI / 4.0;
                inner + radius * turn.tan()
            });
            let bends: Vec<f32> = bends.collect();
            let flat = (0..=count).map(|at| inner * (2.0 * at as f32 / count as f32 - 1.0));
            let low = bends.iter().rev().map(|at| -at);
            low.chain(flat).chain(bends.iter().copied()).collect::<Vec<f32>>()
        };
        let mut shape = Self::default();
        for (out, across, up) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
            for side in [1.0, -1.0] {
                let corner = |one: f32, other: f32| {
                    let mut at = Vec3::ZERO;
                    at[out] = side * half[out];
                    at[across] = one;
                    at[up] = other;
                    let core = at.clamp(-inner, inner);
                    let normal = (at - core).normalize_or_zero();
                    (core + normal * radius, normal)
                };
                let (ones, others) = (marks(across), marks(up));
                for (x, one) in ones.windows(2).enumerate() {
                    for (y, other) in others.windows(2).enumerate() {
                        let mut four = [
                            corner(one[0], other[0]),
                            corner(one[1], other[0]),
                            corner(one[1], other[1]),
                            corner(one[0], other[1]),
                        ];
                        if side < 0.0 {
                            four.reverse();
                        }
                        let number = UVec2::new(x as u32, y as u32);
                        shape.face(four, color((four[0].0 + four[2].0) / 2.0, number));
                    }
                }
            }
        }
        shape
    }

    /// A plain one.
    pub(super) fn plain(size: Vec3, radius: f32, color: Color) -> Self {
        Self::rounded(size, radius, (1, UVec3::ONE), |_, _| color)
    }

    /// Turns a line of points, each with its place along `x` and its distance from it, around `x`.
    pub(super) fn turned(line: &[Vec2], sides: u16, color: impl Fn(usize, f32) -> Color) -> Self {
        let mut shape = Self::default();
        let slope = |at: usize| {
            let along = line[(at + 1).min(line.len() - 1)] - line[at.saturating_sub(1)];
            Vec2::new(-along.y, along.x).normalize_or_zero()
        };
        for at in 0..line.len() - 1 {
            for side in 0..sides {
                let corner = |at: usize, side: u16| {
                    let turn = f32::from(side) / f32::from(sides) * TAU;
                    let round = |it: Vec2| Vec3::new(it.x, it.y * turn.cos(), it.y * turn.sin());
                    (round(line[at]), round(slope(at)))
                };
                let four = [
                    corner(at, side),
                    corner(at, side + 1),
                    corner(at + 1, side + 1),
                    corner(at + 1, side),
                ];
                shape.face(four, color(at, (f32::from(side) + 0.5) / f32::from(sides)));
            }
        }
        shape
    }

    /// A strip of rubber around `x`, which lies on a box with round edges of this half height and
    /// half depth.
    pub(super) fn strip(x: f32, half: Vec2, radius: f32) -> Self {
        let around = outline(half, radius, ABOVE);
        let mut shape = Self::default();
        for (at, &from) in around.iter().enumerate() {
            let to = around[(at + 1) % around.len()];
            let corner = |(at, out): (Vec2, Vec2), side: f32| {
                (Vec3::new(x + side * STRIP / 2.0, at.x, at.y), Vec3::new(0.0, out.x, out.y))
            };
            shape.face(
                [corner(from, 1.0), corner(from, -1.0), corner(to, -1.0), corner(to, 1.0)],
                RUBBER,
            );
        }
        shape
    }

    /// A band around `y`, of this size, with round corners seen from above.
    pub(super) fn band(size: Vec3, radius: f32, color: Color) -> Self {
        let around = outline(size.xz() / 2.0, radius, 0.0);
        let mut shape = Self::default();
        for (at, &from) in around.iter().enumerate() {
            let to = around[(at + 1) % around.len()];
            let corner = |(at, out): (Vec2, Vec2), side: f32| {
                (Vec3::new(at.x, side * size.y / 2.0, at.y), Vec3::new(out.x, 0.0, out.y))
            };
            shape.face(
                [corner(from, -1.0), corner(from, 1.0), corner(to, 1.0), corner(to, -1.0)],
                color,
            );
        }
        shape
    }

    pub(super) fn mesh(self) -> Mesh {
        let count = self.corners.len();
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_indices(Indices::U32((0..count as u32).collect()))
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_attribute(PLACE, vec![[0.0f32; 2]; count])
    }
}
