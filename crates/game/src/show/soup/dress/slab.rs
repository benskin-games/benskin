//! A part that is a box, whichever way it leans.

use bevy::prelude::*;

use super::super::Part;

/// A box of one colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in super::super) struct Slab {
    pub(in super::super) middle: Vec3,
    /// Where its three sides point to, from its thinnest to its longest.
    pub(in super::super) ways: [Vec3; 3],
    /// Half of its size along each of them, in metres.
    pub(in super::super) half: [f32; 3],
    /// Linear red, green, blue and opacity.
    pub(super) color: [f32; 4],
}

impl Slab {
    pub(super) fn of(part: &Part) -> Option<Self> {
        if part.triangles.len() == 12 { Self::around(part) } else { None }
    }

    /// The box around a part whose faces look along three directions. Some of the faces may be missing.
    pub(in super::super) fn around(part: &Part) -> Option<Self> {
        let mut ways: Vec<Vec3> = Vec::with_capacity(3);
        for way in part.triangles.iter().map(|it| it.cross().normalize_or_zero()) {
            if ways.iter().all(|it| it.dot(way).abs() < 0.7) {
                ways.push(way);
            }
        }
        let ways: [Vec3; 3] = ways.try_into().ok()?;
        let is_square = (0..3).all(|at| ways[at].dot(ways[(at + 1) % 3]).abs() < 0.02);
        if !is_square {
            return None;
        }
        let corners = || part.triangles.iter().flat_map(|it| it.corners);
        let mut sides = ways.map(|way| {
            let (low, high) = corners()
                .map(|it| it.dot(way))
                .fold((f32::MAX, f32::MIN), |(low, high), at| (low.min(at), high.max(at)));
            (way, (high - low) / 2.0, low.midpoint(high))
        });
        let middle = sides.iter().map(|(way, _, at)| *way * *at).sum();
        sides.sort_by(|one, other| one.1.total_cmp(&other.1));
        Some(Self {
            middle,
            ways: sides.map(|it| it.0),
            half: sides.map(|it| it.1),
            color: part.triangles[0].color,
        })
    }

    /// Whether its sides point straight up and to the sides.
    pub(super) fn is_upright(&self) -> bool {
        self.ways.iter().all(|way| way.y.abs() < 0.01 || way.y.abs() > 0.99)
    }

    /// Half of its size along this direction of the world, when it is upright.
    pub(super) fn half_along(&self, way: Vec3) -> f32 {
        (0..3).map(|at| self.half[at] * self.ways[at].dot(way).abs()).sum()
    }

    pub(super) fn top(&self) -> f32 {
        self.middle.y + self.half_along(Vec3::Y)
    }

    pub(super) fn foot(&self) -> f32 {
        self.middle.y - self.half_along(Vec3::Y)
    }

    fn shade(&self) -> Srgba {
        Srgba::from(LinearRgba::from_f32_array(self.color))
    }

    /// Whether it is as dark as the inside of a house.
    pub(super) fn is_dark(&self) -> bool {
        let shade = self.shade();
        shade.red.max(shade.green).max(shade.blue) < 0.3
    }

    pub(super) fn is_grey(&self) -> bool {
        let shade = self.shade();
        let (most, least) = (
            shade.red.max(shade.green).max(shade.blue),
            shade.red.min(shade.green).min(shade.blue),
        );
        1.0 - least / most.max(1e-3) < 0.16
    }

    /// The colour of red earth, of bricks or of a rusty sheet.
    pub(super) fn is_earth(&self) -> bool {
        let shade = self.shade();
        shade.red > 0.45
            && shade.red > 1.35 * shade.green
            && shade.green > 1.15 * shade.blue
            && shade.green > 0.4 * shade.red
    }
}
