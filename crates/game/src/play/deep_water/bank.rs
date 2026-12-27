//! The nearest dry place beside the water, for someone whom the water took before they were anywhere
//! safe on this map: they came to it while they sank, or got off the bike in the river.

use std::f32::consts::TAU;

use benskin_sim::{
    grove,
    map::{Area, Map},
};
use bevy::prelude::*;

use super::SAFE;

/// Looks this far, in rings this far from each other, in metres.
const FARTHEST: f32 = 80.0;
const RING: f32 = 2.0;
/// So many places on each ring.
const PLACES: u8 = 24;
/// Room for a bike: this far from each wall, thing and trunk, and from the edge of the ground, in metres.
const ROOM: f32 = 2.0;

/// The nearest place around `at` where a bike has room on dry ground.
pub(super) fn nearest(map: &Map, groves: Option<&grove::Groves>, at: Vec2) -> Option<Vec2> {
    let rings = (1..=(FARTHEST / RING) as u8).map(|ring| f32::from(ring) * RING);
    let places = rings.flat_map(|away| {
        (0..PLACES).map(move |turn| {
            at + Vec2::from_angle(TAU * f32::from(turn) / f32::from(PLACES)) * away
        })
    });
    places.into_iter().find(|&place| is_free(map, groves, place))
}

fn is_free(map: &Map, groves: Option<&grove::Groves>, at: Vec2) -> bool {
    let Vec2 { x, y: z } = at;
    let around = [(ROOM, 0.0), (-ROOM, 0.0), (0.0, ROOM), (0.0, -ROOM)];
    let is_clear = |area: &Area| area.distance(x, z) >= ROOM;
    around.iter().all(|by| map.has_ground(x + by.0, z + by.1))
        && !map.waters.is_near(x, z, SAFE)
        && map.buildings().iter().all(|it| it.area.distance(x, z) >= ROOM)
        && map.vehicles().iter().all(|it| it.area.distance(x, z) >= ROOM)
        && map.objects().iter().all(|it| at.distance(it.at.into()) >= ROOM)
        && groves.is_none_or(|groves| {
            let trees = groves.trees(&Area::around(at.into(), (ROOM, ROOM)));
            trees.iter().all(|tree| is_clear(&Area::around(tree.at, (0.0, 0.0))))
        })
}
