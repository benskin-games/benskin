//! The trunks of the forest that a bike can hit. Only the ones around the player are solid.

use std::collections::BTreeMap;

use avian3d::prelude::*;
use benskin_sim::{forest::Forest, map::Area};
use bevy::prelude::*;

use crate::{
    ground::{Shape, Streamed, Town},
    on_foot::Player,
    travel::{MapStage, OnEachMap},
};

/// Side of a square whose trunks come and go together, in metres.
const SQUARE: f32 = 20.0;
/// How far from the player a square is solid, in metres, and how far one still is.
const HERE: (f32, f32) = (25.0, 35.0);
/// Height of the solid part of a trunk, in metres, and how deep it goes into the ground.
const HEIGHT: f32 = 6.0;
const FOOT: f32 = 0.5;

/// Makes the trunks solid.
pub struct TrunksPlugin;

impl Plugin for TrunksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Squares>()
            .on_each_map(MapStage::After, || prepare)
            .add_systems(FixedPreUpdate, come_and_go);
    }
}

/// The forest of the map. A map without one has none.
#[derive(Resource)]
struct Wood(Forest);

/// The solid squares around the player, by column and row.
#[derive(Resource, Default)]
struct Squares(BTreeMap<(i32, i32), Entity>);

fn prepare(mut commands: Commands, town: Res<Town>, mut squares: ResMut<Squares>) {
    // The trunks of the last map left with it.
    squares.0.clear();
    match Forest::of(town.0.shown()) {
        Some(forest) => commands.insert_resource(Wood(forest)),
        None => commands.remove_resource::<Wood>(),
    }
}

fn area_of((column, row): (i32, i32)) -> Area {
    let half = SQUARE / 2.0;
    Area::around((column as f32 * SQUARE, row as f32 * SQUARE), (half, half))
}

fn come_and_go(
    mut commands: Commands,
    wood: Option<Res<Wood>>,
    shape: Res<Shape>,
    player: Player,
    mut squares: ResMut<Squares>,
) {
    let Some(wood) = wood else { return };
    let Vec3 { x, z, .. } = player.place().translation;
    squares.0.retain(|&square, &mut entity| {
        let stays = area_of(square).distance(x, z) < HERE.1;
        if !stays {
            commands.entity(entity).despawn();
        }
        stays
    });
    let (column, row) = ((x / SQUARE).round() as i32, (z / SQUARE).round() as i32);
    for square in (-2..=2).flat_map(|dx| (-2..=2).map(move |dz| (column + dx, row + dz))) {
        let area = area_of(square);
        if area.distance(x, z) >= HERE.0 || squares.0.contains_key(&square) {
            continue;
        }
        let (middle_x, middle_z) = area.middle();
        let trunks: Vec<_> = wood
            .0
            .trees(&area)
            .into_iter()
            .map(|tree| {
                let (x, z) = tree.at;
                let up = shape.0.height(x, z) + (HEIGHT - FOOT) / 2.0;
                let middle = Vec3::new(x - middle_x, up, z - middle_z);
                let trunk = Collider::cylinder(tree.kind.trunk() * tree.size, HEIGHT + FOOT);
                (middle, Quat::IDENTITY, trunk)
            })
            .collect();
        let mut entity = commands.spawn((
            Name::new("Trunks"),
            Streamed,
            Transform::from_xyz(middle_x, 0.0, middle_z),
        ));
        if !trunks.is_empty() {
            entity.insert((RigidBody::Static, Collider::compound(trunks)));
        }
        squares.0.insert(square, entity.id());
    }
}
