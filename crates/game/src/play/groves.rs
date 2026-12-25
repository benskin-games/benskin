//! The groves of the map, and the trunks in them that stop a bike. Only the ones around the player
//! are solid. `show/groves_view.rs` draws them.

use std::{collections::BTreeMap, sync::Arc};

use avian3d::prelude::*;
use benskin_sim::{grove, map::Area};
use bevy::prelude::*;

use crate::{
    ground::{Shape, Streamed, Town},
    on_foot::Player,
    travel::{MapStage, OnEachMap},
    work::Work,
};

/// Side of a square whose trunks come and go together, in metres.
const SQUARE: f32 = 25.0;
/// How far from the player a square is solid, in metres, and how far one still is.
const HERE: (f32, f32) = (25.0, 38.0);
/// How deep the solid part of a trunk goes into the ground, in metres.
const FOOT: f32 = 0.5;

/// Makes the trunks solid.
pub struct GrovesPlugin;

impl Plugin for GrovesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Squares>()
            .on_each_map(MapStage::Now, || prepare)
            .add_systems(FixedPreUpdate, come_and_go);
    }
}

/// The groves of the map. Another thread looks for them while the game starts.
#[derive(Resource)]
pub(crate) enum Groves {
    Growing(Option<Work<Arc<grove::Groves>>>),
    Here(Arc<grove::Groves>),
}

impl Groves {
    fn of(town: &Town) -> Self {
        let map = town.0.clone();
        Self::Growing(Some(Work::start(move || Arc::new(grove::Groves::of(&map)))))
    }

    /// The groves. Waits for them when they are not ready.
    pub(crate) fn get(&mut self) -> &Arc<grove::Groves> {
        if let Self::Growing(work) = self
            && let Some(work) = work.take()
        {
            *self = Self::Here(work.finish());
        }
        match self {
            Self::Here(groves) => groves,
            Self::Growing(_) => unreachable!("the work is only taken above"),
        }
    }
}

/// The solid trunks of one square.
#[derive(Component)]
pub struct Trunks;

/// The solid squares around the player, by column and row.
#[derive(Resource, Default)]
struct Squares(BTreeMap<(i32, i32), Entity>);

fn prepare(mut commands: Commands, town: Res<Town>, mut squares: ResMut<Squares>) {
    // The trunks of the last map left with it.
    squares.0.clear();
    commands.insert_resource(Groves::of(&town));
}

fn area_of((column, row): (i32, i32)) -> Area {
    let half = SQUARE / 2.0;
    Area::around((column as f32 * SQUARE, row as f32 * SQUARE), (half, half))
}

fn come_and_go(
    mut commands: Commands,
    mut groves: ResMut<Groves>,
    shape: Res<Shape>,
    player: Player,
    mut squares: ResMut<Squares>,
) {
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
        let trunks = groves.get().trees(&area).into_iter().filter_map(|tree| {
            let ((x, z), (_, _, height)) = (tree.at, tree.kind.trunk()?);
            let up = shape.0.height(x, z) + (height - FOOT) / 2.0;
            let trunk = Collider::cylinder(tree.trunk()?, height + FOOT);
            Some((Vec3::new(x - middle_x, up, z - middle_z), Quat::IDENTITY, trunk))
        });
        let trunks: Vec<_> = trunks.collect();
        let place = Transform::from_xyz(middle_x, 0.0, middle_z);
        let mut entity = commands.spawn((Name::new("Trunks"), Trunks, Streamed, place));
        if !trunks.is_empty() {
            entity.insert((RigidBody::Static, Collider::compound(trunks)));
        }
        squares.0.insert(square, entity.id());
    }
}
