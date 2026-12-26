//! The road that goes on behind the end of a map, so that a rider sees the way to the next town.
//! The bike never gets there: the gate takes it before.

use benskin_sim::{map::HALF_WIDTH, region::Gate, relief::Surface};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::Beyond;
use crate::ground_look::{PAINT, surface_color};

/// How far it goes, in metres. The haze hides its end.
const LENGTH: f32 = 480.0;
/// It bends this far to one side until there, in metres.
const BENDS: f32 = 90.0;
/// From one row of corners to the next, in metres.
const STEP: f32 = 10.0;
/// The land is level up to this far from its middle, and as wild as elsewhere from there on, in metres.
pub(super) const CUTTING: (f32, f32) = (30.0, 70.0);
/// The land lies this much under the road, in metres.
pub(super) const UNDER: f32 = 0.35;
/// Width of the earth beside the asphalt, in metres. It goes down into the land.
const SHOULDER: f32 = 3.5;
/// Length of a dash in the middle, and from one to the next, in metres.
const DASHES: (f32, f32) = (3.0, 9.0);
/// Nobody sees the dashes further away than this, in metres.
const LAST_DASH: f32 = 130.0;

/// One road, from the gate on.
pub(super) struct Road {
    from: Vec2,
    ahead: Vec2,
}

impl From<&Gate> for Road {
    fn from(gate: &Gate) -> Self {
        Self { from: gate.at.into(), ahead: -Vec2::from(gate.inwards) }
    }
}

impl Road {
    fn bend(along: f32) -> f32 {
        BENDS * (along / LENGTH).powi(2)
    }

    #[cfg(test)]
    pub(super) fn beside(&self) -> Vec2 {
        self.ahead.perp()
    }

    /// Its middle, this far from the gate.
    pub(super) fn point(&self, along: f32) -> Vec2 {
        self.from + self.ahead * along + self.ahead.perp() * Self::bend(along)
    }

    /// How far along it a place is, and how far from its middle. The bend is so wide that the shortest
    /// way is about straight across.
    pub(super) fn locate(&self, at: Vec2) -> (f32, f32) {
        let from = at - self.from;
        let along = from.dot(self.ahead);
        let near = along.clamp(0.0, LENGTH);
        let across = (from.dot(self.ahead.perp()) - Self::bend(near)).abs();
        (near, across.max((along - near).abs()))
    }

    /// The asphalt, the earth on both sides and the dashes.
    pub(super) fn mesh(&self, beyond: &Beyond) -> Mesh {
        let earth = surface_color(Surface::Dust).to_linear().to_f32_array();
        let asphalt = surface_color(Surface::Asphalt).to_linear().to_f32_array();
        let paint = PAINT.to_linear().to_f32_array();
        let edge = HALF_WIDTH + 0.4;
        let columns = [
            (-edge - SHOULDER, -2.0 * UNDER, earth),
            (-edge, 0.0, earth),
            (-HALF_WIDTH, 0.02, asphalt),
            (HALF_WIDTH, 0.02, asphalt),
            (edge, 0.0, earth),
            (edge + SHOULDER, -2.0 * UNDER, earth),
        ];
        let (mut corners, mut colors, mut order) = (Vec::new(), Vec::new(), Vec::new());
        let mut strip = |alongs: &[f32], columns: &[(f32, f32, [f32; 4])]| {
            let first = corners.len() as u32;
            let row = columns.len() as u32;
            for &along in alongs {
                let middle = self.point(along);
                let ahead = (self.point(along + 1.0) - middle).normalize_or_zero();
                let height = beyond.height(middle, along);
                for &(across, high, color) in columns {
                    let at = middle + ahead.perp() * across;
                    corners.push(Vec3::new(at.x, height + high, at.y));
                    colors.push(color);
                }
            }
            for step in 0..alongs.len() as u32 - 1 {
                for column in 0..row - 1 {
                    let a = first + step * row + column;
                    order.extend([a, a + 1, a + row, a + 1, a + row + 1, a + row]);
                }
            }
        };
        let rows: Vec<f32> =
            (0..=(LENGTH / STEP) as u16).map(|row| f32::from(row) * STEP).collect();
        strip(&rows, &columns);
        for dash in 0..(LAST_DASH / DASHES.1) as u16 {
            let from = f32::from(dash) * DASHES.1 + DASHES.0;
            strip(&[from, from + DASHES.0], &[(-0.07, 0.05, paint), (0.07, 0.05, paint)]);
        }
        let normals = vec![[0.0, 1.0, 0.0]; corners.len()];
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_indices(Indices::U32(order))
    }
}
