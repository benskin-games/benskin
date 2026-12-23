//! The ground: pieces that the bike rides on and that the player sees.
//!
//! The collider and the meshes of a piece are each a [`Grid`] of the same shape. The meshes have
//! fewer corners, except on the road near the bike, where both have the same ones.

use avian3d::prelude::*;
use benskin_sim::relief::Relief;
use bevy::prelude::*;

use crate::street;

/// Length of a piece along the street, in metres.
pub const PIECE_LENGTH: f32 = 20.0;

/// The shape of the ground. Without one, the game uses the uneven ground of the street.
#[derive(Resource, Clone)]
pub struct Shape(pub Relief);

impl Default for Shape {
    fn default() -> Self {
        Self(street::relief())
    }
}

/// A piece of the ground everything rests on. Its origin is the middle of the piece, at height 0.
#[derive(Component)]
pub struct Ground;

/// Spawns the ground.
pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shape>().add_systems(Startup, spawn);
    }
}

/// Rows of cells along a piece of the collider: 25 cm each.
pub const ROWS: u16 = 80;
/// Columns of cells across the road of the collider: 25 cm each.
const ROAD_COLUMNS: u16 = 48;
/// The road is this wide on each side of the middle, in metres.
const ROAD: f32 = 6.0;
/// Beside the road, the columns move apart: distances from the middle, in metres.
const SIDES: [f32; 4] = [8.0, 12.0, 19.0, street::WIDTH / 2.0];

/// Where the corners of the collider are across the street, from left to right.
#[must_use]
pub fn columns() -> Vec<f32> {
    let road = (0..=ROAD_COLUMNS)
        .map(|column| ROAD * (2.0 * f32::from(column) / f32::from(ROAD_COLUMNS) - 1.0));
    let left = SIDES.iter().rev().map(|side| -side);
    left.chain(road).chain(SIDES).collect()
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
    /// The piece centred at `z` along the street, with corners at these places across it.
    #[must_use]
    pub fn new(relief: &Relief, z: f32, columns: &[f32], rows: u16) -> Self {
        let mut corners = Vec::new();
        for row in 0..=rows {
            let along = PIECE_LENGTH * (f32::from(row) / f32::from(rows) - 0.5);
            corners
                .extend(columns.iter().map(|&x| Vec3::new(x, relief.height(x, z + along), along)));
        }

        let columns = columns.len() as u32;
        let mut triangles = Vec::new();
        for row in 0..u32::from(rows) {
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

/// The middle of each piece along the street.
fn middles() -> impl Iterator<Item = f32> {
    let pieces = (street::HALF_LENGTH * 2.0 / PIECE_LENGTH) as u16;
    (0..pieces).map(|piece| (f32::from(piece) + 0.5) * PIECE_LENGTH - street::HALF_LENGTH)
}

fn spawn(mut commands: Commands, shape: Res<Shape>) -> Result {
    for z in middles() {
        let grid = Grid::new(&shape.0, z, &columns(), ROWS);
        // Without this flag, the bike trips on the edges between two triangles.
        let flags = TrimeshFlags::FIX_INTERNAL_EDGES;
        commands.spawn((
            Name::new("Ground"),
            Ground,
            RigidBody::Static,
            Collider::try_trimesh_with_config(grid.corners, grid.triangles, flags)?,
            Transform::from_xyz(0.0, 0.0, z),
        ));
    }
    Ok(())
}
