//! The land beyond the ground that a rider can reach, so that a road through open land does not end
//! in the sky: gentle swells of grass that rise to the horizon, and a bank of grass around the
//! ground itself.
//!
//! It wears the earth of the ground, and it goes on with the hills of the map. Its squares are as
//! large as a piece of the ground beside it, and larger further away.

use std::collections::{BTreeMap, HashSet};

use benskin_sim::{country::Laid, map::Map, relief::Relief};
use bevy::{light::NotShadowCaster, prelude::*};

mod road;

use road::Road;

use crate::{
    edge::{
        HEIGHT, goes_on,
        line::{self, Post},
    },
    ground::{PIECE_LENGTH, Shape, Town, squares},
    mirror::not_mirrored,
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, ThisMap},
    view::{Earth, earth_mesh},
};

/// The land reaches this many squares over the edge of the map. The haze hides its end.
const REACH: i32 = 26;
/// The most squares along each side of a block.
const LARGEST: i32 = 8;
/// The swells have their whole height this far from the ground, in metres.
const RISES_OVER: f32 = 320.0;
/// The lowest and the highest swell there, in metres.
const SWELLS: (f32, f32) = (5.0, 34.0);
/// The camera leaves out the parts that it does not see. A part has this side, in metres.
const PART: f32 = 680.0;
/// The bank, from inside to outside: how far from its line, how high, both in metres, and how much it
/// leans to the outside there.
const BANK: [(f32, f32, f32); 5] = [
    (-3.0, -0.12, -0.2),
    (-1.3, 0.75, -0.45),
    (0.2, HEIGHT - 0.1, 0.0),
    (1.8, 0.8, 0.4),
    (4.2, -0.2, 0.2),
];
/// No bank shows this near the middle of a road that goes on behind a gate, in metres. The ground ends
/// some way after the gate.
const OPEN: f32 = 24.0;

type Corner = (i32, i32);

/// Shows the land beyond the ground.
pub struct BeyondPlugin;

impl Plugin for BeyondPlugin {
    fn build(&self, app: &mut App) {
        app.makes_ahead::<Around>().on_each_map(MapStage::After, || spawn);
    }
}

/// The meshes of all that lies around a map.
#[derive(Default)]
struct Around {
    roads: Vec<Mesh>,
    land: Vec<Mesh>,
}

impl OfAMap for Around {
    fn of(town: &Town, shape: &Shape) -> Self {
        if !goes_on(&town.0) {
            return Self::default();
        }
        let beyond = Beyond::of(town.0.shown(), &shape.0);
        let land = beyond.parts(town.0.shown()).into_iter().map(|land| {
            let dry = vec![[0.0; 2]; land.corners.len()];
            earth_mesh(land.corners, land.normals, dry, land.triangles)
        });
        Self {
            roads: beyond.roads.iter().map(|road| road.mesh(&beyond)).collect(),
            land: land.collect(),
        }
    }
}

fn spawn(
    mut commands: Commands,
    (map, earth): (ThisMap, Res<Earth>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Around { roads, land } = map.part();
    let paint = materials.add(StandardMaterial { reflectance: 0.0, ..default() });
    for road in roads {
        commands.spawn((
            Name::new("Road beyond"),
            Mesh3d(meshes.add(road)),
            MeshMaterial3d(paint.clone()),
            NotShadowCaster,
            not_mirrored(),
        ));
    }
    for mesh in land {
        commands.spawn((
            Name::new("Land beyond"),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(earth.0.clone()),
            NotShadowCaster,
            not_mirrored(),
        ));
    }
}

/// Corners, which way each one looks, and the triangles between them.
#[derive(Default)]
struct Land {
    corners: Vec<Vec3>,
    normals: Vec<Vec3>,
    triangles: Vec<[u32; 3]>,
}

/// The squares of the land, in rows, and how far each corner is from the ground.
struct Beyond<'a> {
    relief: &'a Relief,
    /// Where the map lies: the swells belong to the country, so both maps of a gate have the same.
    laid: Laid,
    /// Where the first corner is.
    from: Vec2,
    /// Corners along `x` and along `z`.
    size: Corner,
    /// How far each corner is from the ground, in metres.
    away: Vec<f32>,
    /// The squares of the ground.
    ground: HashSet<Corner>,
    /// The roads that go on to the next map.
    roads: Vec<Road>,
}

impl<'a> Beyond<'a> {
    fn of(map: &Map, relief: &'a Relief) -> Self {
        let low = map.ground.iter().map(|area| Vec2::from(area.low)).reduce(Vec2::min);
        let high = map.ground.iter().map(|area| Vec2::from(area.high)).reduce(Vec2::max);
        let (low, high) = (low.unwrap_or_default(), high.unwrap_or_default());
        let from = low - REACH as f32 * PIECE_LENGTH;
        let across = ((high - low) / PIECE_LENGTH).round().as_ivec2() + 2 * REACH;
        // Whole blocks of the largest size.
        let across = (across + LARGEST - 1) / LARGEST * LARGEST;
        let size = (across.x + 1, across.y + 1);
        let square = |at: Vec2| {
            let square = ((at - from) / PIECE_LENGTH).floor().as_ivec2();
            (square.x, square.y)
        };
        let mut ground: HashSet<Corner> =
            squares(map).into_iter().map(|middle| square(middle.into())).collect();
        // The strip of the main street is ground too.
        for area in &map.ground {
            let (first, last) =
                (square(Vec2::from(area.low) + 1.0), square(Vec2::from(area.high) - 1.0));
            ground.extend((first.1..=last.1).flat_map(|z| (first.0..=last.0).map(move |x| (x, z))));
        }
        let away = distances(size, &ground);
        let roads = map.gates.iter().map(Road::from).collect();
        Self { relief, laid: map.region.laid(), from, size, away, ground, roads }
    }

    fn away(&self, (x, z): Corner) -> f32 {
        let (x, z) = (x.clamp(0, self.size.0 - 1), z.clamp(0, self.size.1 - 1));
        self.away[(z * self.size.0 + x) as usize]
    }

    fn place(&self, corner: Corner) -> Vec3 {
        let at = self.from + IVec2::from(corner).as_vec2() * PIECE_LENGTH;
        let away = self.away(corner);
        let mut height = self.height(at, away);
        // A road lies level across, in a cutting or on a bank of its own.
        if away > 0.0 {
            for road in &self.roads {
                let (along, across) = road.locate(at);
                let share = ((road::CUTTING.1 - across) / (road::CUTTING.1 - road::CUTTING.0))
                    .clamp(0.0, 1.0);
                let level = self.height(road.point(along), along) - road::UNDER;
                height += (level - height) * share * (3.0 - 2.0 * share);
            }
        }
        Vec3::new(at.x, height, at.y)
    }

    /// The height of the land without its roads, this far from the ground.
    fn height(&self, at: Vec2, away: f32) -> f32 {
        let share = (away / RISES_OVER).min(1.0);
        self.relief.lifted(at.x, at.y) + share * share * (3.0 - 2.0 * share) * self.swell(at)
    }

    fn swell(&self, at: Vec2) -> f32 {
        swell(self.laid.out(at.into()).into())
    }

    fn normal(&self, (x, z): Corner) -> Vec3 {
        let [left, right] = [-1, 1].map(|step| self.place((x + step, z)).y);
        let [back, front] = [-1, 1].map(|step| self.place((x, z + step)).y);
        Vec3::new(left - right, 2.0 * PIECE_LENGTH, back - front).normalize()
    }

    /// The blocks of the land, each by its first corner and its number of squares: small ones near
    /// the ground.
    fn blocks(&self) -> Vec<(Corner, i32)> {
        let columns = (0..self.size.0 - 1).step_by(LARGEST as usize);
        let mut open: Vec<(Corner, i32)> = columns
            .flat_map(|x| {
                (0..self.size.1 - 1).step_by(LARGEST as usize).map(move |z| ((x, z), LARGEST))
            })
            .collect();
        let mut blocks = Vec::new();
        while let Some(((x, z), side)) = open.pop() {
            let corners =
                (0..=side).flat_map(|down| (0..=side).map(move |over| (x + over, z + down)));
            let fine = |corner| {
                let at = self.from + IVec2::from(corner).as_vec2() * PIECE_LENGTH;
                let roads = self.roads.iter().map(|road| road.locate(at).1);
                roads.fold(self.away(corner), f32::min)
            };
            let nearest = corners.clone().map(fine).fold(f32::MAX, f32::min);
            let from_ground = corners.map(|corner| self.away(corner)).fold(f32::MAX, f32::min);
            if side > 1 && nearest < side as f32 * PIECE_LENGTH * 0.4 {
                let half = side / 2;
                open.extend(
                    [(0, 0), (half, 0), (0, half), (half, half)]
                        .map(|(over, down)| ((x + over, z + down), half)),
                );
            } else if from_ground < (REACH * 20) as f32 && !self.ground.contains(&(x, z)) {
                blocks.push(((x, z), side));
            }
        }
        blocks
    }

    /// The land, for each part of the map.
    fn parts(&self, map: &Map) -> Vec<Land> {
        let blocks = self.blocks();
        let corners_of = |&((x, z), side): &(Corner, i32)| {
            [(x, z), (x, z + side), (x + side, z + side), (x + side, z)]
        };
        let used: HashSet<Corner> = blocks.iter().flat_map(corners_of).collect();
        let mut parts: BTreeMap<(i32, i32), Land> = BTreeMap::new();
        let part = |at: Vec3| {
            let part = (at.xz() / PART).floor().as_ivec2();
            (part.x, part.y)
        };
        for block in &blocks {
            let &((x, z), side) = block;
            let own = corners_of(block);
            // A larger block also has the corners of the smaller ones beside it, so that no gap
            // opens between them.
            let mut border = Vec::new();
            for (number, from) in own.into_iter().enumerate() {
                let to = own[(number + 1) % 4];
                let step = ((to.0 - from.0) / side, (to.1 - from.1) / side);
                let places = (0..side).map(|it| (from.0 + step.0 * it, from.1 + step.1 * it));
                border.extend(places.filter(|corner| used.contains(corner)));
            }
            let land = parts.entry(part(self.place((x, z)))).or_default();
            let first = land.corners.len() as u32;
            let count = border.len() as u32;
            if count > 4 {
                border.push((x + side / 2, z + side / 2));
                let next = |it: u32| first + (it + 1) % count;
                land.triangles.extend((0..count).map(|it| [first + it, next(it), first + count]));
            } else {
                land.triangles.extend([[0, 1, 3], [3, 1, 2]].map(|it| it.map(|it| first + it)));
            }
            land.corners.extend(border.iter().map(|&corner| self.place(corner)));
            land.normals.extend(border.iter().map(|&corner| self.normal(corner)));
        }
        for [one, next] in self.banks(map) {
            let middle = one.at.midpoint(next.at);
            let part = part(middle.extend(0.0).xzy());
            self.bank([&one, &next], parts.entry(part).or_default());
        }
        parts.into_values().collect()
    }

    /// The pieces of the bank that show: none lies across a road that goes on.
    fn banks(&self, map: &Map) -> Vec<[Post; 2]> {
        let mut banks = Vec::new();
        for line in line::around(map) {
            let next = line.iter().cycle().skip(1);
            banks.extend(line.iter().zip(next).map(|(one, next)| [*one, *next]));
        }
        banks.retain(|[one, next]| {
            let middle = one.at.midpoint(next.at);
            !self.roads.iter().any(|road| road.locate(middle).1 < OPEN)
        });
        banks
    }

    /// The bank of grass between two places of its line.
    fn bank(&self, ends: [&Post; 2], land: &mut Land) {
        let first = land.corners.len() as u32;
        for Post { at, out } in ends {
            // It is not the same height everywhere.
            let uneven =
                0.75 + 0.5 * swell(Vec2::from(self.laid.out((*at).into())) * 9.0) / SWELLS.1;
            for (beyond, high, lean) in BANK {
                let at = at + out * beyond;
                let ground = self.relief.lifted(at.x, at.y);
                let high = if high > 0.0 { high * uneven } else { high };
                land.corners.push(Vec3::new(at.x, ground + high, at.y));
                land.normals.push((Vec3::Y + (out * lean).extend(0.0).xzy()).normalize());
            }
        }
        let row = BANK.len() as u32;
        for a in first..first + row - 1 {
            land.triangles.extend([[a, a + row, a + 1], [a + 1, a + row, a + row + 1]]);
        }
    }
}

/// How high the land is at a place far from the ground, in metres.
fn swell(at: Vec2) -> f32 {
    let wave = |x: f32, z: f32| (at.x * x + at.y * z).sin();
    let mix = wave(0.0061, 0.0023) + 0.8 * wave(-0.0037, 0.0079) + 0.45 * wave(0.0133, -0.0101);
    let share = (0.5 + mix / 4.5).clamp(0.0, 1.0);
    SWELLS.0 + (SWELLS.1 - SWELLS.0) * share
}

/// How far each corner is from the nearest square of the ground, in metres. One pass goes over all
/// rows, and one comes back.
fn distances((columns, rows): Corner, ground: &HashSet<Corner>) -> Vec<f32> {
    let mut away = vec![f32::MAX; (columns * rows) as usize];
    for &(x, z) in ground {
        for (x, z) in [(x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1)] {
            away[(z * columns + x) as usize] = 0.0;
        }
    }
    let straight = PIECE_LENGTH;
    let slanted = PIECE_LENGTH * std::f32::consts::SQRT_2;
    let before = [(-1, 0, straight), (0, -1, straight), (-1, -1, slanted), (1, -1, slanted)];
    for sign in [1, -1] {
        for number in 0..columns * rows {
            let number = if sign == 1 { number } else { columns * rows - 1 - number };
            let (x, z) = (number % columns, number / columns);
            for (over, down, step) in before {
                let (x, z) = (x + over * sign, z + down * sign);
                if (0..columns).contains(&x) && (0..rows).contains(&z) {
                    let there = away[(z * columns + x) as usize] + step;
                    away[number as usize] = away[number as usize].min(there);
                }
            }
        }
    }
    away
}

#[cfg(test)]
mod tests;
