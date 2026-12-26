//! The poles and the cables of the electric network around the player. The rules are in
//! `benskin_sim::power`, and `show/cables.rs` draws the cables.
//!
//! A low wire is in the way of the player's bike. It meets nobody else: people bend down, and the
//! others know their street.

use avian3d::prelude::*;
use benskin_sim::{
    crash::Obstacle,
    power::{
        Cable, CableKind, End, IN_THE_WAY, Network, POINTS, hang,
        high::{FEET, HighVoltage, WIRES},
    },
};
use bevy::prelude::*;

use crate::{
    ground::{Shape, Town},
    parts::Obstructs,
    standing,
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, Over, RidesOver, ThisMap},
};

/// Only the bike of the player is on this layer.
pub(crate) const PLAYER_LAYER: LayerMask = LayerMask(1 << 3);
/// The low wires are on this one.
const WIRE_LAYER: LayerMask = LayerMask(1 << 4);
/// A bike has no height for its driver, so a low wire is solid down to here, in metres above the
/// ground.
const DOWN_TO: f32 = 0.4;
/// How thick this solid part is, in metres.
const THICK: f32 = 0.06;
/// Radius of a pole, in metres: a cable starts at its side.
const POLE_RADIUS: f32 = 0.1;

/// How deep the feet of a pylon go into the ground, so that none floats on a slope, in metres.
const SUNK: f32 = 0.12;
/// What stops a bike at each foot of a pylon: half its width, and its height.
const FOOT: (f32, f32) = (0.4, 3.0);

/// A pylon of the high voltage. Its origin is on the ground, between its feet, and the line goes
/// along its `x`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pylon;

/// The number of a pole in the [`Power`] of the town. Its origin is its foot.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PoleNumber(pub usize);

/// The electric network of the town, and the ground under it.
#[derive(Resource, Debug, Clone, Default)]
pub struct Power {
    /// Its poles and cables.
    pub network: Network,
    /// Where each pole stands before anything moves it.
    poles: Vec<Transform>,
    /// The height of the ground under the end of each cable. Only for those of a house.
    houses: Vec<f32>,
}

impl Power {
    fn new(network: Network, town: &Town, shape: &Shape) -> Self {
        let poles =
            network.poles.iter().map(|it| standing::upright(it.at, it.towards, shape)).collect();
        let buildings = town.0.shown().buildings();
        let houses = network.cables.iter().map(|cable| {
            let End::House { at, .. } = cable.to else { return 0.0 };
            let house = buildings.iter().find(|it| it.area.contains(at.0, at.1));
            house.map_or_else(
                || shape.0.height(at.0, at.1),
                |it| standing::building(it, shape).translation.y,
            )
        });
        let houses = houses.collect();
        Self { network, poles, houses }
    }

    /// Where a pole stands before anything moves it.
    #[must_use]
    pub fn standing(&self, pole: usize) -> Transform {
        self.poles[pole]
    }

    /// The points of a cable, from one end to the other. `pole` says where each pole is now, and
    /// `aside` how far along the crossbar the ends of a line are, in metres.
    #[must_use]
    pub fn points(
        &self,
        cable: usize,
        aside: f32,
        pole: impl Fn(usize) -> Transform,
    ) -> [Vec3; POINTS] {
        let Cable { kind, from, height, to, length } = self.network.cables[cable];
        let house = |(x, z): (f32, f32), height| Vec3::new(x, self.houses[cable] + height, z);
        let first = pole(from);
        let [one, other] = match to {
            End::Pole(to) => {
                let second = pole(to);
                // The crossbars of two poles may point the other way around.
                let turned =
                    first.rotation.mul_vec3(Vec3::Z).dot(second.rotation.mul_vec3(Vec3::Z));
                let there = if turned < 0.0 { -aside } else { aside };
                [(first, aside), (second, there)]
                    .map(|(pole, aside)| pole.transform_point(Vec3::new(0.0, height, aside)))
            }
            End::House { at, height: end } => {
                let end = house(at, end);
                let axis = first.transform_point(Vec3::Y * height);
                let out = (end - axis).with_y(0.0).normalize_or_zero();
                [axis + out * POLE_RADIUS, end]
            }
        };
        debug_assert!(kind == CableKind::Line || aside == 0.0);
        hang(one.to_array(), other.to_array(), length).map(Vec3::from)
    }
}

/// The points of each wire of the high voltage, for the spans that start or end this close to a place.
pub(crate) fn high_wires(
    high: &HighVoltage,
    at: Vec2,
    reach: f32,
) -> impl Iterator<Item = [Vec3; POINTS]> {
    let is_near = move |it: (f32, f32)| Vec2::from(it).distance(at) < reach;
    high.spans
        .iter()
        .filter(move |span| span.iter().any(|it| is_near(it.at)))
        .flat_map(|span| WIRES.map(|wire| HighVoltage::wire(span, wire).map(Vec3::from)))
}

/// Hangs the cables of the town.
pub(crate) struct PowerPlugin;

impl Plugin for PowerPlugin {
    fn build(&self, app: &mut App) {
        app.makes_ahead::<Lines>()
            .on_each_map(MapStage::Now, || build.in_set(crate::Builds::Power))
            .add_systems(RidesOver, keep_the_pylons);
    }
}

/// The solid part of a low wire.
#[derive(Component)]
pub struct LowWire(pub usize);

/// The network of a town, and the solid part of each low wire: its number, its middle and its shape.
struct Lines(Power, Vec<(usize, Vec3, Collider)>);

impl OfAMap for Lines {
    fn of(town: &Town, shape: &Shape) -> Self {
        let power = Power::new(Network::of(town.0.shown()), town, shape);
        let cables = power.network.cables.iter().enumerate();
        let low = cables.filter(|(_, cable)| cable.kind == CableKind::Low);
        let solids = low.filter_map(|(number, _)| {
            let points = power.points(number, 0.0, |pole| power.standing(pole));
            let middle = points[POINTS / 2];
            let solids: Vec<_> =
                points.windows(2).filter_map(|two| solid(two[0], two[1], middle, shape)).collect();
            (!solids.is_empty()).then(|| (number, middle, Collider::compound(solids)))
        });
        let solids = solids.collect();
        Self(power, solids)
    }
}

/// The pylons of the high voltage show from far away: those that both maps have stay.
fn keep_the_pylons(over: Res<Over>, pylons: Query<Entity, With<Pylon>>) {
    pylons.iter().for_each(|pylon| over.keep(pylon));
}

/// How far a pylon may be from its place after a ride over a gate, in metres.
const SAME: f32 = 1.0;

fn build(
    mut commands: Commands,
    map: ThisMap,
    shape: Res<Shape>,
    before: Query<(Entity, &Transform), With<Pylon>>,
) {
    let Lines(power, solids) = map.part();
    for (number, middle, solid) in solids {
        commands.spawn((
            Name::new("Low wire"),
            LowWire(number),
            Obstructs(Obstacle::Wood),
            RigidBody::Static,
            solid,
            CollisionLayers::new(WIRE_LAYER, PLAYER_LAYER),
            Transform::from_translation(middle),
        ));
    }
    let near = |one: Vec2, other: (f32, f32)| one.distance(other.into()) < SAME;
    let pylons = &power.network.high.pylons;
    for (old, place) in &before {
        if !pylons.iter().any(|it| near(place.translation.xz(), it.at)) {
            commands.entity(old).despawn();
        }
    }
    let is_there = |at| before.iter().any(|(_, place)| near(place.translation.xz(), at));
    for pylon in pylons.iter().filter(|it| !is_there(it.at)) {
        let along = Vec3::new(pylon.towards.0, 0.0, pylon.towards.1);
        let turn = Quat::from_rotation_arc(Vec3::X, along);
        let place = Transform::from_xyz(pylon.at.0, 0.0, pylon.at.1).with_rotation(turn);
        let feet = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .map(|(x, z)| Vec3::new(x * FEET, 0.0, z * FEET));
        let ground = feet.map(|foot| {
            let foot = place.transform_point(foot);
            shape.0.height(foot.x, foot.z)
        });
        let lowest = ground.into_iter().fold(f32::MAX, f32::min);
        let solid = feet.map(|foot| {
            let post = Collider::cuboid(2.0 * FOOT.0, FOOT.1, 2.0 * FOOT.0);
            (foot + Vec3::Y * FOOT.1 / 2.0, Quat::IDENTITY, post)
        });
        commands.spawn((
            Name::new("Pylon"),
            Pylon,
            Obstructs(Obstacle::Wall),
            RigidBody::Static,
            Collider::compound(solid.to_vec()),
            place.with_translation(place.translation.with_y(lowest - SUNK)),
        ));
    }
    commands.insert_resource(power);
}

/// What stops a bike under a piece of wire, if it hangs low enough. Seen from `origin`.
fn solid(from: Vec3, to: Vec3, origin: Vec3, shape: &Shape) -> Option<(Vec3, Quat, Collider)> {
    let middle = from.midpoint(to);
    let ground = shape.0.height(middle.x, middle.z);
    let top = middle.y - ground;
    if !(DOWN_TO..IN_THE_WAY).contains(&top) {
        return None;
    }
    let way = (to - from).with_y(0.0);
    let turn = Quat::from_rotation_y(f32::atan2(way.x, way.z));
    let place = middle.with_y(ground + f32::midpoint(top, DOWN_TO));
    Some((place - origin, turn, Collider::cuboid(THICK, top - DOWN_TO, way.length())))
}

#[cfg(test)]
mod tests;
