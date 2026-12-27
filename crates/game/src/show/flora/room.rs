//! What stands beside the plants. No leaf and no blade of grass goes through it.

use std::{collections::HashMap, f32::consts::TAU};

use benskin_sim::{
    clutter::clutter,
    map::{Area, Lot, Map},
};
use bevy::prelude::*;

use super::{Detail, grown};
use crate::{ground::Town, town_look::Look};

/// A plant never reaches further from its foot, in metres.
const REACHES: f32 = 6.0;
/// Roofs and awnings stand out this much, in metres.
const STANDS_OUT: f32 = 0.2;
/// How wide half a tuft of grass is, more or less, in metres.
const HALF_A_TUFT: f32 = 0.25;
/// What is lower than this is no wall but a pot of flowers or a bench, in metres.
const WALL: f32 = 2.0;
/// How many sides a tree tries to turn to the street.
const TURNS: u8 = 12;

/// Every building, vehicle and other solid thing of a map, with its height.
#[derive(Resource, Debug, Clone, Default)]
pub(crate) struct Solid(Vec<(Lot, f32)>);

/// Measures the map before anything stands on it.
pub(super) fn measure(mut commands: Commands, town: Option<Res<Town>>) {
    commands.insert_resource(town.map(|town| Solid::of(town.0.shown())).unwrap_or_default());
}

impl Solid {
    pub(crate) fn of(map: &Map) -> Self {
        let buildings = map.buildings().into_iter().map(|it| (it.area, it.height));
        let vehicles = map.vehicles().into_iter().map(|it| (it.area, it.kind.size().2));
        let kept = clutter(map).into_iter().map(|it| (it.area, it.kind.size().2));
        let objects = map.objects().into_iter().filter_map(|it| {
            let is_plant = Look::Object(it.kind).is_plant();
            it.solid().zip(it.kind.trunk()).filter(|_| !is_plant).map(|(lot, it)| (lot, it.2))
        });
        Self(buildings.chain(vehicles).chain(kept).chain(objects).collect())
    }

    /// The same things inside `area`, faster to ask.
    pub(crate) fn within(&self, area: &Area) -> Self {
        let near = |(lot, _): &&(Lot, f32)| lot.grown(HALF_A_TUFT).overlaps(area);
        Self(self.0.iter().filter(near).copied().collect())
    }

    /// Whether a tuft of grass has room here.
    pub(crate) fn has_room(&self, x: f32, z: f32) -> bool {
        self.0.iter().all(|(lot, _)| lot.distance(x, z) > HALF_A_TUFT)
    }
}

/// The corners of each kind of plant, once something stands close to one.
#[derive(Resource, Debug, Default)]
pub(crate) struct Shapes(HashMap<Look, Vec<Vec3>>);

/// Two trees of one kind differ: each has its own size, and turns another side to the street. It
/// turns further, and stays smaller, where a branch would grow through a wall.
pub(crate) fn as_it_grew(look: Look, foot: Vec3, solid: &Solid, shapes: &mut Shapes) -> Transform {
    if !look.is_plant() || matches!(look, Look::Beside(_)) {
        return Transform::IDENTITY;
    }
    let own = |by: Vec2| (foot.xz().dot(by).sin() * 437.5).rem_euclid(1.0);
    let (turn, size) = (own(Vec2::new(1.3, 7.7)), 0.86 + 0.3 * own(Vec2::new(5.1, 2.9)));
    let grown_so = |turn: f32, size: f32| {
        Transform::from_rotation(Quat::from_rotation_y(turn * TAU)).with_scale(Vec3::splat(size))
    };
    let first = grown_so(turn, size);
    let near: Vec<(Lot, f32)> = solid
        .0
        .iter()
        .filter(|(lot, _)| lot.distance(foot.x, foot.z) < REACHES)
        .map(|&(lot, high)| (lot.grown(STANDS_OUT), high))
        .collect();
    if near.is_empty() {
        return first;
    }
    let shape = shapes.0.entry(look).or_insert_with(|| {
        grown(look, Detail::Some).unwrap_or_default().faces().into_iter().flatten().collect()
    });
    // How many corners are inside a wall, then inside anything: a leaf over a pot of flowers is
    // better than one through a wall.
    let inside = |place: &Transform| {
        let corners = shape.iter().map(|&at| foot + place.transform_point(at));
        corners.fold((0_usize, 0_usize), |(walls, all), at| {
            let mut around = near
                .iter()
                .filter(|(lot, high)| at.y - foot.y < *high && lot.contains(at.x, at.z))
                .peekable();
            let is_inside = around.peek().is_some();
            let is_in_a_wall = around.any(|(_, high)| *high >= WALL);
            (walls + usize::from(is_in_a_wall), all + usize::from(is_inside))
        })
    };
    let sizes = [1.0, 0.85, 0.7, 0.55].map(|share| size * share);
    let all = sizes.into_iter().flat_map(|size| {
        (0..TURNS).map(move |step| grown_so(turn + f32::from(step) / f32::from(TURNS), size))
    });
    let mut best = (inside(&first), first);
    for place in all {
        if best.0 == (0, 0) {
            break;
        }
        let count = inside(&place);
        if count < best.0 {
            best = (count, place);
        }
    }
    best.1
}
