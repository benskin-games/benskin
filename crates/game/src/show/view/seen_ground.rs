//! How high the ground is that the camera sees. Its triangles are wide beside a road, so there it is
//! up to a hand higher or lower than the exact shape. What grows on it asks here.

use benskin_sim::{map::Area, relief::Relief};
use bevy::prelude::*;

use super::ground_mesh::near_grids;
use crate::ground::Piece;

/// A grid of corners, as a mesh near the camera shows it.
pub(super) struct Seen {
    pub(super) middle: (f32, f32),
    /// Places along `x` and along `z` around the middle.
    pub(super) columns: Vec<f32>,
    pub(super) rows: Vec<f32>,
    /// Row by row.
    pub(super) corners: Vec<Vec3>,
}

impl Seen {
    fn height(&self, x: f32, z: f32) -> Option<f32> {
        let (x, z) = (x - self.middle.0, z - self.middle.1);
        let cell = |places: &[f32], at: f32| {
            let after = places.partition_point(|&place| place <= at).min(places.len() - 1);
            let from = after.checked_sub(1)?;
            let share = (at - places[from]) / (places[after] - places[from]);
            (0.0..=1.0).contains(&share).then_some((from, share))
        };
        let (column, right) = cell(&self.columns, x)?;
        let (row, along) = cell(&self.rows, z)?;
        let corner = |right: usize, along: usize| {
            self.corners[(row + along) * self.columns.len() + column + right].y
        };
        // A cell is two triangles, which meet between these two corners.
        let (beside, next) = (corner(1, 0), corner(0, 1));
        Some(if right + along <= 1.0 {
            let first = corner(0, 0);
            first + (beside - first) * right + (next - first) * along
        } else {
            let last = corner(1, 1);
            last + (next - last) * (1.0 - right) + (beside - last) * (1.0 - along)
        })
    }
}

/// The ground of a part of the map, as the camera sees it up close.
pub(crate) struct SeenGround {
    streets: Vec<Seen>,
    /// The ground of the yards and of the banks, which has no bumps.
    yards: Relief,
}

impl SeenGround {
    /// The ground of the pieces that reach into `area`.
    pub(crate) fn within(relief: &Relief, pieces: &[Piece], area: &Area) -> Self {
        let here = pieces.iter().filter(|piece| piece.area().overlaps(area));
        let streets = here.flat_map(|&piece| near_grids(&relief.within(&piece.area()), piece));
        Self { streets: streets.collect(), yards: relief.within(area).smooth() }
    }

    pub(crate) fn height(&self, x: f32, z: f32) -> f32 {
        let street = self.streets.iter().find_map(|grid| grid.height(x, z));
        street.unwrap_or_else(|| self.yards.lifted(x, z) + self.yards.bed(x, z))
    }
}
