//! The beach and the sea: from far, beside the map, and out to the horizon.

use std::collections::BTreeMap;

use benskin_sim::{
    map::{Area, Map},
    water::{LEVEL, Waters},
};
use bevy::prelude::*;

use super::sheet::{BEACH, Corner, OUT, Sheet, sand, water};

/// How far the coast goes on at both sides of the map, and in how many pieces.
const COAST: (f32, u8) = (900.0, 30);
/// How far the ground beside the beach reaches back there, in metres.
const BACK: f32 = 70.0;
/// How far out and how far to each side the sea goes, in metres.
const SEA: (f32, f32) = (3_000.0, 2_600.0);

/// Whether the beach or the sea is in this square.
pub(super) fn is_coast(waters: &Waters, square: &Area) -> bool {
    waters.out_at_sea(square.low.0, square.high.1) > BEACH[0].0
        || waters.out_at_sea(square.high.0, square.high.1) > BEACH[0].0
}

/// Where the sea starts along `z`. The coast goes from the west to the east.
fn shore_at(waters: &Waters, x: f32) -> f32 {
    let shore = waters.shore();
    let after = shore.partition_point(|point| point.0 < x).clamp(1, shore.len() - 1);
    let (one, other) = (shore[after - 1], shore[after]);
    let share = ((x - one.0) / (other.0 - one.0)).clamp(0.0, 1.0);
    one.1 + (other.1 - one.1) * share
}

/// A stretch of the coast with few triangles.
pub(super) fn coast(waters: &Waters, area: &Area, sheets: &mut (Sheet, Sheet)) {
    let sides = [area.low.0, area.high.0].map(|x| (x, shore_at(waters, x)));
    let inside = |z: f32| z.clamp(area.low.1, area.high.1);
    let first = (f32::MIN, 0.0);
    let last = (f32::MAX, -4.0);
    let rows: Vec<_> = [first].into_iter().chain(BEACH).chain([last]).collect();
    let height = |away: f32| {
        let next = rows.iter().position(|row| row.0 > away).unwrap_or(rows.len() - 1).max(1);
        let ((one, low), (other, high)) = (rows[next - 1], rows[next]);
        if one == f32::MIN {
            return high.max(0.0);
        }
        low + (high - low) * ((away - one) / (other.min(16.0) - one)).clamp(0.0, 1.0)
    };
    for pair in rows.windows(2) {
        let [(left, at_left), (right, at_right)] = sides;
        let corners = [
            (left, inside(at_left + pair[0].0)),
            (left, inside(at_left + pair[1].0)),
            (right, inside(at_right + pair[1].0)),
            (right, inside(at_right + pair[0].0)),
        ];
        if corners[0].1 == corners[1].1 && corners[2].1 == corners[3].1 {
            continue;
        }
        let place = |(x, z): (f32, f32)| {
            let shore = if x == left { at_left } else { at_right };
            Vec3::new(x, height(z - shore), z)
        };
        if pair[0].0 < 7.0 {
            let slope = if pair[0].0 == f32::MIN { 0.0 } else { 0.1 };
            let normal = Vec3::new(0.0, 1.0, slope).normalize();
            sheets.0.add(corners.map(|it| sand(place(it), normal)));
        }
        if pair[0].0 >= 0.0 {
            sheets.1.add(corners.map(|it| {
                let at = place(it);
                water(waters, None, at.with_y(LEVEL), at.y)
            }));
        }
    }
}

/// A piece of the deep sea between two places along `x` and two along `z`.
fn open_sea([west, east]: [f32; 2], [north, south]: [f32; 2]) -> [Corner; 4] {
    [(west, north), (west, south), (east, south), (east, north)].map(|(x, z)| Corner {
        at: Vec3::new(x, LEVEL, z),
        normal: Vec3::Y,
        marks: Vec2::new(4.0, OUT.1),
        flow: Vec2::ZERO,
        place: Vec4::ZERO,
    })
}

/// The coast at both sides of the map and the sea to the horizon, and where the sea starts.
pub(super) fn beyond_the_coast(map: &Map) -> Option<(Sheet, Sheet, f32)> {
    let waters = &map.waters;
    if waters.shore().len() < 2 {
        return None;
    }
    let mut sheets = default();
    let on_the_coast = waters.squares().iter().filter(|square| is_coast(waters, square));
    let whole = on_the_coast.copied().reduce(Area::with)?;
    let ends = whole.high.1;
    let (long, count) = COAST;
    let step = long / f32::from(count);
    for piece in (0..count).map(f32::from) {
        for from in [whole.low.0 - (piece + 1.0) * step, whole.high.0 + piece * step] {
            let starts = shore_at(waters, from).min(shore_at(waters, from + step)) - BACK;
            let area = Area { low: (from, starts), high: (from + step, ends) };
            coast(waters, &area, &mut sheets);
        }
    }
    // The ground does not go equally far out everywhere: the open sea starts where it ends.
    let mut columns: BTreeMap<i32, Area> = BTreeMap::new();
    for square in waters.squares().iter().filter(|square| is_coast(waters, square)) {
        let column = columns.entry(square.low.0.round() as i32).or_insert(*square);
        *column = column.with(*square);
    }
    for column in columns.values().filter(|it| it.high.1 < ends) {
        sheets.1.add(open_sea([column.low.0, column.high.0], [column.high.1, ends]));
    }
    let (far, wide) = SEA;
    let columns = [-wide, -wide / 3.0, wide / 3.0, wide];
    for (rows, columns) in [ends, ends + 200.0, ends + far]
        .windows(2)
        .flat_map(|rows| columns.windows(2).map(move |columns| (rows, columns)))
    {
        sheets.1.add(open_sea([columns[0], columns[1]], [rows[0], rows[1]]));
    }
    Some((sheets.0, sheets.1, ends))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street;

    #[test]
    fn the_sea_has_no_hole_beyond_the_ground() {
        let map = street::map();
        let waters = &map.waters;
        let (_, sea, ends) = beyond_the_coast(&map).unwrap();
        let covers = |x: f32, z: f32| {
            sea.triangles.iter().any(|it| {
                let [one, two, three] = it.map(|corner| sea.corners[corner as usize].xz());
                let at = Vec2::new(x, z);
                let sides = [(one, two), (two, three), (three, one)]
                    .map(|(from, to)| (to - from).perp_dot(at - from));
                sides.iter().all(|it| *it >= 0.0) || sides.iter().all(|it| *it <= 0.0)
            })
        };
        let coast: Vec<_> = waters.squares().iter().filter(|it| is_coast(waters, it)).collect();
        for square in &coast {
            let x = square.middle().0;
            let mut z = square.high.1 + 1.0;
            while z < ends + 50.0 {
                let is_ground = coast.iter().any(|it| it.contains(x, z));
                assert!(is_ground || covers(x, z), "a hole at {x}, {z}");
                z += 7.0;
            }
        }
    }
}
