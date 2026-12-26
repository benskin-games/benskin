//! The edge of the ground: a bank of earth all around it, so that no bike rides off it.

use avian3d::prelude::*;
use benskin_sim::water::Waters;
use bevy::prelude::*;

use crate::{
    ground::Town,
    travel::{MapStage, OnEachMap},
};

/// How far the bank reaches over the ground, in metres. As much hangs over the void.
pub const REACH: f32 = 1.0;
/// Height of the bank above height 0, in metres. A pothole throws a bike far less high.
pub const HEIGHT: f32 = 1.4;
/// How far the bank goes under height 0, in metres: lower than any hole.
const FOOT: f32 = 0.6;
/// Over deep water, what stops a bike or a swimmer goes down to here, in metres.
const DEEP: f32 = 5.0;
/// Where a river or the sea leaves the map, the bank ends in steps of this length, in metres.
const STEP: f32 = 2.0;

/// One side of the bank: a box as large as its scale.
#[derive(Component)]
pub struct Bank;

/// Spawns the bank.
pub struct EdgePlugin;

impl Plugin for EdgePlugin {
    fn build(&self, app: &mut App) {
        app.on_each_map(MapStage::Now, || spawn.in_set(crate::Builds::Edge));
    }
}

/// The side of the bank between two corners of the ground: its middle and its size.
fn side(from: Vec2, to: Vec2, foot: f32) -> Transform {
    let middle = from.midpoint(to);
    let size = (to - from).abs() + 2.0 * REACH;
    Transform::from_xyz(middle.x, (HEIGHT - foot) / 2.0, middle.y).with_scale(Vec3::new(
        size.x,
        HEIGHT + foot,
        size.y,
    ))
}

/// An edge of the ground in parts, and whether each lies over lower ground beside water, where no
/// bank of earth can stand.
fn parts(waters: &Waters, from: Vec2, to: Vec2) -> Vec<(Vec2, Vec2, bool)> {
    let is_open = |at: Vec2| waters.bed(at.x, at.y) < 0.0;
    let steps = (from.distance(to) / STEP).round().max(1.0) as u16;
    let mut parts: Vec<(Vec2, Vec2, bool)> = Vec::new();
    for step in 0..steps {
        let at = |step: u16| from.lerp(to, f32::from(step) / f32::from(steps));
        let (start, end) = (at(step), at(step + 1));
        let open = is_open(start) || is_open(end);
        match parts.last_mut() {
            Some(last) if last.2 == open => last.1 = end,
            _ => parts.push((start, end, open)),
        }
    }
    parts
}

fn spawn(mut commands: Commands, town: Res<Town>) {
    for (from, to) in town.0.outline() {
        for (from, to, is_open) in parts(&town.0.waters, from.into(), to.into()) {
            let place = side(from, to, if is_open { DEEP } else { FOOT });
            let mut bank = commands.spawn((
                Name::new("Bank"),
                RigidBody::Static,
                Collider::cuboid(1.0, 1.0, 1.0),
                place,
            ));
            if !is_open {
                bank.insert(Bank);
            }
        }
    }
}
