//! The ground: pieces that the bike rides on and that the player sees.
//!
//! The collider and the meshes of a piece are each a [`Grid`] of the same shape. The meshes have
//! fewer corners, except on the road near the bike, where both have the same ones.
//!
//! Only the pieces around the driver exist. They come and go by stretches of road, and level yards
//! fill the rest of the map.

use avian3d::prelude::*;
use benskin_sim::{
    map::{Area, Map, STRIP},
    region::Gate,
    relief::Relief,
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    bike,
    on_foot::Player,
    street,
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, ThisMap},
    work::Work,
};

mod banks;
mod dam;
pub(crate) mod decks;
mod grid;
mod quays;
mod tiles;

pub use banks::{Banks, Span};
pub use dam::Works;
pub use decks::Decks;
use grid::main_columns;
pub use grid::{
    Grid, ROWS, SIDE_CELLS, WITH_A_STREET, columns, even, smooth_grid, stretches, yards, yards_grid,
};
pub(crate) use grid::{YARD_CELLS, squares};
use grid::{blocks, is_sloped};
pub use quays::Berth;
pub use tiles::{DISTANT_BULGE, FAR_BULGE, far_grid, near_grid};

/// Length of a piece along its street, in metres.
pub const PIECE_LENGTH: f32 = 20.0;
const HALF_PIECE: f32 = PIECE_LENGTH / 2.0;
/// How far from the bike a stretch of the main street exists, in metres. Other riders have physics
/// up to 85 m from the player, and they need ground.
const HERE: Band = Band { enter: 100.0, leave: 130.0 };
/// The same for the other streets, where no other rider goes: further than the player sees holes.
const HERE_BESIDE: Band = Band { enter: 40.0, leave: 70.0 };
/// The work on a stretch starts this much before it exists, in metres: 0.7 seconds at 162 km/h with the
/// turbo. The slowest stretch takes less than 0.1 seconds, even in a build for tests.
const PREPARED: f32 = 30.0;
/// The same for the other streets: many of them can be near at once, and riders are slower there.
const PREPARED_BESIDE: f32 = 15.0;

/// A rider who comes in is this near to the gate, in metres.
const COMES_IN: f32 = 40.0;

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

/// The smooth ground behind the houses. It is always there.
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

    /// The middles of the squares that it covers: the main street is three wide.
    pub fn squares(&self) -> impl Iterator<Item = (f32, f32)> {
        let (low, high) = (self.area().low.0 + HALF_PIECE, self.area().high.0);
        let xs = std::iter::successors(Some(low), |x| Some(x + PIECE_LENGTH));
        let z = self.middle.1;
        xs.take_while(move |&x| x < high).map(move |x| (x, z))
    }

    fn place(&self) -> Transform {
        Transform::from_xyz(self.middle.0, 0.0, self.middle.1)
    }

    /// The shape of what the bike rides on.
    pub(crate) fn grid(&self, relief: &Relief) -> Grid {
        match self.road {
            Road::Main { left, right } => {
                Grid::over(relief, self.middle, &main_columns(left, right), &even(ROWS))
            }
            _ => Grid::over(relief, self.middle, &even(SIDE_CELLS), &even(SIDE_CELLS)),
        }
    }

    /// What the bike rides on.
    fn collider(&self, relief: &Relief) -> Result<Collider> {
        let grid = self.grid(relief);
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
        let area = areas.reduce(Area::with).unwrap_or(Area::around((0.0, 0.0), (0.0, 0.0)));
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
            .makes_ahead::<Floors>()
            .makes_ahead::<banks::Shores>()
            .makes_ahead::<decks::Planks>()
            .on_each_map(MapStage::Now, || {
                (spawn, banks::spawn, quays::spawn, dam::spawn, decks::spawn)
                    .in_set(crate::Builds::Ground)
            })
            .on_each_map(MapStage::After, || load_around_the_bike)
            .add_systems(FixedUpdate, load_around_the_bike.before(bike::drive));
    }
}

/// The stretches of a map, and what is solid between them.
struct Floors(Vec<Stretch>, Result<Collider>);

impl OfAMap for Floors {
    fn of(town: &Town, shape: &Shape) -> Self {
        let (corners, triangles) = yards_grid(&shape.0, town.0.shown());
        let flags = TrimeshFlags::FIX_INTERNAL_EDGES;
        let yards = Collider::try_trimesh_with_config(corners, triangles, flags);
        let mut stretches = stretches(town.0.shown());
        // Where a rider comes in, the ground must be there in the same frame.
        for stretch in &mut stretches {
            let near = |gate: &Gate| {
                stretch.area.distance(gate.at.0, gate.at.1) < stretch.band().enter + COMES_IN
            };
            if town.0.gates.iter().any(near) {
                let colliders = stretch
                    .pieces
                    .iter()
                    .map(|piece| Work::done(piece.collider(&shape.0.within(&piece.area()))));
                stretch.state = State::Preparing(colliders.collect());
            }
        }
        Self(stretches, yards.map_err(Into::into))
    }
}

fn spawn(mut commands: Commands, map: ThisMap) -> Result {
    let Floors(stretches, yards) = map.part();
    for stretch in stretches {
        let (x, z) = stretch.area.middle();
        let place = Transform::from_xyz(x, 0.0, z);
        commands.spawn((Name::new("Stretch"), stretch, place, Visibility::default()));
    }
    commands.spawn((Name::new("Yards"), Yards, RigidBody::Static, yards?, Transform::default()));
    Ok(())
}

/// Makes the stretches near the player, and removes the ones far from it. Where the player is decides
/// when a stretch appears, never how fast the other thread works: the same ride stays the same.
pub(crate) fn load_around_the_bike(
    mut commands: Commands,
    shape: Res<Shape>,
    player: Player,
    mut stretches: Query<&mut Stretch>,
) -> Result {
    let Vec3 { x, z, .. } = player.place().translation;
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
mod tests;
