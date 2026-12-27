//! Which cells of the ground show as two large triangles, because it has no bump there.

use benskin_sim::relief::Relief;
use bevy::prelude::*;

/// Cells on each side of a block that needs only two triangles where the ground is level. The last
/// one is a cell.
const LEVEL_BLOCKS: [u32; 3] = [4, 2, 1];

/// Some cells that show as two triangles: a square, from its first corner and with this many cells on
/// each side.
pub(super) struct Block {
    corner: u32,
    pub(super) side: u32,
}

impl Block {
    pub(super) fn triangles(&self, columns: u32) -> [[u32; 3]; 2] {
        let &Self { corner, side } = self;
        let (beside, next) = (corner + side, corner + side * columns);
        [[corner, next, beside], [beside, next, next + side]]
    }

    /// Puts the corners inside it on its two triangles.
    pub(super) fn flatten(&self, corners: &mut [Vec3], columns: u32) {
        let [[first, next, beside], [.., last]] = self.triangles(columns);
        let [first, next, beside, last] =
            [first, next, beside, last].map(|at| corners[at as usize].y);
        let share = |cells: u32| cells as f32 / self.side as f32;
        for row in 0..=self.side {
            for column in 0..=self.side {
                let (right, along) = (share(column), share(row));
                corners[(self.corner + row * columns + column) as usize].y =
                    if row + column <= self.side {
                        first + (beside - first) * right + (next - first) * along
                    } else {
                        last + (next - last) * (1.0 - right) + (beside - last) * (1.0 - along)
                    };
            }
        }
    }
}

/// All cells, as one block where many have no bump, the largest blocks first. The corners between them
/// stay on straight lines, so no gap opens. On a hill, they are less than a centimetre from it. `None`
/// where the cells do not fit into blocks.
pub(super) fn blocks(
    relief: &Relief,
    middle: (f32, f32),
    corners: &[Vec3],
    columns: u32,
) -> Option<Vec<Block>> {
    let cells = (columns - 1, corners.len() as u32 / columns - 1);
    let fits = |cells: u32| cells.is_multiple_of(LEVEL_BLOCKS[0]);
    if !fits(cells.0) || !fits(cells.1) {
        return None;
    }
    let smooth: Vec<bool> =
        corners.iter().map(|at| at.y == relief.lifted(middle.0 + at.x, middle.1 + at.z)).collect();
    let is_smooth = |first: u32, side: u32| {
        let mut rows = (0..=side).map(|row| (first + row * columns) as usize);
        rows.all(|at| smooth[at..=at + side as usize].iter().all(|smooth| *smooth))
    };
    let mut found = Vec::new();
    let mut done = vec![false; corners.len()];
    for side in LEVEL_BLOCKS {
        for row in (0..cells.1).step_by(side as usize) {
            for column in (0..cells.0).step_by(side as usize) {
                let corner = row * columns + column;
                if done[corner as usize] || !(side == 1 || is_smooth(corner, side)) {
                    continue;
                }
                for row in 0..side {
                    let from = (corner + row * columns) as usize;
                    done[from..from + side as usize].fill(true);
                }
                found.push(Block { corner, side });
            }
        }
    }
    Some(found)
}
