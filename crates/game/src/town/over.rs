//! What stands around a gate goes on while the next map takes over.

use std::collections::HashMap;

use benskin_sim::map::Pit;
use bevy::prelude::*;

use super::{All, Thing, Things, water_at};
use crate::{
    ground::Shape,
    power::PoleNumber,
    travel::{Over, ThisMap},
};

/// The same thing stands this close to its place on both maps of a gate, in metres.
const SAME: f32 = 0.1;
/// Side of the squares that sort them, in metres.
const SAME_CELL: f32 = 2.0;

impl Thing {
    /// Whether this is the same kind of thing.
    fn is_like(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Building(one), Self::Building(other)) => {
                (one.kind, one.variant) == (other.kind, other.variant)
            }
            (
                Self::Object(one) | Self::Pole(one, _),
                Self::Object(other) | Self::Pole(other, _),
            ) => one.kind == other.kind,
            (Self::Vehicle(one), Self::Vehicle(other)) => one.kind == other.kind,
            (Self::Lamp(_), Self::Lamp(_)) => true,
            (Self::Hole(one), Self::Hole(other)) => one.water == other.water,
            (Self::Kept(one), Self::Kept(other)) => one.kind == other.kind,
            _ => false,
        }
    }
}

/// What stands around a gate is on both maps: it stays there while the next one takes over.
pub(super) fn go_on(
    mut commands: Commands,
    (map, shape, over): (ThisMap, Res<Shape>, Res<Over>),
    mut things: ResMut<Things>,
) {
    let soils = map.town.0.shown().soils();
    let All(all) = map.part();
    let before = std::mem::take(&mut *things);
    let cell = |at: Vec2| (at / SAME_CELL).floor().as_ivec2();
    // What is there now, and what a bike broke, by its place on this map.
    let mut old: HashMap<IVec2, Vec<(Vec2, Thing, Option<Entity>)>> = HashMap::new();
    let here = before.all.into_iter().filter(|it| it.2.is_some());
    let broken = before.broken.into_iter().map(|(at, thing)| (at, thing, None));
    for (at, thing, entity) in here.chain(broken) {
        let at = over.flat(at);
        old.entry(cell(at)).or_default().push((at, thing, entity));
    }
    let mut now = Things { started: true, ..default() };
    for (at, thing, _) in all {
        let near = [-1, 1].map(|step| at + Vec2::splat(SAME * step as f32));
        let (low, high) = (cell(near[0]), cell(near[1]));
        let mut same = None;
        for cell in [low, IVec2::new(low.x, high.y), IVec2::new(high.x, low.y), high] {
            let Some(there) = old.get_mut(&cell) else { continue };
            let found =
                there.iter().position(|it| it.0.distance(at) < SAME && it.1.is_like(&thing));
            if let Some(found) = found {
                same = Some(there.swap_remove(found));
                break;
            }
        }
        match same {
            Some((.., None)) => now.broken.push((at, thing)),
            Some((_, _, Some(entity))) => {
                over.keep(entity);
                // Each map has its own numbers for its poles.
                let mut kept = commands.entity(entity);
                kept.remove::<PoleNumber>();
                if let Thing::Pole(_, number) = thing {
                    kept.insert(number);
                }
                if let Thing::Hole(Pit { water: Some(source), .. }) = thing {
                    kept.insert(water_at(at, source, &shape, &soils));
                }
                now.all.push((at, thing, Some(entity)));
            }
            None => now.all.push((at, thing, None)),
        }
    }
    *things = now;
}
