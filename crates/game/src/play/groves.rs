//! The groves of the map, and the trunks in them that stop a bike. Only the ones around the player
//! are solid. `show/groves_view.rs` draws them. The grass around the player is here too: it slows a
//! bike down.

use std::{collections::BTreeMap, sync::Arc};

use avian3d::prelude::*;
use benskin_sim::{grass::Grass, grove, map::Area};
use bevy::prelude::*;

use crate::{
    ground::{Shape, Streamed, Town},
    on_foot::Player,
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, ThisMap},
    work::Work,
};

/// Side of a square whose trunks come and go together, in metres.
const SQUARE: f32 = 25.0;
/// How far from the player a square is solid, in metres, and how far one still is.
const HERE: (f32, f32) = (25.0, 38.0);
/// How deep the solid part of a trunk goes into the ground, in metres.
const FOOT: f32 = 0.5;
/// The bikes feel the grass up to this far from the player, in metres, and the player goes this far
/// before the next grass takes its place.
const FELT: f32 = 60.0;
const FELT_AGAIN_AFTER: f32 = 20.0;

/// Makes the trunks solid.
pub struct GrovesPlugin;

impl Plugin for GrovesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Squares>()
            .makes_ahead::<Groves>()
            .on_each_map(MapStage::Now, || prepare)
            .init_resource::<GrassNearby>()
            .add_systems(
                FixedPreUpdate,
                (come_and_go, feel_the_grass.run_if(resource_exists::<GrassNearby>)),
            );
    }
}

/// The groves of the map, with its grass. Another thread looks for them while the game starts.
#[derive(Resource)]
pub(crate) enum Groves {
    Growing(Option<Work<Grass>>),
    Here(Box<Grass>),
}

impl Groves {
    fn grow(town: &Town) -> Self {
        let map = town.0.shown().clone();
        Self::Growing(Some(Work::start(move || Grass::of(&map))))
    }

    /// The groves. Waits for them when they are not ready.
    pub(crate) fn get(&mut self) -> &Arc<grove::Groves> {
        self.grass().groves()
    }

    /// The groves, if they are ready.
    pub(crate) fn ready(&self) -> Option<&Arc<grove::Groves>> {
        match self {
            Self::Here(grass) => Some(grass.groves()),
            Self::Growing(_) => None,
        }
    }

    /// The grass. Waits for it when it is not ready.
    fn grass(&mut self) -> &Grass {
        if let Self::Growing(work) = self
            && let Some(work) = work.take()
        {
            *self = Self::Here(Box::new(work.finish()));
        }
        match self {
            Self::Here(grass) => grass,
            Self::Growing(_) => unreachable!("the work is only taken above"),
        }
    }
}

impl OfAMap for Groves {
    fn of(town: &Town, _: &Shape) -> Self {
        Self::Here(Box::new(Grass::of(town.0.shown())))
    }
}

/// The solid trunks of one square.
#[derive(Component)]
pub struct Trunks;

/// The solid squares around the player, by column and row.
#[derive(Resource, Default)]
struct Squares(BTreeMap<(i32, i32), Entity>);

/// The grass around the player, and where it is. Without this resource, no grass holds a bike back.
#[derive(Resource, Default)]
pub struct GrassNearby(Option<(Area, Grass)>);

impl GrassNearby {
    /// How thick the grass is at a place, from 0 to 1. Far from the player, nobody asks.
    pub(crate) fn thickness(&self, at: Vec3) -> f32 {
        let here = self.0.as_ref().filter(|(area, _)| area.contains(at.x, at.z));
        here.map_or(0.0, |(_, grass)| grass.thickness(at.x, at.z))
    }
}

fn prepare(
    mut commands: Commands,
    map: ThisMap,
    mut squares: ResMut<Squares>,
    mut nearby: ResMut<GrassNearby>,
) {
    // The trunks and the grass of the last map left with it.
    squares.0.clear();
    nearby.0 = None;
    commands.insert_resource(map.ready_part().unwrap_or_else(|| Groves::grow(&map.town)));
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

fn feel_the_grass(mut groves: ResMut<Groves>, player: Player, mut nearby: ResMut<GrassNearby>) {
    let Vec3 { x, z, .. } = player.place().translation;
    let is_near = |(area, _): &(Area, Grass)| {
        let (middle_x, middle_z) = area.middle();
        (x - middle_x).hypot(z - middle_z) < FELT_AGAIN_AFTER
    };
    if !nearby.0.as_ref().is_some_and(is_near) {
        // So that a bike in front of the player still feels it just before the next grass.
        let half = FELT + FELT_AGAIN_AFTER;
        let area = Area::around((x, z), (half, half));
        nearby.0 = Some((area, groves.grass().within(&area)));
    }
}

#[cfg(test)]
mod tests {
    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::{SimulationPlugin, bike::Bike};

    #[test]
    fn a_bike_far_ahead_of_the_player_feels_the_grass_until_the_next_one_comes() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin)).insert_resource(
            TimeUpdateStrategy::ManualDuration(std::time::Duration::from_micros(15_625)),
        );
        app.finish();
        app.cleanup();
        app.update();
        let grass = Grass::of(&app.world().resource::<Town>().0);
        let put = |app: &mut App, z: f32| {
            let world = app.world_mut();
            let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
            bikes.iter_mut(world).for_each(|mut bike| bike.translation.z = z);
            app.update();
            app.update();
        };
        let start = -100.0;
        put(&mut app, start);
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
        let x = bikes.iter(world).next().map_or(0.0, |bike| bike.translation.x);
        // Just too little for the next grass.
        let player = start - FELT_AGAIN_AFTER + 1.0;
        put(&mut app, player);
        let nearby = app.world().resource::<GrassNearby>();
        let mut thickest: f32 = 0.0;
        for step in 0..=120u8 {
            let (x, z) = (x + f32::from(step) - FELT, player - FELT + 1.0);
            let thickness = nearby.thickness(Vec3::new(x, 0.0, z));
            assert_eq!(thickness, grass.thickness(x, z), "at {x}, {z}");
            thickest = thickest.max(thickness);
        }
        assert!(thickest > 0.5, "no high grass to feel: {thickest}");
    }
}
