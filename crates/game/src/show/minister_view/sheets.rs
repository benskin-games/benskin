//! Smooth shapes from rows of points. The surface looks to the side from which its rows go up while the
//! points of each row go to the right.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::soup::Soup;

/// Rows of points, each with the same number of them.
pub(super) type Rows = Vec<Vec<Vec3>>;

/// The surface through these points. The first point of a closed row is also its end. `color` gets the
/// row and the point where a square starts.
pub(super) fn surface(rows: &Rows, is_closed: bool, color: impl Fn(usize, usize) -> Color) -> Soup {
    let normals = normals(rows, is_closed);
    let long = rows.first().map_or(0, Vec::len);
    let squares = if is_closed { long } else { long.saturating_sub(1) };
    let (mut corners, mut directions, mut places) = (Vec::new(), Vec::new(), Vec::new());
    for row in 0..rows.len().saturating_sub(1) {
        for at in 0..squares {
            let next = (at + 1) % long;
            let square = [(row, at), (row, next), (row + 1, next), (row + 1, at)];
            for corner in [0, 1, 2, 0, 2, 3] {
                let (row_of, at_of) = square[corner];
                corners.push(rows[row_of][at_of]);
                directions.push(normals[row_of][at_of]);
                places.push(Vec2::new(row as f32, at as f32));
            }
        }
    }
    let order = (0..corners.len() as u32).collect();
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::MAIN_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, directions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, places)
        .with_inserted_indices(Indices::U32(order));
    let painted = |place: Vec2| {
        let square = (place + 0.5).as_uvec2();
        color(square.x as usize, square.y as usize).to_linear().to_f32_array()
    };
    Soup::read(&mesh, painted).unwrap_or_default()
}

/// Which way the surface looks at each point.
fn normals(rows: &Rows, is_closed: bool) -> Rows {
    let point = |row: usize, at: usize| {
        let points = &rows[row];
        let (last, long) = (points.len() - 1, points.len());
        let (before, after) = if is_closed {
            ((at + long - 1) % long, (at + 1) % long)
        } else {
            (at.saturating_sub(1), (at + 1).min(last))
        };
        let up = rows[(row + 1).min(rows.len() - 1)][at] - rows[row.saturating_sub(1)][at];
        (points[after] - points[before]).cross(up).normalize_or(Vec3::Y)
    };
    let of_row = |row: usize| (0..rows[row].len()).map(|at| point(row, at)).collect();
    (0..rows.len()).map(of_row).collect()
}

/// A sheet of cloth or a fin through these points, so thick to the side where it looks.
pub(super) fn sheet(rows: &Rows, thick: f32, color: Color) -> Soup {
    let normals = normals(rows, false);
    let last = rows.len() - 1;
    let both_sides = rows.iter().zip(&normals).enumerate().map(|(row, (points, normals))| {
        // Both sides meet at the first and at the last row.
        let thick = if row == 0 || row == last { 0.001 } else { thick };
        let outer = points.iter().zip(normals).map(|(point, normal)| point + normal * thick);
        outer.chain(points.iter().rev().copied()).collect()
    });
    surface(&both_sides.collect(), true, |_, _| color)
}

/// A round shape along a path: where each ring is, and how thick.
pub(super) fn tube(path: &[(Vec3, f32)], sides: u8, color: Color) -> Soup {
    let mut across = Vec3::ZERO;
    let last = path.len() - 1;
    let rows = path.iter().enumerate().map(|(at, &(middle, thick))| {
        let way = (path[(at + 1).min(last)].0 - path[at.saturating_sub(1)].0).normalize_or(Vec3::Y);
        across = across.reject_from(way).normalize_or(way.any_orthonormal_vector());
        let other = way.cross(across);
        let turn = |side: u8| TAU * f32::from(side) / f32::from(sides);
        let around = |side: u8| (across * turn(side).cos() + other * turn(side).sin()) * thick;
        (0..sides).map(|side| middle + around(side)).collect::<Vec<_>>()
    });
    let mut rows: Rows = rows.collect();
    // Both ends are closed.
    rows.insert(0, vec![path[0].0; usize::from(sides)]);
    rows.push(vec![path[last].0; usize::from(sides)]);
    surface(&rows, true, |_, _| color)
}

/// A ball around the origin, with this radius along each axis.
pub(super) fn ball(radii: Vec3, sides: u32, color: Color) -> Soup {
    let mesh = Sphere::new(1.0).mesh().uv(sides, sides / 2 + 1).scaled_by(radii);
    let color = color.to_linear().to_f32_array();
    Soup::read(&mesh, |_| color).unwrap_or_default()
}

/// The values at `at` on a smooth line through these keys. It never goes past a key.
pub(super) fn between<const N: usize>(keys: &[(f32, [f32; N])], at: f32) -> [f32; N] {
    let after = keys.partition_point(|key| key.0 <= at).clamp(1, keys.len() - 1);
    let (from, to) = (after - 1, after);
    let slope = |from: usize, value: usize| {
        (keys[from + 1].1[value] - keys[from].1[value]) / (keys[from + 1].0 - keys[from].0)
    };
    let slope_at = |key: usize, value: usize| {
        if key == 0 || key == keys.len() - 1 {
            return slope(key.min(keys.len() - 2), value);
        }
        let (one, other) = (slope(key - 1, value), slope(key, value));
        if one * other <= 0.0 { 0.0 } else { 2.0 * one * other / (one + other) }
    };
    let long = keys[to].0 - keys[from].0;
    let share = ((at - keys[from].0) / long).clamp(0.0, 1.0);
    std::array::from_fn(|value| {
        let (start, end) = (keys[from].1[value], keys[to].1[value]);
        let (leaves, arrives) = (slope_at(from, value) * long, slope_at(to, value) * long);
        let (two, three) = (share * share, share * share * share);
        (2.0 * three - 3.0 * two + 1.0) * start
            + (three - 2.0 * two + share) * leaves
            + (3.0 * two - 2.0 * three) * end
            + (three - two) * arrives
    })
}
