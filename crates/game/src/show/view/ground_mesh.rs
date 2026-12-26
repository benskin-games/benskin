//! The meshes of the ground, with less detail further away.

use benskin_sim::{
    map::{Area, Hill, Map},
    relief::Relief,
};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{ahead::Detailed, seen_ground::Seen};
use crate::{
    ground::{self, Grid, PIECE_LENGTH, Piece, Road, Stretch, YARD_CELLS},
    ground_look,
};

/// The light sees each slope of the ground this many times steeper than it is. The real slopes are
/// too gentle to show a hole.
const SHOWN_SLOPE: f32 = 8.0;
/// No slope looks steeper than this. A slope that turns away from the sun would look black.
pub(super) const STEEPEST_SHOWN: f32 = 0.45;
/// Up to this distance from the camera, in metres, a piece of ground shows all its detail. This is
/// just under the length of a piece, so two pieces do at most.
pub(super) const NEAR: f32 = 20.0;
/// Up to this distance, it shows its holes and bumps. Four pieces of a street do at most, with the
/// near ones.
pub(super) const MIDDLE: f32 = 40.0;
/// Further than the camera sees, in metres.
pub(super) const OUT_OF_SIGHT: f32 = 2_000.0;
/// The part of the road, on each side of the middle, that shows the triangles of the collider.
pub(super) const NEAR_ROAD: f32 = 3.0;
// Where the corners of the drawn ground are: distances from the middle of the street, in metres.
const NEAR_SIDES: [f32; 9] = [NEAR_ROAD, 3.5, 4.0, 5.0, 6.0, 8.0, 11.5, 19.0, 30.0];
/// The near sides, where another street leaves the main one. Sixteen cells, so that level ground there
/// becomes blocks: see [`LEVEL_BLOCKS`].
const NEAR_STREET: [f32; 17] = [
    NEAR_ROAD, 3.5, 4.0, 5.0, 6.0, 7.0, 8.0, 9.75, 11.5, 13.25, 15.0, 16.5, 19.0, 21.5, 24.0, 27.5,
    30.0,
];
const MIDDLE_COLUMNS: [f32; 14] =
    [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 11.5, 19.0, 30.0];
const MIDDLE_STREET: [f32; 19] = [
    0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 11.5, 13.25, 15.0, 16.5, 19.0, 21.5,
    24.0, 30.0,
];
// The same across the other streets.
const NEAR_OTHER: [f32; 15] =
    [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
const MIDDLE_OTHER: [f32; 10] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0];
const FAR_OTHER: [f32; 3] = [0.0, 4.0, 10.0];
const FAR_COLUMNS: [f32; 4] = [0.0, 4.5, 11.5, 30.0];
// Rows of cells along a piece.
const NEAR_SIDE_ROWS: u16 = 40;
const MIDDLE_ROWS: u16 = 17;
const MIDDLE_OTHER_ROWS: u16 = 12;
/// Cells on each side of a piece where the road can lie anywhere.
const MIDDLE_CROSSING: u16 = 20;
const FAR_ROWS: u16 = 2;
/// Cells on each side of a block that needs only two triangles where the ground is level. The last
/// one is a cell.
const LEVEL_BLOCKS: [u32; 3] = [4, 2, 1];
/// The same on a hill, beside the main street.
const HILL_STEP: f32 = 20.0;
/// Length of a cell of a stretch seen from far, in metres.
const FAR_STEP: f32 = 34.0;
// How far around a corner the light looks for the slope there: half a cell, in metres.
pub(super) const NEAR_REACH: f32 = 0.125;
const MIDDLE_REACH: f32 = 0.33;
const FAR_REACH: f32 = 2.5;
/// Height of the edge that hangs all around a mesh of the ground, in metres. It hides the gap
/// between two meshes that show a different amount of detail.
pub(super) const SKIRT: f32 = 0.6;

/// Which corners a mesh of the ground has, and how it looks.
struct Detail {
    /// Places along `x` around the middle of the mesh, in metres.
    columns: Vec<f32>,
    /// The same along `z`.
    rows: Vec<f32>,
    /// How far around a corner the light looks for the slope there.
    reach: f32,
    detailed: Detailed,
}

/// The ground around `middle`. The shader draws what covers it.
fn ground_mesh(relief: &Relief, middle: (f32, f32), detail: &Detail) -> Mesh {
    let &Detail { ref columns, ref rows, reach, .. } = detail;
    let Grid { mut corners, triangles, columns } = Grid::over(relief, middle, columns, rows);
    let mut triangles = without_smooth_cells(relief, middle, &corners, triangles, columns);
    let last_row = corners.len() as u32 - columns;
    let last_column = columns - 1;
    // Counter-clockwise from above.
    let edge: Vec<u32> = (0..last_row)
        .step_by(columns as usize)
        .chain(last_row..last_row + last_column)
        .chain((0..last_row).step_by(columns as usize).map(|row| last_row + last_column - row))
        .chain((1..=last_column).rev())
        .collect();
    let hanging = corners.len() as u32;
    let length = edge.len() as u32;
    corners.extend(
        edge.iter().map(|&top| corners[top as usize] - Vec3::Y * SKIRT).collect::<Vec<_>>(),
    );
    for (at, &top) in (0..length).zip(&edge) {
        let after = (at + 1) % length;
        let (next, low, next_low) = (edge[after as usize], hanging + at, hanging + after);
        triangles.extend([[top, low, next], [next, low, next_low]]);
    }

    let normals: Vec<_> = corners
        .iter()
        .map(|at| shown_normal(relief, middle.0 + at.x, middle.1 + at.z, reach))
        .collect();
    let marks: Vec<_> = corners
        .iter()
        .map(|at| ground_look::marks(relief, middle.0 + at.x, middle.1 + at.z))
        .collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, marks)
        .with_inserted_indices(Indices::U32(triangles.into_flattened()))
}

/// The same triangles, but two for each block of cells without any bump, the largest blocks first.
/// The corners between them stay on straight lines, so no gap opens. On a hill, they are less than a
/// centimetre from it.
fn without_smooth_cells(
    relief: &Relief,
    middle: (f32, f32),
    corners: &[Vec3],
    triangles: Vec<[u32; 3]>,
    columns: u32,
) -> Vec<[u32; 3]> {
    let cells = (columns - 1, corners.len() as u32 / columns - 1);
    let fits = |cells: u32| cells.is_multiple_of(LEVEL_BLOCKS[0]);
    if !fits(cells.0) || !fits(cells.1) {
        return triangles;
    }
    let smooth: Vec<bool> =
        corners.iter().map(|at| at.y == relief.lifted(middle.0 + at.x, middle.1 + at.z)).collect();
    let is_smooth = |first: u32, side: u32| {
        let mut rows = (0..=side).map(|row| (first + row * columns) as usize);
        rows.all(|at| smooth[at..=at + side as usize].iter().all(|smooth| *smooth))
    };
    let mut left = Vec::with_capacity(triangles.len());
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
                let (beside, next) = (corner + side, corner + side * columns);
                left.extend([[corner, next, beside], [beside, next, next + side]]);
            }
        }
    }
    left
}

/// Which way the ground seems to face, from its heights at `reach` metres on each side. It comes
/// from the shape and not from the triangles, so two meshes with the same reach meet without a
/// visible line. A hill is as steep as it is: only the bumps look steeper.
pub(super) fn shown_normal(relief: &Relief, x: f32, z: f32, reach: f32) -> Vec3 {
    let bump = |x: f32, z: f32| relief.height(x, z) - relief.lifted(x, z);
    let across = bump(x - reach, z) - bump(x + reach, z);
    let along = bump(x, z - reach) - bump(x, z + reach);
    let bumps = show_slope(Vec2::new(across, along) / (2.0 * reach));
    (bumps + bumps.y * hill_slope(relief, x, z)).normalize()
}

/// How the hills fall here towards `+x` and `+z` for each metre, along the ground.
fn hill_slope(relief: &Relief, x: f32, z: f32) -> Vec3 {
    let falls = |towards| -relief.steep(x, z, towards);
    Vec3::new(falls((1.0, 0.0)), 0.0, falls((0.0, 1.0)))
}

/// Which way ground seems to face, when it falls by `slope` towards `+x` and `+z` for each metre.
pub(crate) fn show_slope(slope: Vec2) -> Vec3 {
    let slope = slope * SHOWN_SLOPE;
    let shown = slope / (1.0 + (slope / STEEPEST_SHOWN).length_squared()).sqrt();
    Vec3::new(shown.x, 1.0, shown.y).normalize()
}

/// The same places on the left of the middle, from left to right.
fn left_of(right: &[f32]) -> Vec<f32> {
    right.iter().rev().map(|x| -x).collect()
}

/// The same places on both sides of the middle, from left to right.
fn on_both_sides(left: &[f32], right: &[f32]) -> Vec<f32> {
    let mut places = left_of(left);
    places.extend(right.iter().filter(|x| **x != 0.0));
    places
}

/// Rows of the same length, and one more at each end where the collider has one.
fn with_a_row_next_to_the_ends(cells: u16) -> Vec<f32> {
    let mut rows = ground::even(cells);
    let fine = ground::even(ground::ROWS);
    rows.insert(rows.len() - 1, fine[fine.len() - 2]);
    rows.insert(1, fine[1]);
    rows
}

/// The meshes of a piece, with less and less detail. The camera sees the ones for its distance.
fn details(road: Road) -> Vec<Detail> {
    let detail = |columns, rows, reach, detailed| Detail { columns, rows, reach, detailed };
    let Road::Main { left, right } = road else {
        // The corners of the near mesh are corners of the collider.
        let along = |cells| ground::even(cells);
        let near = on_both_sides(&NEAR_OTHER, &NEAR_OTHER);
        let middle = on_both_sides(&MIDDLE_OTHER, &MIDDLE_OTHER);
        let far = on_both_sides(&FAR_OTHER, &FAR_OTHER);
        let turned = |columns, rows| {
            if road == Road::Across { (rows, columns) } else { (columns, rows) }
        };
        let (near, near_rows) = if road == Road::Crossing {
            (along(ground::SIDE_CELLS), along(ground::SIDE_CELLS))
        } else {
            turned(near, along(ground::SIDE_CELLS))
        };
        let (middle, middle_rows) = if road == Road::Crossing {
            (along(MIDDLE_CROSSING), along(MIDDLE_CROSSING))
        } else {
            turned(middle, along(MIDDLE_OTHER_ROWS))
        };
        let (far, far_rows) = if road == Road::Crossing {
            (along(FAR_ROWS), along(FAR_ROWS))
        } else {
            turned(far, along(FAR_ROWS))
        };
        return vec![
            detail(near, near_rows, NEAR_REACH, Detailed::All),
            detail(middle, middle_rows, MIDDLE_REACH, Detailed::Shape),
            detail(far, far_rows, FAR_REACH, Detailed::Outline),
        ];
    };
    let near_road = ground::columns().into_iter().filter(|x| x.abs() <= NEAR_ROAD).collect();
    let near = |street| if street { &NEAR_STREET[..] } else { &NEAR_SIDES[..] };
    let near_rows = ground::even(NEAR_SIDE_ROWS);
    let middle = |street| if street { &MIDDLE_STREET[..] } else { &MIDDLE_COLUMNS[..] };
    vec![
        detail(near_road, ground::even(ground::ROWS), NEAR_REACH, Detailed::All),
        detail(left_of(near(left)), near_rows.clone(), NEAR_REACH, Detailed::All),
        detail(near(right).to_vec(), near_rows, NEAR_REACH, Detailed::All),
        detail(
            on_both_sides(middle(left), middle(right)),
            // The heights of the last row fit the next piece, and only there.
            with_a_row_next_to_the_ends(MIDDLE_ROWS),
            MIDDLE_REACH,
            Detailed::Shape,
        ),
        detail(
            on_both_sides(&FAR_COLUMNS, &FAR_COLUMNS),
            ground::even(FAR_ROWS),
            FAR_REACH,
            Detailed::Outline,
        ),
    ]
}

/// The meshes of a piece of ground, in the order of its details.
pub(super) fn piece_meshes(relief: &Relief, piece: Piece) -> Vec<(Mesh, Detailed)> {
    let details = details(piece.road);
    details
        .iter()
        .map(|detail| (ground_mesh(relief, piece.middle, detail), detail.detailed))
        .collect()
}

/// These pieces with their ruts and holes in one mesh, around `middle`.
pub(super) fn shaped_mesh(relief: &Relief, pieces: &[Piece], middle: (f32, f32)) -> Mesh {
    let shapes = pieces.iter().flat_map(|&piece| {
        let relief = relief.within(&piece.area());
        let away = Vec3::new(piece.middle.0 - middle.0, 0.0, piece.middle.1 - middle.1);
        let shapes = details(piece.road).into_iter().filter(|it| it.detailed == Detailed::Shape);
        shapes
            .map(move |detail| ground_mesh(&relief, piece.middle, &detail).translated_by(away))
            .collect::<Vec<_>>()
    });
    let whole = shapes.reduce(|mut whole, shape| {
        // All of them have the same attributes, so merging them cannot fail.
        let _ = whole.merge(&shape);
        whole
    });
    whole.unwrap_or_else(|| {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
    })
}

/// The corners of the meshes that the camera sees up close.
pub(super) fn near_grids(relief: &Relief, piece: Piece) -> Vec<Seen> {
    let near = details(piece.road).into_iter().filter(|it| it.detailed == Detailed::All);
    near.map(|Detail { columns, rows, .. }| {
        let Grid { corners, .. } = Grid::over(relief, piece.middle, &columns, &rows);
        Seen { middle: piece.middle, columns, rows, corners }
    })
    .collect()
}

/// A stretch as the camera sees it before its pieces exist: one mesh with little detail.
pub(super) fn far_mesh(relief: &Relief, stretch: &Stretch) -> Mesh {
    let area = stretch.area();
    let (width, length) = area.size();
    let middle = area.middle();
    if !stretch.is_main() {
        // Two triangles are enough on level ground, and a hill needs its shape.
        let ends = |length: f32| {
            let cells = if relief.is_hilly(&area) { (length / HILL_STEP).ceil() as u16 } else { 1 };
            even_over(length, cells)
        };
        // The other streets are never shown like this near the bike, and houses hide most of
        // them: from there, nobody sees that they are not level.
        let detail = Detail {
            columns: ends(width),
            rows: ends(length),
            reach: FAR_REACH,
            detailed: Detailed::Outline,
        };
        return ground_mesh(&relief.smooth(), middle, &detail);
    }
    let cells = (length / FAR_STEP).round().max(1.0) as u16;
    let rows = even_over(length, cells);
    let columns = on_both_sides(&FAR_COLUMNS, &FAR_COLUMNS);
    let detail = Detail { columns, rows, reach: FAR_REACH, detailed: Detailed::Outline };
    ground_mesh(&relief.within(&area), middle, &detail)
}

/// The borders of this many cells of the same length, around their middle.
fn even_over(length: f32, cells: u16) -> Vec<f32> {
    (0..=cells).map(|cell| length * (f32::from(cell) / f32::from(cells) - 0.5)).collect()
}

/// The squares on level ground, by their middle, row by row. Those on the hills come from
/// [`hill_looks`].
pub(super) fn off_the_hills(map: &Map, squares: &[(f32, f32)]) -> Vec<(f32, f32)> {
    squares.iter().copied().filter(|&middle| hill_under(middle, map).is_none()).collect()
}

/// These squares on each hill, around its middle: with their shape, and as they look from far. Yards
/// and streets change at the same distance, so their corners always meet: else the sky shows between
/// the two.
pub(super) fn hill_looks(
    relief: &Relief,
    map: &Map,
    squares: &[(f32, f32)],
) -> Vec<((f32, f32), [Mesh; 2])> {
    let on = |(number, hill): (usize, &Hill)| {
        let own = squares.iter().copied().filter(|&it| hill_under(it, map) == Some(number));
        let own: Vec<_> = own.collect();
        let (x, z) = hill.middle;
        let looks = [YARD_CELLS, 1].map(|cells| {
            let (corners, triangles) = ground::smooth_grid(relief, &own, cells);
            level(relief, corners, triangles).translated_by(-Vec3::new(x, 0.0, z))
        });
        (!own.is_empty()).then_some((hill.middle, looks))
    };
    map.hills.iter().enumerate().filter_map(on).collect()
}

/// The number of the first hill that lifts this square of the ground.
fn hill_under(middle: (f32, f32), map: &Map) -> Option<usize> {
    let half = PIECE_LENGTH / 2.0;
    let square = Area::around(middle, (half, half));
    map.hills.iter().position(|hill| hill.touches(&square))
}

/// Pieces of streets, or yards, without a hanging edge and without bumps, by their middle, row by row.
pub(super) fn level_mesh(relief: &Relief, squares: &[(f32, f32)]) -> Mesh {
    let (corners, triangles) = ground::smooth_grid(relief, squares, YARD_CELLS);
    level(relief, corners, triangles)
}

pub(super) fn level(relief: &Relief, corners: Vec<Vec3>, triangles: Vec<[u32; 3]>) -> Mesh {
    let marks = corners.iter().map(|at| ground_look::marks(relief, at.x, at.z)).collect();
    let up = |at: &Vec3| (Vec3::Y + hill_slope(relief, at.x, at.z)).normalize();
    let normals = corners.iter().map(up).collect();
    earth_mesh(corners, normals, marks, triangles)
}

/// A mesh for the material of the ground: which way each corner looks, and its marks.
pub(crate) fn earth_mesh(
    corners: Vec<Vec3>,
    normals: Vec<Vec3>,
    marks: Vec<[f32; 2]>,
    triangles: Vec<[u32; 3]>,
) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, marks)
        .with_inserted_indices(Indices::U32(triangles.into_flattened()))
}
