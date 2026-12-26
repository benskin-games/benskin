//! The main street of the first neighbourhood: potholes, puddles and goats that a
//! person placed. The rest of the map comes from `benskin_sim::map`.

use std::sync::OnceLock;

use benskin_sim::{
    hazard::Source,
    map::{Area, Map, Pit, STRIP},
    region::Region,
    relief::{Hole, Relief},
};
use bevy::prelude::*;

use crate::{
    bumps,
    ground::{Shape, Town},
    hazard::{POTHOLE_SIZE, PUDDLE_SIZE, goat, pothole, puddle},
    travel::{MapStage, OnEachMap},
    weather::Water,
};

/// How far the main street of the large town goes at most from its middle, in metres.
pub const HALF_LENGTH: f32 = 300.0;
/// The two ends of the main street of the large town, along `z`, in metres. Bent roads go on there.
pub const ENDS: (f32, f32) = (-330.0, 230.0);
/// Width of the ground on both sides of the main street, in metres.
pub const WIDTH: f32 = 60.0;

/// The same seed always gives the same street.
pub const SEED: u32 = 21;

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

/// No hole is closer than this to a speed bump, in metres along the street.
const FREE_AROUND_A_BUMP: f32 = 4.0;
const POTHOLE_DEPTH: f32 = 0.06;
/// How far the rim of a pothole reaches beyond the part that shakes the bike.
const POTHOLE_RIM: f32 = 1.6;
const DIP_DEPTH: f32 = 0.12;
/// How far the dip around a puddle reaches beyond the water.
const DIP_RIM: f32 = 1.5;

/// Spawns the street.
pub struct StreetPlugin;

impl Plugin for StreetPlugin {
    fn build(&self, app: &mut App) {
        app.on_each_map(MapStage::Now, || {
            (spawn, bumps::spawn).chain().in_set(crate::Builds::Street)
        });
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

/// The map that the game plays on. It takes long to make, so it is made once.
#[must_use]
pub fn map() -> Map {
    static MAP: OnceLock<Map> = OnceLock::new();
    MAP.get_or_init(|| Map::first(SEED)).clone()
}

/// The holes that the map digs. The main street already has its own.
#[must_use]
pub fn pits(map: &Map) -> Vec<Pit> {
    if let Some(all) = map.and_behind(pits) {
        return all;
    }
    // Beside the main road, the ground has too few corners to show a hole of another street.
    let strip = is_dug_by_hand(map).then(|| Area::around((0.0, 0.0), (STRIP, HALF_LENGTH)));
    let mut taken: Vec<_> = strip.into_iter().collect();
    // Nobody digs into a speed bump.
    taken.extend(map.bumps.iter().map(|bump| bump.area(FREE_AROUND_A_BUMP).bounds()));
    map.pits(&taken)
}

/// The uneven ground of the large town. It is made once too.
#[must_use]
pub fn relief() -> Relief {
    static RELIEF: OnceLock<Relief> = OnceLock::new();
    RELIEF.get_or_init(|| relief_of(&map())).clone()
}

/// Whether a person placed the holes, the puddles and the goats of its main street.
fn is_dug_by_hand(map: &Map) -> bool {
    map.region == Region::LargeTown
}

/// The uneven ground of a map, with a hole under each pothole and each puddle.
#[must_use]
pub fn relief_of(map: &Map) -> Relief {
    let own = own_relief(map.alone());
    own.and_behind(map, own_relief)
}

fn own_relief(map: &Map) -> Relief {
    let pits = pits(map).into_iter().map(
        |Pit { at: (x, z), water }| {
            if water.is_some() { dip(x, z) } else { hole(x, z) }
        },
    );
    let by_hand = is_dug_by_hand(map);
    let holes = POTHOLES.into_iter().filter(|_| by_hand).map(|(x, z)| hole(x, z));
    let dips = puddles().filter(|_| by_hand).map(|(x, z, _)| dip(x, z));
    Relief::of(map).with_holes(holes.chain(dips).chain(pits).collect())
}

fn spawn(mut commands: Commands, shape: Res<Shape>, town: Res<Town>) {
    if !is_dug_by_hand(&town.0) {
        return;
    }
    let soils = town.0.soils();
    let rim = |x, z| shape.0.rim(x, z);
    for (x, z) in POTHOLES {
        commands.spawn(pothole(x, z)).insert(Transform::from_xyz(x, rim(x, z), z));
    }
    for (x, z, source) in puddles() {
        let water = Water { hole: dip(x, z), rim: rim(x, z), source, drinks: soils.drinks(x, z) };
        commands.spawn(puddle(x, z)).insert((water.place(0.0), Visibility::default(), water));
    }
    for (x, z) in GOATS {
        commands.spawn(goat(x, z));
    }
}
