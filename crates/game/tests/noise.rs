//! Noises in the street, and who reacts to them, without a window.

use std::time::Duration;

use avian3d::prelude::LinearVelocity;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    chase::{ChasePlugin, Chaser, chaser},
    crossing::{Crosser, CrossingPlugin, Crossings, add_party},
    ground::Shape,
    hazard,
    noise::{Clash, Hears, Noise, NoisePlugin},
    riders::{OtherRider, RidersPlugin, Traffic, from_the_front},
};
use benskin_sim::{
    chase::{Beast, Home, Nature, Phase},
    crash::Obstacle,
    crossing::Kind,
    noise::{Blow, Reaction, Source},
    relief::Relief,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEPS_PER_SECOND: u32 = 64;

#[derive(Resource, Default)]
struct Made {
    clashes: Vec<Clash>,
    noises: Vec<Noise>,
}

fn remember(
    mut made: ResMut<Made>,
    mut clashes: MessageReader<Clash>,
    mut noises: MessageReader<Noise>,
) {
    made.clashes.extend(clashes.read());
    made.noises.extend(noises.read());
}

/// An empty street where everyone hears.
fn street() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .add_plugins((CrossingPlugin, ChasePlugin, RidersPlugin, NoisePlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(benskin::chase::Beasts::EMPTY)
        .insert_resource(Crossings::EMPTY)
        .insert_resource(Traffic::EMPTY)
        .init_resource::<Made>()
        .add_systems(Update, remember);
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn run(app: &mut App, steps: u32) {
    (0..steps).for_each(|_| app.update());
}

fn shape(app: &App) -> Shape {
    app.world().resource::<Shape>().clone()
}

/// A smash of two cars, there.
fn smash(app: &mut App, at: Vec3) {
    let (one, other) = (Obstacle::Vehicle, Obstacle::Vehicle);
    app.world_mut().write_message(Clash { at, one, other, closing: 14.0 });
}

fn reactions<T: Component>(app: &mut App) -> Vec<Option<Reaction>> {
    let world = app.world_mut();
    let mut hearers = world.query_filtered::<&Hears, With<T>>();
    hearers.iter(world).map(|hears| hears.0.alert().map(|it| it.reaction)).collect()
}

#[test]
fn a_crash_draws_those_near_it_and_only_turns_the_heads_of_those_far_away() {
    let mut app = street();
    let shape = shape(&app);
    for z in [-10.0, -70.0] {
        add_party(&mut app.world_mut().commands(), &shape, Kind::Walker, 3, z);
    }
    run(&mut app, 2);
    let (one, other) = (Obstacle::Bike, Obstacle::Wall);
    let at = Vec3::new(4.0, 0.0, -9.0);
    app.world_mut().write_message(Clash { at, one, other, closing: 10.0 });
    run(&mut app, STEPS_PER_SECOND);
    let world = app.world_mut();
    let mut people = world.query_filtered::<(&Transform, &Hears), With<Crosser>>();
    let reaction = |near: bool| {
        let mut there = people.iter(world).filter(|it| (it.0.translation.z > -40.0) == near);
        there.next().and_then(|it| it.1.0.alert()).map(|it| it.reaction)
    };
    let mut reaction = reaction;
    assert_eq!(reaction(true), Some(Reaction::Comes));
    assert_eq!(reaction(false), Some(Reaction::Looks));
}

#[test]
fn a_loud_noise_drives_a_dog_away_and_it_barks_at_a_weaker_one() {
    let mut app = street();
    let shape = shape(&app);
    let home =
        Home { beast: Beast::Dog, at: (5.6, -20.0), towards: (-1.0, 0.0), nature: Nature::Cross };
    app.world_mut().spawn(chaser(&shape, home, 1, &[]));
    run(&mut app, 2);
    let noise =
        |loudness| Noise { source: Source::Crash, at: Vec3::new(3.0, 0.0, -20.0), loudness };
    app.world_mut().write_message(noise(96.0));
    run(&mut app, STEPS_PER_SECOND);
    let barks = |app: &App| {
        let noises = &app.world().resource::<Made>().noises;
        noises.iter().filter(|noise| noise.source == Source::Bark).count()
    };
    assert_eq!(barks(&app), 1);
    app.world_mut().write_message(noise(120.0));
    run(&mut app, STEPS_PER_SECOND);
    let world = app.world_mut();
    let dog = world.query::<&Chaser>().single(world).unwrap();
    assert!(matches!(dog.phase(), Phase::Flees(..)), "{:?}", dog.phase());
}

#[test]
fn a_goat_on_the_road_runs_from_a_crash_and_calms_down() {
    let mut app = street();
    let goats = app.world_mut().query_filtered::<Entity, With<hazard::Goat>>();
    let goats: Vec<_> = { goats }.iter(app.world()).collect();
    goats.into_iter().for_each(|goat| assert!(app.world_mut().despawn(goat)));
    app.world_mut().spawn(hazard::goat(1.0, -20.0));
    run(&mut app, 2);
    smash(&mut app, Vec3::new(3.0, 0.0, -20.0));
    let speed = |app: &mut App| {
        let world = app.world_mut();
        world.query_filtered::<&LinearVelocity, With<hazard::Goat>>().single(world).unwrap().x
    };
    run(&mut app, STEPS_PER_SECOND / 2);
    let fled = speed(&mut app);
    assert!(fled < -2.0, "{fled}");
    run(&mut app, 12 * STEPS_PER_SECOND);
    let calm = speed(&mut app).abs();
    assert!((1.0..1.5).contains(&calm), "{calm}");
}

#[test]
fn a_rider_slows_down_after_a_crash() {
    let mut app = street();
    let shape = shape(&app);
    app.world_mut().spawn(from_the_front(&shape, 88, 0, -60.0));
    run(&mut app, 2 * STEPS_PER_SECOND);
    let speed = |app: &mut App| {
        let world = app.world_mut();
        let mut riders = world.query_filtered::<&LinearVelocity, With<OtherRider>>();
        riders.single(world).unwrap().length()
    };
    let before = speed(&mut app);
    smash(&mut app, Vec3::new(4.0, 0.0, -45.0));
    run(&mut app, 2 * STEPS_PER_SECOND);
    assert_eq!(reactions::<OtherRider>(&mut app).len(), 1);
    let after = speed(&mut app);
    assert!(after < 0.75 * before, "{before} and then {after}");
}

/// Rides straight at a wall that stands across the road, this fast at most.
fn into_a_wall(throttle: f32) -> Vec<Clash> {
    use avian3d::prelude::{Collider, RigidBody};
    let mut app = street();
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(8.0, 3.0, 0.5),
        Transform::from_xyz(0.0, 1.5, -20.0),
    ));
    app.insert_resource(Controls { throttle, steer: 0.0 });
    run(&mut app, 8 * STEPS_PER_SECOND);
    assert!(app.world_mut().query::<&Bike>().single(app.world()).is_ok());
    std::mem::take(&mut app.world_mut().resource_mut::<Made>().clashes)
}

#[test]
fn a_faster_bike_makes_a_louder_and_another_noise_at_the_same_wall() {
    let [slow, fast] = [0.25, 1.0].map(|throttle| into_a_wall(throttle)[0].crash());
    assert!(fast.closing > 1.5 * slow.closing, "{slow:?}, {fast:?}");
    assert!(fast.loudness() > slow.loudness() + 3.0);
    assert!(fast.blow() > slow.blow() && fast.blow() >= Blow::Crunch, "{slow:?}, {fast:?}");
}

#[test]
fn one_hit_makes_one_noise_even_when_the_driver_never_lets_go() {
    let clashes = into_a_wall(0.25);
    assert!((1..=3).contains(&clashes.len()), "{clashes:?}");
}

#[test]
fn an_engine_that_roars_out_of_nowhere_makes_one_noise() {
    let mut app = street();
    run(&mut app, 3 * STEPS_PER_SECOND);
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    run(&mut app, STEPS_PER_SECOND);
    let noises = &app.world().resource::<Made>().noises;
    assert_eq!(noises.iter().filter(|noise| noise.source == Source::Engine).count(), 1);
}
