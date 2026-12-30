//! Others run over the driver on foot, and people who wait or look, without a window.

use std::time::Duration;

use avian3d::prelude::{LinearVelocity, Position};
use benskin::{
    SimulationPlugin,
    bike::Bike,
    busy::Busy,
    cars::{Car, Cars, CarsPlugin, put},
    floored::Floored,
    ground::{Shape, Town},
    on_foot::{ChangeSeat, HEIGHT, OnFoot},
    riders::{RidersPlugin, Traffic, Waving, from_the_front},
};
use benskin_sim::{
    cars::{LINE, lanes},
    relief::Relief,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEPS_PER_SECOND: u32 = 64;

fn street(cars: u8, traffic: Traffic) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .add_plugins((RidersPlugin, CarsPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(traffic)
        .insert_resource(Cars { count: cars, ..default() });
    app.finish();
    app.cleanup();
    run(&mut app, STEPS_PER_SECOND / 2);
    app
}

fn run(app: &mut App, steps: u32) {
    (0..steps).for_each(|_| app.update());
}

/// The driver gets off, and stands here.
fn on_foot_at(app: &mut App, x: f32, z: f32) -> Entity {
    app.world_mut().write_message(ChangeSeat);
    run(app, 2 * STEPS_PER_SECOND);
    let world = app.world_mut();
    let mut walkers = world.query_filtered::<(Entity, &mut Position), With<OnFoot>>();
    let Ok((walker, mut place)) = walkers.single_mut(world) else { unreachable!("he sits") };
    place.0 = Vec3::new(x, HEIGHT / 2.0, z);
    app.update();
    walker
}

/// How long he lies there, in seconds, and how far he slides, in metres. While he lies he cannot do anything
/// else.
fn lies(app: &mut App, walker: Entity) -> (f32, f32) {
    let place = |app: &App| {
        app.world().get::<Transform>(walker).map_or(Vec3::NAN, |place| place.translation)
    };
    let from = place(app);
    let mut steps = 0;
    while app.world().get::<Floored>(walker).is_some() && steps < 20 * STEPS_PER_SECOND {
        assert!(app.world().get::<Busy>(walker).is_some());
        app.update();
        steps += 1;
    }
    assert!(app.world().get::<Busy>(walker).is_none(), "he never moves again");
    (steps as f32 / STEPS_PER_SECOND as f32, place(app).distance(from))
}

#[test]
fn a_moto_taxi_runs_over_the_driver_on_foot_and_he_gets_up_again() {
    let mut app = street(0, Traffic::EMPTY);
    let walker = on_foot_at(&mut app, 1.0, -30.0);
    let rider = from_the_front(app.world().resource::<Shape>(), 1, 1, -36.0);
    let rider = app.world_mut().spawn(rider).id();
    app.update();
    let falls = (0..STEPS_PER_SECOND).any(|_| {
        let world = app.world_mut();
        world.get_mut::<Transform>(rider).unwrap().translation.x = 1.0;
        world.get_mut::<LinearVelocity>(rider).unwrap().0 = Vec3::Z * 9.0;
        app.update();
        app.world().get::<Floored>(walker).is_some()
    });
    assert!(falls, "the bike does not touch him");
    app.world_mut().entity_mut(rider).despawn();
    let (seconds, metres) = lies(&mut app, walker);
    assert!((3.0..5.0).contains(&seconds), "{seconds} s");
    assert!(metres > 0.8, "he slides {metres} m");
}

#[test]
fn a_car_runs_over_whoever_steps_out_right_before_it() {
    let mut app = street(1, Traffic::EMPTY);
    let walker = on_foot_at(&mut app, 6.0, -20.0);
    let lane = lanes(&app.world().resource::<Town>().0).into_iter().find(|it| it.towards == 1.0);
    let world = app.world_mut();
    let car = world.query_filtered::<Entity, With<Car>>().single(world).unwrap();
    put(&mut world.entity_mut(car), lane.unwrap(), -60.0);
    run(&mut app, 3 * STEPS_PER_SECOND);
    let at = app.world().get::<Transform>(car).unwrap().translation;
    assert!(app.world().get::<Car>(car).unwrap().speed() > 4.0, "the car stands");
    app.world_mut().get_mut::<Position>(walker).unwrap().0 =
        Vec3::new(-LINE, HEIGHT / 2.0, at.z + 5.5);
    let falls = (0..2 * STEPS_PER_SECOND).any(|_| {
        app.update();
        app.world().get::<Floored>(walker).is_some()
    });
    assert!(falls, "the car stops in time");
    assert!(lies(&mut app, walker).0 > 3.0);
}

#[test]
fn a_car_that_sees_him_in_time_stops() {
    let mut app = street(1, Traffic::EMPTY);
    let walker = on_foot_at(&mut app, -LINE, 0.0);
    let lane = lanes(&app.world().resource::<Town>().0).into_iter().find(|it| it.towards == 1.0);
    let world = app.world_mut();
    let car = world.query_filtered::<Entity, With<Car>>().single(world).unwrap();
    put(&mut world.entity_mut(car), lane.unwrap(), -40.0);
    let falls = (0..12 * STEPS_PER_SECOND).any(|_| {
        app.update();
        app.world().get::<Floored>(walker).is_some()
    });
    assert!(!falls, "the driver of the car is blind");
}

#[test]
fn the_player_knocks_over_a_client_who_waits() {
    let mut app = street(0, Traffic { seed: 5, clients: 1, ..Traffic::EMPTY });
    let world = app.world_mut();
    let mut clients = world.query_filtered::<(Entity, &Transform), With<Waving>>();
    let (client, at) = clients.iter(world).next().map(|it| (it.0, it.1.translation)).unwrap();
    let mut bikes = world.query_filtered::<(&mut Position, &mut LinearVelocity), With<Bike>>();
    let (mut place, mut velocity) = bikes.single_mut(world).unwrap();
    place.0 = Vec3::new(at.x, 0.55, at.z + 3.0);
    velocity.0 = Vec3::NEG_Z * 10.0;
    let falls = (0..STEPS_PER_SECOND / 2).any(|_| {
        app.update();
        app.world().get::<Floored>(client).is_some()
    });
    assert!(falls, "the client stays on their feet");
    // Otherwise they would come and get on.
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Position, &mut LinearVelocity), With<Bike>>();
    let (mut place, mut velocity) = bikes.single_mut(world).unwrap();
    (place.0.x, velocity.0) = (0.0, Vec3::ZERO);
    run(&mut app, 20 * STEPS_PER_SECOND);
    let stands = app.world().get::<Transform>(client).unwrap().translation;
    assert!(stands.distance(at) < 0.6, "they do not come back to {at}, but stand at {stands}");
}
