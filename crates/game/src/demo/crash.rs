//! The bike rides by itself into something that stands on the map.

use benskin_sim::map::{BuildingKind, Lot, Map, Object};
use bevy::prelude::*;

use super::{Scene, Unit, place::Start, unit};
use crate::{bike, street};

/// How far the bike starts from what it hits, in metres.
const AWAY: f32 = 9.0;
/// 45 km/h, in metres per second.
const SPEED: f32 = 12.5;
/// The bench of the first crossroads, as `x` and `z`.
const BENCH: Vec2 = Vec2::new(6.5, -8.0);
/// The middle of the street of the traders, and the way to people who shop there.
const MARKET: Start = Start { at: Vec2::new(-52.3, 90.0), towards: Vec2::new(-0.952, -0.305) };

pub(super) const UNITS: &[Unit] = &[
    unit("bench", "A wooden bench, which breaks", |_, scene| {
        let at = BENCH + Vec2::Y * AWAY;
        rides(scene, Some(Start { at, towards: Vec2::NEG_Y }));
    }),
    unit("stall", "A market stand, which flies apart", |_, scene| {
        rides(scene, building(&[BuildingKind::Stall]));
    }),
    unit("market", "People who shop at the market, and who fall or jump", |_, scene| {
        rides(scene, Some(MARKET));
    }),
    unit("wall", "The wall of a house", |_, scene| {
        rides(scene, building(&[BuildingKind::House, BuildingKind::Shop]));
    }),
    unit("car", "The rear of a parked vehicle", |_, scene| rides(scene, vehicle())),
];

fn rides(scene: &mut Scene, start: Option<Start>) {
    if let Some(start) = start {
        scene.start = start;
    }
    scene.speed = Some(SPEED);
}

/// Before the front of the nearest building of these kinds with a free way to it.
fn building(kinds: &[BuildingKind]) -> Option<Start> {
    let map = street::map();
    let found = map.buildings().into_iter().filter(|it| kinds.contains(&it.kind));
    nearest(&map, found.map(|it| (it.area, Vec2::from(it.towards))))
}

/// Behind the nearest vehicle with a free way to it.
fn vehicle() -> Option<Start> {
    let map = street::map();
    nearest(&map, map.vehicles().into_iter().map(|it| (it.area, -Vec2::from(it.towards))))
}

/// The start closest to that of the game from which a bike reaches one of these, each with the way
/// from which it comes.
fn nearest(map: &Map, targets: impl Iterator<Item = (Lot, Vec2)>) -> Option<Start> {
    let solid = solid(map);
    let starts = targets.filter_map(|(target, from)| {
        let middle = Vec2::from(target.middle());
        let edge = (0..).map(f32::from as fn(u8) -> f32).map(|step| step / 4.0);
        let edge = edge.take(80).find(|&out| !contains(&target, middle + from * out))?;
        let is_free = (0..=AWAY as u8).all(|metre| {
            let at = middle + from * (edge + bike::SIZE.z / 2.0 + f32::from(metre));
            let others = solid.iter().filter(|it| **it != target);
            map.has_ground(at.x, at.y)
                && others.into_iter().all(|it| it.distance(at.x, at.y) > bike::SIZE.x)
        });
        let at = middle + from * (edge + bike::SIZE.z / 2.0 + AWAY);
        is_free.then_some(Start { at, towards: -from })
    });
    starts.min_by(|one, other| one.at.length().total_cmp(&other.at.length()))
}

fn contains(lot: &Lot, at: Vec2) -> bool {
    lot.contains(at.x, at.y)
}

fn solid(map: &Map) -> Vec<Lot> {
    let mut solid: Vec<Lot> = map.buildings().into_iter().map(|it| it.area).collect();
    solid.extend(map.vehicles().into_iter().map(|it| it.area));
    solid.extend(map.objects().iter().filter_map(Object::solid));
    let post = |at| Lot::around(at, (0.1, 0.1), (1.0, 0.0));
    solid.extend(map.lamps().iter().map(|lamp| post(lamp.at)));
    solid
}
