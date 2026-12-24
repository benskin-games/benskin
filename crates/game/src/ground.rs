//! The ground: pieces that the bike rides on and that the player sees.
//!
//! The collider and the meshes of a piece are each a [`Grid`] of the same shape. The meshes have
//! fewer corners, except on the road near the bike, where both have the same ones.
//!
//! Only the pieces around the driver exist. They come and go by stretches of road, and level yards
//! fill the rest of the map.

use std::collections::HashSet;

use avian3d::prelude::*;
use benskin_sim::{
    map::{Area, Lot, Map, STRIP, Street},
    relief::{Relief, SIDE_STREET},
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    bike::{self, Bike},
    street,
    work::Work,
};

/// Length of a piece along its street, in metres.
pub const PIECE_LENGTH: f32 = 20.0;
const HALF_PIECE: f32 = PIECE_LENGTH / 2.0;
/// The most pieces in a stretch of the main street.
const PIECES: usize = 5;
/// The same for the other streets, where many stretches lie side by side.
const PIECES_BESIDE: usize = 2;

/// How far from the bike a stretch of the main street exists, in metres. Other riders have physics
/// up to 85 m from the player, and they need ground.
const HERE: Band = Band { enter: 100.0, leave: 130.0 };
/// The same for the other streets, where no other rider goes: further than the player sees holes.
const HERE_BESIDE: Band = Band { enter: 40.0, leave: 70.0 };
/// The work on a stretch starts this much before it exists, in metres: 2 seconds at the top speed.
const PREPARED: f32 = 30.0;
/// The same for the other streets: many of them can be near at once, and riders are slower there.
const PREPARED_BESIDE: f32 = 15.0;

/// The shape of the ground. Without one, the game uses the uneven ground of the map.
#[derive(Resource, Clone)]
pub struct Shape(pub Relief);

impl Default for Shape {
    fn default() -> Self {
        Self(street::relief())
    }
}

/// The map that the game plays on.
#[derive(Resource, Clone)]
pub struct Town(pub Map);

impl Default for Town {
    fn default() -> Self {
        Self(street::map())
    }
}

/// A piece of the ground of a street. Its origin is the middle of the piece, at height 0.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Ground(pub Piece);

/// The level ground behind the houses. It is always there.
#[derive(Component)]
pub struct Yards;

/// Which streets a piece of ground carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Road {
    /// The main street, along `z`, and whether another street is on each side of it.
    Main {
        /// Towards the lowest `x`.
        left: bool,
        /// Towards the highest `x`.
        right: bool,
    },
    /// Another street along `x`.
    Across,
    /// Another street along `z`.
    Along,
    /// Streets that meet, bend or lie at an angle, away from the main one.
    Crossing,
}

/// A piece of the ground of a street, without its shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// What it carries.
    pub road: Road,
    /// Its middle.
    pub middle: (f32, f32),
}

impl Piece {
    /// The ground it covers.
    #[must_use]
    pub fn area(&self) -> Area {
        let main = matches!(self.road, Road::Main { .. });
        let half_width = if main { STRIP } else { HALF_PIECE };
        Area::around(self.middle, (half_width, HALF_PIECE))
    }

    fn place(&self) -> Transform {
        Transform::from_xyz(self.middle.0, 0.0, self.middle.1)
    }

    /// What the bike rides on.
    fn collider(&self, relief: &Relief) -> Result<Collider> {
        let grid = match self.road {
            Road::Main { left, right } => {
                Grid::over(relief, self.middle, &main_columns(left, right), &even(ROWS))
            }
            _ => Grid::over(relief, self.middle, &even(SIDE_CELLS), &even(SIDE_CELLS)),
        };
        // Without this flag, the bike trips on the edges between two triangles.
        let flags = TrimeshFlags::FIX_INTERNAL_EDGES;
        Ok(Collider::try_trimesh_with_config(grid.corners, grid.triangles, flags)?)
    }
}

/// Some pieces that follow each other. They exist together, or not at all.
#[derive(Component)]
pub struct Stretch {
    /// Its pieces, in order.
    pub pieces: Vec<Piece>,
    area: Area,
    state: State,
}

enum State {
    Away,
    Preparing(Vec<Work<Result<Collider>>>),
    Here(Vec<Entity>),
}

impl Stretch {
    fn new(pieces: Vec<Piece>) -> Self {
        let areas = pieces.iter().map(Piece::area);
        let area = areas
            .reduce(|one, other| Area {
                low: (one.low.0.min(other.low.0), one.low.1.min(other.low.1)),
                high: (one.high.0.max(other.high.0), one.high.1.max(other.high.1)),
            })
            .unwrap_or(Area::around((0.0, 0.0), (0.0, 0.0)));
        Self { pieces, area, state: State::Away }
    }

    /// The ground it covers.
    #[must_use]
    pub fn area(&self) -> Area {
        self.area
    }

    /// How far from the bike it exists.
    fn band(&self) -> &'static Band {
        if self.is_main() { &HERE } else { &HERE_BESIDE }
    }

    /// How far from the bike the work on it starts, in metres.
    fn prepared_at(&self) -> f32 {
        let before = if self.is_main() { PREPARED } else { PREPARED_BESIDE };
        self.band().enter + before
    }

    /// Whether it is a part of the main street.
    #[must_use]
    pub fn is_main(&self) -> bool {
        self.pieces.iter().any(|piece| matches!(piece.road, Road::Main { .. }))
    }

    /// The pieces that exist, while the bike is near.
    #[must_use]
    pub fn here(&self) -> &[Entity] {
        if let State::Here(pieces) = &self.state { pieces } else { &[] }
    }
}

/// Everything that comes and goes with the driver, so that a count can leave it out.
#[derive(Component)]
pub struct Streamed;

/// Spawns the ground.
pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shape>()
            .init_resource::<Town>()
            .add_systems(Startup, spawn.in_set(crate::Builds::Ground))
            .add_systems(PostStartup, load_around_the_bike)
            .add_systems(FixedUpdate, load_around_the_bike.before(bike::drive));
    }
}

/// Rows of cells along a piece of the collider: 25 cm each.
pub const ROWS: u16 = 80;
/// Columns of cells across the road of the collider: 25 cm each.
const ROAD_COLUMNS: u16 = 48;
/// The road is this wide on each side of the middle, in metres.
const ROAD: f32 = 6.0;
/// Beside the road, the columns move apart: distances from the middle, in metres.
const BESIDE: [f32; 4] = [8.0, 12.0, 19.0, STRIP];
/// The same where another street leaves: closer to each other, because the bike rides there. They
/// hold the usual ones, so that two pieces meet.
pub const WITH_A_STREET: [f32; 8] = [7.0, 8.0, 10.0, 12.0, 15.0, 19.0, 24.0, STRIP];
/// Cells on each side of a piece of another street: 50 cm each.
pub const SIDE_CELLS: u16 = 40;

/// Where the corners of the collider are across the main street, from left to right.
#[must_use]
pub fn columns() -> Vec<f32> {
    main_columns(false, false)
}

fn main_columns(left: bool, right: bool) -> Vec<f32> {
    let road = (0..=ROAD_COLUMNS)
        .map(|column| ROAD * (2.0 * f32::from(column) / f32::from(ROAD_COLUMNS) - 1.0));
    let beside = |street: bool| -> Vec<f32> {
        if street { WITH_A_STREET.to_vec() } else { BESIDE.to_vec() }
    };
    let left = beside(left).into_iter().rev().map(|side| -side);
    left.chain(road).chain(beside(right)).collect()
}

/// The borders of this many cells of the same length along a piece, around its middle.
#[must_use]
pub fn even(cells: u16) -> Vec<f32> {
    let share = |cell| f32::from(cell) / f32::from(cells) - 0.5;
    (0..=cells).map(|cell| PIECE_LENGTH * share(cell)).collect()
}

/// The corners and triangles of a piece, around its origin.
pub struct Grid {
    /// Corners, row by row along the piece.
    pub corners: Vec<Vec3>,
    /// Corners of each triangle, counter-clockwise from above.
    pub triangles: Vec<[u32; 3]>,
    /// Corners in a row, from left to right.
    pub columns: u32,
}

impl Grid {
    /// The piece centred at `middle`, with corners at these places along `x` and along `z` around
    /// it.
    #[must_use]
    pub fn over(relief: &Relief, middle: (f32, f32), columns: &[f32], rows: &[f32]) -> Self {
        let exact = |x: f32, z: f32| relief.height(middle.0 + x, middle.1 + z);
        let is_main = columns.last() == Some(&STRIP);
        // Beside the main road, the ground is straight over the cells of another street, so that
        // the player sees the ground that the bike rides on.
        let height = |x: f32, z: f32| {
            if !is_main || x.abs() <= ROAD {
                return exact(x, z);
            }
            let cell = PIECE_LENGTH / f32::from(SIDE_CELLS);
            let from = (z / cell).floor() * cell;
            let share = (z - from) / cell;
            if share == 0.0 {
                return exact(x, z);
            }
            exact(x, from) + (exact(x, from + cell) - exact(x, from)) * share
        };
        // The next piece may have only the usual columns: no step may show between the two.
        let shared = |x: f32, z: f32| {
            if !is_main || x.abs() <= ROAD {
                return height(x, z);
            }
            let after = BESIDE.iter().position(|&side| side >= x.abs()).unwrap_or_default();
            let from = if after == 0 { ROAD } else { BESIDE[after - 1] };
            let share = (x.abs() - from) / (BESIDE[after] - from);
            let at = |side: f32| height(side.copysign(x), z);
            at(from) + (at(BESIDE[after]) - at(from)) * share
        };
        let ends = [rows.first(), rows.last()];
        let mut corners = Vec::with_capacity(columns.len() * rows.len());
        for z in rows {
            let is_end = ends.contains(&Some(z));
            corners.extend(
                columns
                    .iter()
                    .map(|&x| Vec3::new(x, if is_end { shared(x, *z) } else { height(x, *z) }, *z)),
            );
        }

        let columns = columns.len() as u32;
        let mut triangles = Vec::new();
        for row in 0..rows.len().saturating_sub(1) as u32 {
            for column in 0..columns - 1 {
                let corner = row * columns + column;
                let next = corner + columns;
                triangles.push([corner, next, corner + 1]);
                triangles.push([corner + 1, next, next + 1]);
            }
        }
        Self { corners, triangles, columns }
    }
}

/// Every stretch of road of a map.
#[must_use]
pub fn stretches(map: &Map) -> Vec<Stretch> {
    let (main, others): (Vec<&Street>, Vec<&Street>) =
        map.streets.iter().partition(|street| street.main);
    // The ground of a street is uneven up to there.
    let sides: Vec<Lot> = others.iter().map(|street| street.area(0.0).grown(SIDE_STREET)).collect();

    let ends = main.iter().flat_map(|street| [street.from.1, street.to.1]);
    let (far, near) = ends.fold((0.0f32, 0.0f32), |(far, near), z| (far.min(z), near.max(z)));
    let pieces: Vec<_> = middles(far, near)
        .map(|z| {
            let leaves = |side: f32| {
                let beside = Area::around((side * STRIP / 2.0, z), (STRIP / 2.0, HALF_PIECE));
                sides.iter().any(|street| street.overlaps(beside))
            };
            Piece { road: Road::Main { left: leaves(-1.0), right: leaves(1.0) }, middle: (0.0, z) }
        })
        .collect();
    let mut stretches: Vec<Stretch> =
        pieces.chunks(PIECES).map(|part| Stretch::new(part.to_vec())).collect();

    let pieces: Vec<Piece> = squares(map)
        .into_iter()
        .filter_map(|middle| {
            let square = Area::around(middle, (HALF_PIECE, HALF_PIECE));
            let mut here = others.iter().zip(&sides).filter(|(_, side)| side.overlaps(square));
            let (street, _) = here.next()?;
            let ahead = street.ahead();
            let is_alone = here.next().is_none() && street.passes(middle);
            let road = match (is_alone, ahead.0 == 0.0, ahead.1 == 0.0) {
                (true, true, _) => Road::Along,
                (true, _, true) => Road::Across,
                _ => Road::Crossing,
            };
            Some(Piece { road, middle })
        })
        .collect();
    let follows = |one: &Piece, other: &Piece| {
        let step = (other.middle.0 - one.middle.0, other.middle.1 - one.middle.1);
        one.road == other.road && step.0.max(step.1) < PIECE_LENGTH * 1.5
    };
    // Each stretch is one row of squares, so that its ground is a rectangle.
    let (mut along, across): (Vec<Piece>, Vec<Piece>) =
        pieces.into_iter().partition(|piece| piece.road == Road::Along);
    along.sort_by(|one, other| one.middle.0.total_cmp(&other.middle.0));
    for row in across
        .chunk_by(|one, other| one.middle.1 == other.middle.1 && follows(one, other))
        .chain(along.chunk_by(|one, other| one.middle.0 == other.middle.0 && follows(one, other)))
    {
        stretches.extend(row.chunks(PIECES_BESIDE).map(|part| Stretch::new(part.to_vec())));
    }
    stretches
}

/// The squares beside the strip of the main street, by their middle, row by row: `z` changes last.
fn squares(map: &Map) -> Vec<(f32, f32)> {
    let mut squares = Vec::new();
    for area in &map.ground {
        for z in middles(area.low.1, area.high.1) {
            squares.extend(middles(area.low.0, area.high.0).map(|x| (x, z)));
        }
    }
    squares.retain(|(x, _)| x.abs() > STRIP);
    squares.sort_by(|one, other| one.1.total_cmp(&other.1).then(one.0.total_cmp(&other.0)));
    // Two areas of the ground may have the same square.
    squares.dedup();
    squares
}

/// The middle of each piece between two places.
fn middles(from: f32, to: f32) -> impl Iterator<Item = f32> {
    let pieces = ((to - from) / PIECE_LENGTH).floor() as u16;
    (0..pieces).map(move |piece| from + (f32::from(piece) + 0.5) * PIECE_LENGTH)
}

/// The squares of level ground that no street covers, by their middle. They are as large as the
/// piece of a street.
#[must_use]
pub fn yards(map: &Map) -> Vec<(f32, f32)> {
    let covered: HashSet<(i32, i32)> = stretches(map)
        .iter()
        .flat_map(|stretch| &stretch.pieces)
        .map(|piece| (piece.middle.0 as i32, piece.middle.1 as i32))
        .collect();
    let mut yards = squares(map);
    yards.retain(|(x, z)| !covered.contains(&(*x as i32, *z as i32)));
    yards
}

/// Two triangles for each row of yards along `x`, as corners around the origin of the map. The
/// yards are level, so one large triangle looks the same as many small ones.
#[must_use]
pub fn yards_grid(map: &Map) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let yards = yards(map);
    let (mut corners, mut triangles) = (Vec::new(), Vec::new());
    let next = |one: &(f32, f32), other: &(f32, f32)| {
        one.1 == other.1 && other.0 - one.0 < PIECE_LENGTH * 1.5
    };
    for row in yards.chunk_by(next) {
        let (Some(&(left, z)), Some(&(right, _))) = (row.first(), row.last()) else { continue };
        let first = corners.len() as u32;
        let half = PIECE_LENGTH / 2.0;
        let (left, right) = (left - half, right + half);
        corners.extend(
            [(left, z - half), (right, z - half), (left, z + half), (right, z + half)]
                .map(|(x, z)| Vec3::new(x, 0.0, z)),
        );
        triangles.push([first, first + 2, first + 1]);
        triangles.push([first + 1, first + 2, first + 3]);
    }
    (corners, triangles)
}

fn spawn(mut commands: Commands, town: Res<Town>) -> Result {
    for stretch in stretches(&town.0) {
        let (x, z) = stretch.area.middle();
        let place = Transform::from_xyz(x, 0.0, z);
        commands.spawn((Name::new("Stretch"), stretch, place, Visibility::default()));
    }
    let (corners, triangles) = yards_grid(&town.0);
    let flags = TrimeshFlags::FIX_INTERNAL_EDGES;
    commands.spawn((
        Name::new("Yards"),
        Yards,
        RigidBody::Static,
        Collider::try_trimesh_with_config(corners, triangles, flags)?,
        Transform::default(),
    ));
    Ok(())
}

/// Makes the stretches near the bike, and removes the ones far from it. Where the bike is decides
/// when a stretch appears, never how fast the other thread works: the same ride stays the same.
pub(crate) fn load_around_the_bike(
    mut commands: Commands,
    shape: Res<Shape>,
    bike: Single<&Transform, With<Bike>>,
    mut stretches: Query<&mut Stretch>,
) -> Result {
    let Vec3 { x, z, .. } = bike.translation;
    for mut stretch in &mut stretches {
        let distance = stretch.area.distance(x, z);
        let is_here = matches!(stretch.state, State::Here(_));
        let band = stretch.band();
        let near = band.is_near(is_here, distance);
        if is_here && !near {
            for &piece in stretch.here() {
                commands.entity(piece).despawn();
            }
            stretch.state = State::Away;
        } else if !is_here
            && distance < stretch.prepared_at()
            && matches!(stretch.state, State::Away)
        {
            let works = stretch.pieces.iter().map(|&piece| {
                let relief = shape.0.within(&piece.area());
                Work::start(move || piece.collider(&relief))
            });
            let works = works.collect();
            stretch.state = State::Preparing(works);
        } else if distance > band.leave && matches!(stretch.state, State::Preparing(_)) {
            stretch.state = State::Away;
        }
        if near && !matches!(stretch.state, State::Here(_)) {
            let State::Preparing(works) = std::mem::replace(&mut stretch.state, State::Away) else {
                continue;
            };
            let mut here = Vec::new();
            for (&piece, work) in stretch.pieces.iter().zip(works) {
                let collider = work.finish()?;
                let ground = (Name::new("Ground"), Ground(piece), Streamed, RigidBody::Static);
                here.push(commands.spawn((ground, collider, piece.place())).id());
            }
            stretch.state = State::Here(here);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every rectangle of ground of the first map: the pieces, then the yards.
    fn squares() -> Vec<Area> {
        let map = street::map();
        let half = PIECE_LENGTH / 2.0;
        let pieces = stretches(&map).into_iter().flat_map(|stretch| stretch.pieces);
        pieces
            .map(|piece| piece.area())
            .chain(yards(&map).into_iter().map(|middle| Area::around(middle, (half, half))))
            .collect()
    }

    #[test]
    fn little_ground_is_made_at_once() {
        let map = street::map();
        let stretches = stretches(&map);
        for (x, z) in map.stops().into_iter().chain(map.crossings()) {
            let made = |stretch: &&Stretch| stretch.area.distance(x, z) < stretch.prepared_at();
            let made: usize =
                stretches.iter().filter(made).map(|stretch| stretch.pieces.len()).sum();
            println!("{made} pieces at {x}, {z}");
            assert!(made <= 40, "{made} pieces at {x}, {z}");
        }
    }

    #[test]
    fn the_whole_map_has_ground_exactly_once() {
        let squares = squares();
        for (at, one) in squares.iter().enumerate() {
            assert!(squares[at + 1..].iter().all(|other| !one.overlaps(other)), "{one:?} twice");
        }
        let covered: f32 = squares.iter().map(|it| it.size().0 * it.size().1).sum();
        assert_eq!(covered, 1020.0 * 400.0 + 60.0 * (100.0 + 660.0));
    }

    #[test]
    fn neighbours_meet_without_a_step() {
        let map = street::map();
        let relief = street::relief();
        let grids: Vec<_> = stretches(&map)
            .into_iter()
            .flat_map(|stretch| stretch.pieces)
            .map(|piece| (piece, piece.collider(&relief.within(&piece.area())).unwrap()))
            .collect();
        let height = |x: f32, z: f32| -> Vec<f32> {
            let near = grids.iter().filter(|(piece, _)| piece.area().contains(x, z));
            near.filter_map(|(piece, collider)| {
                let from = Vec3::new(x, 5.0, z);
                let at = piece.place().translation;
                let hit = collider.cast_ray(at, Quat::IDENTITY, from, Vec3::NEG_Y, 9.0, true);
                hit.map(|(distance, _)| 5.0 - distance)
            })
            .collect()
        };
        for (piece, _) in &grids {
            let area = piece.area();
            let (width, length) = area.size();
            for step in 1..60u8 {
                let share = f32::from(step) / 60.0;
                let (x, z) = (area.low.0 + share * width, area.low.1 + share * length);
                for (x, z) in [(x, area.low.1), (area.low.0, z)] {
                    let heights = height(x, z);
                    // The ground of a yard is at 0.
                    let alone = heights.len() == 1 && map.has_ground(x - 0.1, z - 0.1);
                    let other = if alone { Some(0.0) } else { heights.get(1).copied() };
                    let gap = other.map_or(0.0, |other| (heights[0] - other).abs());
                    assert!(gap < 0.03, "a step of {gap} m at {x}, {z}");
                }
            }
        }
    }
}
