//! The edge of the ground: a bank of earth all around it, so that no bike rides off it.

use avian3d::prelude::*;
use benskin_sim::{map::Map, region::Region, relief::Relief};
use bevy::prelude::*;

use crate::{
    ground::{Shape, Town},
    travel::{MapStage, OnEachMap},
};

pub(crate) mod line;

/// How far the bank reaches over the ground, in metres. As much hangs over the void.
pub const REACH: f32 = 1.0;
/// Height of the bank above height 0, in metres. A pothole throws a bike far less high.
pub const HEIGHT: f32 = 1.4;
/// How far the bank goes under height 0, in metres: lower than any hole.
const FOOT: f32 = 0.6;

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
fn side(from: Vec2, to: Vec2) -> Transform {
    let middle = from.midpoint(to);
    let size = (to - from).abs() + 2.0 * REACH;
    Transform::from_xyz(middle.x, (HEIGHT - FOOT) / 2.0, middle.y).with_scale(Vec3::new(
        size.x,
        HEIGHT + FOOT,
        size.y,
    ))
}

/// Whether the land goes on beyond the ground of this map: `beyond.rs` draws it, with a bank of its
/// own. The large town ends at rivers and at the bank of earth.
pub(crate) fn goes_on(map: &Map) -> bool {
    map.region != Region::LargeTown
}

/// The bank around ground with hills: it goes up and down with them. `beyond.rs` draws it.
fn on_the_hills(map: &Map, relief: &Relief) -> Option<Collider> {
    let mut boxes = Vec::new();
    for line in line::around(map) {
        for (one, next) in line.iter().zip(line.iter().cycle().skip(1)) {
            let (from, to) = (one.at, next.at);
            let [low, high] = [f32::min, f32::max]
                .map(|of| of(relief.lifted(from.x, from.y), relief.lifted(to.x, to.y)));
            let ahead = to - from;
            let middle = from.midpoint(to);
            boxes.push((
                Vec3::new(middle.x, low.midpoint(high) + (HEIGHT - FOOT) / 2.0, middle.y),
                Quat::from_rotation_y(-ahead.to_angle()),
                Collider::cuboid(ahead.length() + REACH, high - low + HEIGHT + FOOT, 2.0 * REACH),
            ));
        }
    }
    (!boxes.is_empty()).then(|| Collider::compound(boxes))
}

fn spawn(mut commands: Commands, (town, shape): (Res<Town>, Res<Shape>)) {
    if goes_on(&town.0) {
        if let Some(bank) = on_the_hills(&town.0, &shape.0) {
            commands.spawn((Name::new("Bank"), RigidBody::Static, bank, Transform::default()));
        }
        return;
    }
    for (from, to) in town.0.outline() {
        commands.spawn((
            Name::new("Bank"),
            Bank,
            RigidBody::Static,
            Collider::cuboid(1.0, 1.0, 1.0),
            side(Vec2::new(from.0, from.1), Vec2::new(to.0, to.1)),
        ));
    }
}
