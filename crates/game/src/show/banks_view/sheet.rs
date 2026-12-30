//! The meshes of the banks and of the water.

use std::collections::BTreeSet;

use benskin_sim::{
    map::{Area, Map},
    relief::Relief,
    water::{Bridge, BridgeKind, Cell, LEVEL, Quay, Reach, River, Waters},
};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{
    coast::{coast, is_coast},
    edge,
    lake::{is_lake, lake},
};
use crate::view::hill_slope;

/// Earth is wet up to the second height, and soaked under the first one.
const WET: (f32, f32) = (-0.62, -0.25);
/// Wet sand gets less dark than wet earth: this share of it.
const WET_SAND: f32 = 0.52;
/// Any water that falls by this share of its way is as wild as a shallow brook.
const RUSHES: f32 = 0.05;
/// A bank is never soaked all over, or it would be one flat colour. It has this much of the mud, and its
/// earth gets darker down to the water instead, as far as this share of its colour.
const MUD_ON_A_BANK: f32 = 0.36;
const DAMP: Vec3 = Vec3::new(0.5, 0.46, 0.44);
/// How far around a corner the light looks for the slope there, in metres.
const REACH: f32 = 0.6;
/// The water of a copy says so to its shader with this number more for how wild it is:
/// `open_water.wesl` has it too.
const COPY: f32 = 2.0;
/// The water that lies on the level copy of the ground is this much higher, in metres.
const LIES_ON_IT: f32 = 0.06;
/// The same on a hill, whose copy is less round than the river.
const LIES_ON_A_HILL: f32 = 0.2;
/// How far out from the beach the numbers for the shader go, in metres, on land and at sea.
pub(super) const OUT: (f32, f32) = (-60.0, 60.0);
/// Heights of the level copy of the beach, by how far out they are: the same as those of the rules,
/// with fewer of them.
pub(super) const BEACH: [(f32, f32); 4] = [(-9.0, 0.0), (-2.5, -0.55), (0.0, LEVEL), (7.0, -1.3)];
/// From far, one of so many points of a river is enough.
const EVERY: usize = 2;
/// The rivers are drawn this far beyond the edge of the ground, in squares. The plants hide a brook sooner,
/// so it ends earlier than a river does.
const UPSTREAM: (u8, u8) = (3, 9);
/// Up to this half of its width it is a brook, in metres.
const BROOK: f32 = 3.5;
/// Where the wind pushes the water of a lake, and how fast, as a share of the speed of a river.
const LAKE_WIND: Vec2 = Vec2::new(0.35, 0.2);
/// So far aside is no river: `still_water.wesl` knows a lake by it.
const ON_A_LAKE: f32 = 9.0;
/// Some flat pieces of ground or of water.
#[derive(Default)]
pub(super) struct Sheet {
    pub(super) corners: Vec<Vec3>,
    pub(super) normals: Vec<Vec3>,
    /// On the ground, how wet and how worn it is. On water, how deep it is and how far out: less
    /// than 0 on a bank that only a flood covers.
    pub(super) marks: Vec<Vec2>,
    /// Where the water flows, as fast as it does.
    pub(super) flows: Vec<Vec2>,
    /// The place on its river: along it, aside in metres, aside as a share, and how wild the river
    /// is.
    pub(super) places: Vec<Vec4>,
    pub(super) triangles: Vec<[u32; 3]>,
}

impl Sheet {
    /// Adds a convex piece, counter-clockwise from above.
    pub(super) fn add(&mut self, corners: impl IntoIterator<Item = Corner>) {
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

pub(super) struct Corner {
    pub(super) at: Vec3,
    pub(super) normal: Vec3,
    pub(super) marks: Vec2,
    pub(super) flow: Vec2,
    pub(super) place: Vec4,
}

impl Corner {
    /// The same corner this much higher, in metres.
    fn raised(self, lift: f32) -> Self {
        Self { at: self.at + Vec3::Y * lift, ..self }
    }

    /// The same corner up on its hill, if it has one.
    fn up(self, relief: &Relief) -> Self {
        let lift = relief.lifted_flat(self.at.x, self.at.z);
        if lift == 0.0 {
            return self;
        }
        let slope = hill_slope(relief, self.at.x, self.at.z);
        let normal = (self.normal + self.normal.y * slope).normalize_or(Vec3::Y);
        Self { normal, ..self }.raised(lift)
    }

    /// The same for water. Where it runs down a slope it is wild, however deep it is.
    fn running(self, relief: &Relief) -> Self {
        let Vec2 { x, y } = self.flow.normalize_or_zero();
        let falls = -relief.steep(self.at.x, self.at.z, (x, y));
        let wild = self.place.w.max((falls / RUSHES).clamp(0.0, 1.0));
        Self { place: self.place.with_w(wild), ..self }.up(relief)
    }
}

/// A corner of the ground.
pub(super) fn earth(at: Vec3, normal: Vec3) -> Corner {
    let wet = ((WET.1 - at.y) / (WET.1 - WET.0)).clamp(0.0, 1.0);
    Corner { at, normal, marks: Vec2::new(wet, 0.0), flow: Vec2::ZERO, place: Vec4::ONE }
}

/// A corner of the bank of a river: damp earth, with some mud near the water.
fn damp(at: Vec3, normal: Vec3) -> Corner {
    let earth = earth(at, normal);
    let color = Vec3::ONE.lerp(DAMP, earth.marks.x);
    Corner { marks: earth.marks * MUD_ON_A_BANK, place: color.extend(1.0), ..earth }
}

/// A corner of the beach.
pub(super) fn sand(at: Vec3, normal: Vec3) -> Corner {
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
    if is_beach { sand(at, normal) } else { damp(at, normal) }
}

/// A corner of the water over a bed at this height.
pub(super) fn water(waters: &Waters, river: Option<Reach>, at: Vec3, bed: f32) -> Corner {
    let out = waters.out_at_sea(at.x, at.z).clamp(OUT.0, OUT.1);
    let marks = Vec2::new(LEVEL - bed, out);
    let on_a_lake = || {
        // The wind moves its water, of which some corners lie on the land.
        let is_lake = waters.out_on_the_lake(at.x, at.z) > -8.0;
        if is_lake { (LAKE_WIND, Vec4::new(at.x, at.z, ON_A_LAKE, 0.0)) } else { default() }
    };
    let (flow, place) = river.map_or_else(on_a_lake, |river| {
        let stream = river.at(at.x, at.z);
        let place = Vec4::new(stream.along, stream.aside, stream.share, river.wild());
        (Vec2::from(stream.ahead) * stream.speed(), place)
    });
    Corner { at, normal: Vec3::Y, marks, flow, place }
}

/// The road on the bridges in these squares, which the shader of the ground draws. Planks have a
/// model.
fn roads(relief: &Relief, waters: &Waters, squares: &[Area], ground: &mut Sheet) {
    let is_here = |bridge: &&Bridge| squares.iter().any(|it| it.contains(bridge.at.0, bridge.at.1));
    let has_a_road = |bridge: &&Bridge| bridge.kind != BridgeKind::Wood;
    for bridge in waters.bridges.iter().filter(is_here).filter(has_a_road) {
        let (long, wide) = (bridge.half_length, bridge.half_width);
        let slope = 0.6;
        let rows = [(-long - slope, 0.002), (-long, Bridge::HEIGHT)];
        let rows = rows.into_iter().chain([(long, Bridge::HEIGHT), (long + slope, 0.002)]);
        let rows: Vec<_> = rows.collect();
        let deck = relief.deck(bridge);
        let corner = |(along, over): (f32, f32), across: f32| {
            let (x, z) = bridge.point(along, across);
            let ground = deck.height(along, across) - Bridge::HEIGHT;
            let drops = if along.abs() > long { deck.drops - Bridge::HEIGHT } else { 0.0 };
            let normal = Vec3::Y + hill_slope(relief, x, z);
            let look = earth(Vec3::new(x, over, z), normal.normalize());
            Corner { at: Vec3::new(x, ground - drops + over, z), ..look }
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

/// The stones on the quays, between their walls. A quay belongs to the square of its middle.
fn quays(waters: &Waters, squares: &[Area], ground: &mut Sheet) {
    let is_here = |quay: &&Quay| {
        let (x, z) = quay.area.middle();
        squares.iter().any(|it| it.contains(x, z))
    };
    for quay in waters.quays.iter().filter(is_here) {
        let Area { low: (west, back), high: (east, front) } = quay.deck();
        let slope = 0.6;
        let rows = [(back - slope, 0.002), (back, Quay::HEIGHT), (front, Quay::HEIGHT)];
        for ends in rows.windows(2) {
            let corner = |x: f32, (z, height)| earth(Vec3::new(x, height, z), Vec3::Y);
            ground.add([
                corner(west, ends[0]),
                corner(west, ends[1]),
                corner(east, ends[1]),
                corner(east, ends[0]),
            ]);
        }
    }
}

fn cut(
    relief: &Relief,
    waters: &Waters,
    cells: impl Iterator<Item = Cell>,
    sheets: &mut (Sheet, Sheet),
) {
    for cell in cells {
        let corners = cell.corners.iter().map(|&corner| Vec3::from(corner));
        // The shader takes the water off the mud beside a bank, and there one sees the bed.
        sheets.0.add(corners.clone().map(|at| bank(waters, at).up(relief)));
        if waters.reaches(&cell) {
            let river = waters.reach_of(&cell);
            sheets.1.add(
                corners.map(|at| water(waters, river, at.with_y(LEVEL), at.y).running(relief)),
            );
        }
    }
}

/// The ground and the water in these squares, as the bike rides on them.
pub(super) fn near(relief: &Relief, waters: &Waters, squares: &[Area]) -> (Sheet, Sheet) {
    let mut sheets = default();
    let cells = squares.iter().flat_map(|square| relief.cells(waters, square));
    cut(relief, waters, cells, &mut sheets);
    edge::hang_down(relief, &mut sheets.0);
    roads(relief, waters, squares, &mut sheets.0);
    quays(waters, squares, &mut sheets.0);
    sheets
}

/// Squares that lie side by side from the west to the east, joined into one. `squares` are in rows.
pub(super) fn rows(squares: impl Iterator<Item = Area>) -> Vec<Area> {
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
pub(super) fn far(
    relief: &Relief,
    all: &Waters,
    near: &Waters,
    squares: &[Area],
) -> (Sheet, Sheet) {
    let mut sheets = default();
    let (coasts, inland): (Vec<_>, Vec<_>) =
        squares.iter().copied().partition(|square| is_coast(near, square));
    let (lakes, inland): (Vec<_>, Vec<_>) =
        inland.into_iter().partition(|square| is_lake(near, square));
    lake(near, &lakes, &mut sheets);
    for square in &coasts {
        coast(near, square, &mut sheets);
    }
    let (hilly, level): (Vec<_>, Vec<_>) =
        inland.into_iter().partition(|square| relief.is_hilly(square));
    for square in hilly {
        // The same two triangles as the ground beside it has from far.
        let ((left, back), (right, front)) = (square.low, square.high);
        let corner = |(x, z): (f32, f32)| {
            let slope = Vec3::Y + hill_slope(relief, x, z);
            earth(Vec3::new(x, 0.0, z), slope.normalize()).raised(relief.lifted(x, z))
        };
        sheets.0.add([(left, back), (left, front), (right, back)].map(corner));
        sheets.0.add([(right, back), (left, front), (right, front)].map(corner));
    }
    for row in rows(level.into_iter()) {
        let (low, high) = (row.low, row.high);
        let corners = [(low.0, low.1), (low.0, high.1), (high.0, high.1), (high.0, low.1)];
        let level = |(x, z): (f32, f32)| earth(Vec3::new(x, 0.0, z), Vec3::Y);
        sheets.0.add(corners.map(level));
    }
    quays(near, squares, &mut sheets.0);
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
                let lift = relief.lifted(at.x, at.y);
                let over = if lift > 0.0 { LIES_ON_A_HILL } else { LIES_ON_IT };
                let water = water(near, reach, Vec3::new(at.x, over, at.y), LEVEL - river.depth);
                Corner { place: water.place + Vec4::W * COPY, ..water }.raised(lift)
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

/// The squares around each river a little further than the ground of the map goes, on both sides of it: the
/// player does not see the water end. No square is there twice.
pub(super) fn beyond_the_ground(map: &Map) -> Vec<Area> {
    let waters = &map.waters;
    let Some(first) = waters.squares().first() else { return default() };
    let (side, _) = first.size();
    let mut beyond = BTreeSet::new();
    let around = |river: &River| {
        let on_the_ground = |at: &(f32, f32)| map.has_ground(at.0, at.1);
        // Where the river comes onto the ground or leaves it.
        let edges =
            river.points().windows(2).filter(|it| on_the_ground(&it[0]) != on_the_ground(&it[1]));
        let edges: Vec<_> = edges.map(|it| Vec2::from(it[0])).collect();
        let upstream = if river.half_width <= BROOK { UPSTREAM.0 } else { UPSTREAM.1 };
        let is_seen =
            |at: &Vec2| edges.iter().any(|it| at.distance(*it) < f32::from(upstream) * side);
        let outside =
            river.points().iter().filter(|at| !on_the_ground(at)).map(|&at| Vec2::from(at));
        let mut numbers = BTreeSet::new();
        for at in outside.filter(is_seen) {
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
        squares.collect::<Vec<_>>()
    };
    waters.rivers.iter().flat_map(around).collect()
}
