//! Rides the bike among other moto-taxis without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls, Feel, Motorbike, Wobbling},
    client::Client,
    ground::Shape,
    hazard::{pothole, puddle},
    in_view::InView,
    riders::{
        Far, OtherRider, RidersPlugin, RidersRoad, RidesWith, Touched, Traffic, Waving,
        from_the_front, the_same_way,
    },
};
use benskin_sim::{
    comfort::Mood,
    contact::Wobble,
    relief::Relief,
    riding::{Handling, TOP_SPEED},
    traffic::{Manner, Side},
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

mod clients;
mod places;
mod same_way;
mod touches;
mod whole_street;

const STEP: Duration = Duration::from_micros(15_625);
const STEPS_PER_SECOND: u32 = 64;
const ONLY_FROM_THE_FRONT: Traffic = Traffic { seed: 88, from_the_front: 4, ..Traffic::EMPTY };
const STRAIGHT_ON: Controls = Controls { throttle: 1.0, steer: 0.0 };

/// The riders stay on the street of the neighbourhood, as if the road out was closed.
fn new_app(traffic: Traffic, shape: Shape) -> App {
    app_on(RidersRoad::STREET, traffic, shape)
}

fn app_on(road: RidersRoad, traffic: Traffic, shape: Shape) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidersPlugin))
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .insert_resource(shape)
        .insert_resource(traffic)
        .insert_resource(road)
        .init_resource::<Touches>()
        .add_systems(Update, remember_touches);
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// A street with nobody but the riders of the test.
fn quiet_street() -> App {
    new_app(Traffic::EMPTY, Shape(Relief::flat()))
}

#[derive(Resource, Default)]
struct Touches(Vec<Touched>);

fn remember_touches(mut touches: ResMut<Touches>, mut touched: MessageReader<Touched>) {
    touches.0.extend(touched.read());
}

fn touches_of_the_player(app: &App) -> usize {
    app.world().resource::<Touches>().0.iter().filter(|touch| touch.player).count()
}

fn add_rider(app: &mut App, seed: u64, z: f32) -> Entity {
    let shape = app.world().resource::<Shape>().clone();
    app.world_mut().spawn(from_the_front(&shape, seed, 0, z)).id()
}

fn add_the_same_way(app: &mut App, manner: Manner, seed: u64, z: f32) -> Entity {
    let shape = app.world().resource::<Shape>().clone();
    app.world_mut().spawn(the_same_way(&shape, manner, seed, 0, z)).id()
}

fn player(app: &mut App) -> Entity {
    let world = app.world_mut();
    world.query_filtered::<Entity, With<Bike>>().single(world).unwrap_or(Entity::PLACEHOLDER)
}

fn place_of(app: &App, bike: Entity) -> Vec3 {
    app.world().get::<Transform>(bike).map_or(Vec3::NAN, |place| place.translation)
}

fn put(app: &mut App, bike: Entity, x: f32) {
    if let Some(mut place) = app.world_mut().get_mut::<Transform>(bike) {
        place.translation.x = x;
    }
}

fn put_at(app: &mut App, bike: Entity, place: Vec3) {
    if let Some(mut bike) = app.world_mut().get_mut::<Transform>(bike) {
        bike.translation = place;
    }
}

/// Every rider, always in the same order: where they are, and whether they are far from the player.
fn riders(app: &mut App) -> Vec<(Vec3, bool)> {
    let world = app.world_mut();
    let mut riders = world.query_filtered::<(Entity, &Transform, Has<Far>), With<OtherRider>>();
    let mut riders: Vec<_> = riders.iter(world).collect();
    riders.sort_by_key(|(entity, ..)| *entity);
    riders.into_iter().map(|(_, place, far)| (place.translation, far)).collect()
}

fn run(app: &mut App, seconds: u32) {
    (0..seconds * STEPS_PER_SECOND).for_each(|_| app.update());
}
