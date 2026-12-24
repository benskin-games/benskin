//! The main street of the first neighbourhood: speed bumps, potholes, puddles and goats that a
//! person placed. The rest of the map comes from `benskin_sim::map`.

use std::f32::consts::FRAC_PI_2;

use avian3d::prelude::*;
use benskin_sim::{
    hazard::Source,
    map::{Area, Map, Pit},
    relief::{Hole, Relief},
};
use bevy::prelude::*;

use crate::{
    ground::Shape,
    hazard::{POTHOLE_SIZE, PUDDLE_SIZE, goat, pothole, puddle},
    weather::Water,
};

/// Half the length of the main street inside the neighbourhood, in metres. A road goes on after its
/// far end.
pub const HALF_LENGTH: f32 = 300.0;
/// The end of the road out of the neighbourhood, along `z`, in metres.
pub const FAR_END: f32 = -860.0;
/// Width of the ground on both sides of the main street, in metres.
pub const WIDTH: f32 = 60.0;
/// Length of a bump across the street, in metres.
pub const BUMP_LENGTH: f32 = 8.0;
/// Radius of the cylinder whose top sticks out of the ground, in metres.
pub const BUMP_RADIUS: f32 = 3.25;

const BUMP_HEIGHT: f32 = 0.1;

/// The same seed always gives the same street.
pub const SEED: u32 = 21;

const BUMPS: [f32; 3] = [-60.0, -95.0, -130.0];
// The middle stays clear until z = -175: the tests ride there to judge one thing at a time.
const POTHOLES: [(f32, f32); 5] =
    [(1.6, -35.0), (-1.6, -78.0), (-1.4, -112.0), (0.0, -190.0), (1.5, -225.0)];
const PUDDLES: [(f32, f32); 4] = [(2.2, -48.0), (-2.3, -85.0), (0.5, -205.0), (-1.5, -250.0)];
/// Low places that only hold water once it rains. Their damp earth shows where they are.
const RAIN_PUDDLES: [(f32, f32); 8] = [
    (-2.8, -26.0),
    (2.7, -74.0),
    (2.8, -110.0),
    (-2.6, -146.0),
    (2.6, -162.0),
    (-1.0, -176.0),
    (1.0, -238.0),
    (0.0, -275.0),
];
const GOATS: [(f32, f32); 3] = [(-4.0, -180.0), (3.0, -215.0), (-2.0, -265.0)];

const POTHOLE_DEPTH: f32 = 0.06;
/// How far the rim of a pothole reaches beyond the part that shakes the bike.
const POTHOLE_RIM: f32 = 1.6;
const DIP_DEPTH: f32 = 0.12;
/// How far the dip around a puddle reaches beyond the water.
const DIP_RIM: f32 = 1.5;

/// A bump that shakes the passenger.
#[derive(Component)]
pub struct Bump;

/// Spawns the street.
pub struct StreetPlugin;

impl Plugin for StreetPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn.in_set(crate::Builds::Street));
    }
}

/// The hole in the ground under a pothole centred at `x`, `z`.
///
/// It is shallow on purpose. The kick of the pothole is what shakes the client, and a steeper hole
/// would shake them a second time.
#[must_use]
pub fn hole(x: f32, z: f32) -> Hole {
    Hole {
        x,
        z,
        half_width: POTHOLE_SIZE.x / 2.0 * POTHOLE_RIM,
        half_length: POTHOLE_SIZE.z / 2.0 * POTHOLE_RIM,
        depth: POTHOLE_DEPTH,
        holds_water: false,
    }
}

/// The dip in the ground under a puddle centred at `x`, `z`.
#[must_use]
pub fn dip(x: f32, z: f32) -> Hole {
    Hole {
        x,
        z,
        half_width: PUDDLE_SIZE.x / 2.0 * DIP_RIM,
        half_length: PUDDLE_SIZE.z / 2.0 * DIP_RIM,
        depth: DIP_DEPTH,
        holds_water: true,
    }
}

/// Every puddle of the street: its place and what fills it.
fn puddles() -> impl Iterator<Item = (f32, f32, Source)> {
    let lasting = PUDDLES.map(|(x, z)| (x, z, Source::Lasting));
    let rain = RAIN_PUDDLES.map(|(x, z)| (x, z, Source::Rain));
    lasting.into_iter().chain(rain)
}

/// The map that the game plays on.
#[must_use]
pub fn map() -> Map {
    Map::first(SEED)
}

/// The holes that the map digs. The main street already has its own.
#[must_use]
pub fn pits(map: &Map) -> Vec<Pit> {
    map.pits(&[Area::around((0.0, 0.0), (6.0, HALF_LENGTH))])
}

/// The uneven ground of the map, with a hole under each pothole and each puddle.
#[must_use]
pub fn relief() -> Relief {
    let map = map();
    let pits = pits(&map).into_iter().map(
        |Pit { at: (x, z), water }| {
            if water.is_some() { dip(x, z) } else { hole(x, z) }
        },
    );
    let holes = POTHOLES.into_iter().map(|(x, z)| hole(x, z));
    let dips = puddles().map(|(x, z, _)| dip(x, z));
    Relief::of(&map, BUMPS.to_vec()).with_holes(holes.chain(dips).chain(pits).collect())
}

fn spawn(mut commands: Commands, shape: Res<Shape>) {
    let rim = |x, z| shape.0.rim(x, z);
    for z in BUMPS {
        commands.spawn((
            Name::new("Bump"),
            Bump,
            RigidBody::Static,
            Collider::cylinder(BUMP_RADIUS, BUMP_LENGTH),
            Transform::from_xyz(0.0, rim(0.0, z) + BUMP_HEIGHT - BUMP_RADIUS, z)
                .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
        ));
    }
    for (x, z) in POTHOLES {
        commands.spawn(pothole(x, z)).insert(Transform::from_xyz(x, rim(x, z), z));
    }
    for (x, z, source) in puddles() {
        let water = Water { hole: dip(x, z), rim: rim(x, z), source };
        commands.spawn(puddle(x, z)).insert((water.place(0.0), Visibility::default(), water));
    }
    for (x, z) in GOATS {
        commands.spawn(goat(x, z));
    }
}
