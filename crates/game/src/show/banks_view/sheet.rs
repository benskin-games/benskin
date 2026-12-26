//! The meshes of the banks and of the water.

use std::collections::BTreeSet;

use benskin_sim::{
    map::{Area, Map},
    water::{Bridge, BridgeKind, Cell, LEVEL, Reach, River, Waters},
};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// Earth is wet up to the second height, and soaked under the first one.
const WET: (f32, f32) = (-0.62, -0.25);
/// Wet sand gets less dark than wet earth: this share of it.
const WET_SAND: f32 = 0.52;
/// How far around a corner the light looks for the slope there, in metres.
const REACH: f32 = 0.6;
/// The water that lies on the level copy of the ground is this much higher, in metres.
const LIES_ON_IT: f32 = 0.06;
/// How far out from the beach the numbers for the shader go, in metres, on land and at sea.
const OUT: (f32, f32) = (-60.0, 60.0);
/// Heights of the level copy of the beach, by how far out they are: the same as those of the rules,
/// with fewer of them.
const BEACH: [(f32, f32); 4] = [(-9.0, 0.0), (-2.5, -0.55), (0.0, LEVEL), (7.0, -1.3)];
/// From far, one of so many points of a river is enough.
const EVERY: usize = 2;
/// The rivers are drawn this far beyond the edge of the ground, in squares.
const UPSTREAM: u8 = 9;
/// How far the coast goes on at both sides of the map, and in how many pieces.
const COAST: (f32, u8) = (900.0, 30);
/// How far the ground beside the beach reaches back there, in metres.
const BACK: f32 = 70.0;
/// How far out and how far to each side the sea goes, in metres.
const SEA: (f32, f32) = (3_000.0, 2_600.0);

/// Some flat pieces of ground or of water.
#[derive(Default)]
pub(super) struct Sheet {
    corners: Vec<Vec3>,
    normals: Vec<Vec3>,
    /// On the ground, how wet and how worn it is. On water, how deep it is and how far out.
    marks: Vec<Vec2>,
    /// Where the water flows, as fast as it does.
    flows: Vec<Vec2>,
    /// The place on its river: along it, aside in metres, aside as a share, and how wild the river
    /// is.
    places: Vec<Vec4>,
    triangles: Vec<[u32; 3]>,
}

impl Sheet {
    /// Adds a convex piece, counter-clockwise from above.
    fn add(&mut self, corners: impl IntoIterator<Item = Corner>) {
        let first = self.corners.len() as u32;
        for corner in corners {
            self.corners.push(corner.at);
            self.normals.push(corner.normal);
            self.marks.push(corner.marks);
            self.flows.push(corner.flow);
            self.places.push(corner.place);
        }
        let count = self.corners.len() as u32 - first;
        let triangles = (2..count).map(|next| [first, first + next - 1, first + next]);
        // Corners in one line make a triangle without a surface.
        self.triangles.extend(triangles.filter(|it| {
            let [one, two, three] = it.map(|corner| self.corners[corner as usize]);
            (two - one).cross(three - one).length() > 1e-4
        }));
    }

    /// The mesh around this place, or nothing when it is empty.
    pub(super) fn mesh(self, middle: Vec2) -> Option<Mesh> {
        let middle = Vec3::new(middle.x, 0.0, middle.y);
        let corners: Vec<Vec3> = self.corners.into_iter().map(|at| at - middle).collect();
        (!self.triangles.is_empty()).then(|| {
            Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.marks)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.flows)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.places)
                .with_inserted_indices(Indices::U32(self.triangles.into_flattened()))
        })
    }
}

struct Corner {
    at: Vec3,
    normal: Vec3,
    marks: Vec2,
    flow: Vec2,
    place: Vec4,
}

/// A corner of the ground.
fn earth(at: Vec3, normal: Vec3) -> Corner {
    let wet = ((WET.1 - at.y) / (WET.1 - WET.0)).clamp(0.0, 1.0);
    Corner { at, normal, marks: Vec2::new(wet, 0.0), flow: Vec2::ZERO, place: Vec4::ONE }
}

/// A corner of the beach.
fn sand(at: Vec3, normal: Vec3) -> Corner {
    let earth = earth(at, normal);
    Corner { marks: earth.marks * WET_SAND, ..earth }
}

/// Ground with the slope that the rules give it.
fn bank(waters: &Waters, at: Vec3) -> Corner {
    let bed = |x: f32, z: f32| waters.bed(at.x + x, at.z + z);
    let across = bed(-REACH, 0.0) - bed(REACH, 0.0);
    let along = bed(0.0, -REACH) - bed(0.0, REACH);
    let normal = Vec3::new(across, 2.0 * REACH, along).normalize_or(Vec3::Y);
    let is_beach = waters.out_at_sea(at.x, at.z) > BEACH[0].0;
    if is_beach { sand(at, normal) } else { earth(at, normal) }
}

/// A corner of the water over a bed at this height.
fn water(waters: &Waters, river: Option<Reach>, at: Vec3, bed: f32) -> Corner {
    let out = waters.out_at_sea(at.x, at.z).clamp(OUT.0, OUT.1);
    let marks = Vec2::new((LEVEL - bed).max(0.0), out);
    let (flow, place) = river.map_or_else(default, |river| {
        let stream = river.at(at.x, at.z);
        let place = Vec4::new(stream.along, stream.aside, stream.share, river.wild());
        (Vec2::from(stream.ahead) * stream.speed(), place)
    });
    Corner { at, normal: Vec3::Y, marks, flow, place }
}

/// The road on the bridges in these squares, which the shader of the ground draws. Planks have a
/// model.
fn roads(waters: &Waters, squares: &[Area], ground: &mut Sheet) {
    let is_here = |bridge: &&Bridge| squares.iter().any(|it| it.contains(bridge.at.0, bridge.at.1));
    let has_a_road = |bridge: &&Bridge| bridge.kind != BridgeKind::Wood;
    for bridge in waters.bridges.iter().filter(is_here).filter(has_a_road) {
        let (long, wide) = (bridge.half_length, bridge.half_width);
        let slope = 0.6;
        let rows = [(-long - slope, 0.002), (-long, Bridge::HEIGHT)];
        let rows = rows.into_iter().chain([(long, Bridge::HEIGHT), (long + slope, 0.002)]);
        let rows: Vec<_> = rows.collect();
        let corner = |(along, height): (f32, f32), across: f32| {
            let (x, z) = bridge.point(along, across);
            earth(Vec3::new(x, height, z), Vec3::Y)
        };
        for ends in rows.windows(2) {
            // `across` is on the right of who goes along it.
            ground.add([
                corner(ends[0], -wide),
                corner(ends[0], wide),
                corner(ends[1], wide),
                corner(ends[1], -wide),
            ]);
        }
    }
}

fn cut(waters: &Waters, cells: impl Iterator<Item = Cell>, sheets: &mut (Sheet, Sheet)) {
    for cell in cells {
        let corners = cell.corners.iter().map(|&corner| Vec3::from(corner));
        // The shader takes the water off the mud beside a bank, and there one sees the bed.
        sheets.0.add(corners.clone().map(|at| bank(waters, at)));
        if cell.is_under_water() {
            let river = waters.reach_of(&cell);
            sheets.1.add(corners.map(|at| water(waters, river, at.with_y(LEVEL), at.y)));
        }
    }
}

/// The ground and the water in these squares, as the bike rides on them.
pub(super) fn near(waters: &Waters, squares: &[Area]) -> (Sheet, Sheet) {
    let mut sheets = default();
    cut(waters, squares.iter().flat_map(|square| waters.cells(square)), &mut sheets);
    roads(waters, squares, &mut sheets.0);
    sheets
}

/// Whether the beach or the sea is in this square.
fn is_coast(waters: &Waters, square: &Area) -> bool {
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
fn coast(waters: &Waters, area: &Area, sheets: &mut (Sheet, Sheet)) {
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

/// Squares that lie side by side from the west to the east, joined into one. `squares` are in rows.
fn rows(squares: impl Iterator<Item = Area>) -> Vec<Area> {
    let mut rows: Vec<Area> = Vec::new();
    for square in squares {
        match rows.last_mut() {
            Some(row) if row.low.1 == square.low.1 && row.high.0 == square.low.0 => {
                *row = row.with(square);
            }
            _ => rows.push(square),
        }
    }
    rows
}

/// The same squares from far: level ground with the rivers on top of it. `all` are all waters of the
/// map, `near` the ones around the squares.
pub(super) fn far(all: &Waters, near: &Waters, squares: &[Area]) -> (Sheet, Sheet) {
    let mut sheets = default();
    let (coasts, inland): (Vec<_>, Vec<_>) =
        squares.iter().copied().partition(|square| is_coast(near, square));
    for square in &coasts {
        coast(near, square, &mut sheets);
    }
    for row in rows(inland.into_iter()) {
        let (low, high) = (row.low, row.high);
        let corners = [(low.0, low.1), (low.0, high.1), (high.0, high.1), (high.0, low.1)];
        let level = |(x, z): (f32, f32)| earth(Vec3::new(x, 0.0, z), Vec3::Y);
        sheets.0.add(corners.map(level));
    }
    let is_here = |at: Vec2| squares.iter().any(|it| it.contains(at.x, at.y));
    for river in &all.rivers {
        // Neighbours leave out the same points, because both count them from the start of the river.
        let last = river.points().len().saturating_sub(1);
        let line: Vec<_> = river.points().iter().copied().zip(river.edges()).enumerate().collect();
        let line: Vec<_> = line
            .into_iter()
            .filter(|(at, _)| at % EVERY == 0 || *at == last)
            .map(|(_, (at, edges))| (Vec2::from(at), edges))
            .collect();
        for ends in line.windows(2) {
            let [(from, start), (to, end)] = [ends[0], ends[1]];
            if !is_here(from.midpoint(to)) || near.out_at_sea(from.x, from.y) > 0.0 {
                continue;
            }
            let middle = from.midpoint(to);
            let reach = near.reach_at(middle.x, middle.y);
            let right = (to - from).normalize_or_zero().perp();
            let corner = |at: Vec2| {
                let at = Vec3::new(at.x, LIES_ON_IT, at.y);
                water(near, reach, at, LEVEL - river.depth)
            };
            sheets.1.add(
                [
                    from - right * start.0,
                    from + right * start.1,
                    to + right * end.1,
                    to - right * end.0,
                ]
                .map(corner),
            );
        }
    }
    sheets
}

/// The squares around each river a little further than the ground of the map goes, and the area of
/// them: nobody knows where the rivers come from. A square is in one list only.
pub(super) fn upstream(map: &Map) -> Vec<(Vec<Area>, Area)> {
    let waters = &map.waters;
    let Some(first) = waters.squares().first() else { return default() };
    let (side, _) = first.size();
    let mut beyond = BTreeSet::new();
    let around = |river: &River| {
        let starts: Vec<_> =
            river.points().iter().take_while(|&&(x, z)| !map.has_ground(x, z)).collect();
        let edge = Vec2::from(**starts.last()?);
        let is_seen = |at: &Vec2| at.distance(edge) < f32::from(UPSTREAM) * side;
        let mut numbers = BTreeSet::new();
        for at in starts.into_iter().map(|&at| Vec2::from(at)).filter(is_seen) {
            let number = ((at - Vec2::from(first.low)) / side).floor().as_ivec2();
            // From the north to the south, then from the west to the east.
            numbers.extend(
                (-1..=1)
                    .flat_map(|row| [-1, 0, 1].map(|column| (number.y + row, number.x + column))),
            );
        }
        let squares = numbers.into_iter().filter_map(|(row, column)| {
            let corner = |number: IVec2| Vec2::from(first.low) + number.as_vec2() * side;
            let number = IVec2::new(column, row);
            let square = Area { low: corner(number).into(), high: corner(number + 1).into() };
            let (x, z) = square.middle();
            (!map.has_ground(x, z) && beyond.insert((row, column))).then_some(square)
        });
        let squares: Vec<_> = squares.collect();
        let area = squares.iter().copied().reduce(Area::with)?;
        Some((squares, area))
    };
    waters.rivers.iter().filter_map(around).collect()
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
    let (far, wide) = SEA;
    let columns = [-wide, -wide / 3.0, wide / 3.0, wide];
    for (rows, columns) in [ends, ends + 200.0, ends + far]
        .windows(2)
        .flat_map(|rows| columns.windows(2).map(move |columns| (rows, columns)))
    {
        let corners = [
            (columns[0], rows[0]),
            (columns[0], rows[1]),
            (columns[1], rows[1]),
            (columns[1], rows[0]),
        ];
        sheets.1.add(corners.map(|(x, z)| Corner {
            at: Vec3::new(x, LEVEL, z),
            normal: Vec3::Y,
            marks: Vec2::new(4.0, OUT.1),
            flow: Vec2::ZERO,
            place: Vec4::ZERO,
        }));
    }
    Some((sheets.0, sheets.1, ends))
}
