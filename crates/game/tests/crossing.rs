//! Rides the bike past people and animals who cross, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel},
    client::Client,
    crossing::{Crosser, Crossing, CrossingPlugin, Crossings, Scared, add_party},
    ground::Shape,
    riders::{OtherRider, RidersPlugin, Traffic, from_the_front},
};
use benskin_sim::{
    comfort::Mood,
    crossing::{Kind, Who},
    relief::Relief,
    riding::Handling,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEPS_PER_SECOND: u32 = 64;
/// Where the party of a test crosses: before the first bump, which also shakes the client.
const HERE: f32 = -45.0;

#[derive(Resource, Default)]
struct Scares(Vec<f32>);

fn remember_scares(mut scares: ResMut<Scares>, mut scared: MessageReader<Scared>) {
    scares.0.extend(scared.read().map(|scared| scared.speed));
}

fn new_app(crossings: Crossings) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, CrossingPlugin))
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(crossings)
        .init_resource::<Scares>()
        .add_systems(Update, remember_scares);
    app
}

fn start(app: &mut App) {
    app.finish();
    app.cleanup();
    app.update();
}

/// A street where one party crosses.
fn street_with(kind: Kind, seed: u64, z: f32) -> App {
    let mut app = new_app(Crossings::EMPTY);
    start(&mut app);
    add(&mut app, kind, seed, z);
    app
}

fn add(app: &mut App, kind: Kind, seed: u64, z: f32) {
    let shape = app.world().resource::<Shape>().clone();
    add_party(&mut app.world_mut().commands(), &shape, kind, seed, z);
    app.world_mut().flush();
}

fn run(app: &mut App, seconds: u32) {
    (0..seconds * STEPS_PER_SECOND).for_each(|_| app.update());
}

fn bike(app: &mut App) -> Vec3 {
    let world = app.world_mut();
    let place = world.query_filtered::<&Transform, With<Bike>>().single(world);
    place.map_or(Vec3::NAN, |place| place.translation)
}

fn mood(app: &mut App) -> Option<Mood> {
    let world = app.world_mut();
    world.query::<&Client>().single(world).ok().map(Client::mood)
}

fn crossers(app: &mut App) -> Vec<(Who, Vec3)> {
    let world = app.world_mut();
    let mut crossers = world.query::<(Entity, &Crosser, &Transform)>();
    let mut crossers: Vec<_> = crossers.iter(world).collect();
    crossers.sort_by_key(|(entity, ..)| *entity);
    crossers.into_iter().map(|(_, crosser, place)| (crosser.who, place.translation)).collect()
}

/// Rides straight at pupils who cross at `z` until one has to jump away, and returns the mood of the client then.
fn mood_after_a_scare(throttle: f32, z: f32) -> Option<Mood> {
    (0..8).find_map(|seed| {
        let mut app = street_with(Kind::Pupils, seed, z);
        app.insert_resource(Controls { throttle, steer: 0.0 });
        while bike(&mut app).z > z - 3.0 {
            app.update();
            if !app.world().resource::<Scares>().0.is_empty() {
                return mood(&mut app);
            }
        }
        None
    })
}

#[test]
fn someone_who_jumps_away_at_full_speed_worries_the_client() {
    assert_eq!(mood_after_a_scare(1.0, HERE), Some(Mood::Worried));
}

#[test]
fn someone_who_jumps_away_from_a_slow_bike_leaves_the_client_calm() {
    assert_eq!(mood_after_a_scare(0.3, -32.0), Some(Mood::Calm));
}

/// A player who only holds the throttle is stopped, and rides on once the herd has passed.
#[test]
fn a_herd_stops_a_bike_until_it_has_passed() {
    let mut app = street_with(Kind::Herd, 2, HERE);
    while !crossers(&mut app).iter().any(|(who, at)| *who == Who::Zebu && at.x.abs() < 0.8) {
        app.update();
    }
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    let mut steps = 0;
    while bike(&mut app).z > HERE - 5.0 {
        app.update();
        steps += 1;
        let bike = bike(&mut app);
        assert!(steps < 40 * STEPS_PER_SECOND, "still behind the herd, at {bike}");
        for (who, zebu) in crossers(&mut app) {
            let inside = (bike.x - zebu.x).abs() < 1.15 && (bike.z - zebu.z).abs() < 0.65;
            assert!(who != Who::Zebu || !inside, "the bike at {bike} is in the zebu at {zebu}");
        }
    }
    assert!(steps > 6 * STEPS_PER_SECOND, "the herd never stopped the bike");
}

#[test]
fn nobody_far_from_the_player_moves() {
    let mut app = new_app(Crossings::default());
    start(&mut app);
    let far = |app: &mut App| -> Vec<_> {
        crossers(app).into_iter().filter(|(_, at)| at.z.abs() > 110.0).collect()
    };
    let before = far(&mut app);
    run(&mut app, 10);
    assert!(before.len() > 10);
    assert_eq!(far(&mut app), before);
}

#[test]
fn the_street_has_a_party_of_every_kind_on_each_side_of_the_start() {
    let mut app = new_app(Crossings::default());
    start(&mut app);
    let world = app.world_mut();
    let kinds: Vec<_> = world.query::<&Crossing>().iter(world).map(Crossing::kind).collect();
    for kind in Kind::ALL {
        assert_eq!(kinds.iter().filter(|&&it| it == kind).count(), 2, "{kind:?}");
    }
}

#[test]
fn everyone_who_crosses_stands_on_the_ground() {
    let mut app = new_app(Crossings::default());
    app.insert_resource(Shape::default());
    start(&mut app);
    run(&mut app, 12);
    let shape = app.world().resource::<Shape>().clone();
    for (who, at) in crossers(&mut app) {
        let above = at.y - who.size()[1] / 2.0 - shape.0.height(at.x, at.z);
        assert!(above.abs() < 0.03, "{who:?} at {at} is {above} m above the ground");
    }
}

/// The player waits beside the road, near enough for everyone to act.
#[test]
fn another_rider_waits_for_a_herd_and_a_handcart_then_goes_on() {
    for kind in [Kind::Herd, Kind::Handcart] {
        let mut app = new_app(Crossings::EMPTY);
        app.add_plugins(RidersPlugin).insert_resource(Traffic::EMPTY);
        start(&mut app);
        let world = app.world_mut();
        let mut player = world.query_filtered::<&mut Transform, With<Bike>>();
        if let Ok(mut player) = player.single_mut(world) {
            player.translation.x = -14.0;
        }
        add(&mut app, kind, 2, HERE);
        while !crossers(&mut app).iter().any(|(_, at)| at.x.abs() < 3.0) {
            app.update();
        }
        let shape = app.world().resource::<Shape>().clone();
        let rider = app.world_mut().spawn(from_the_front(&shape, 1, 0, HERE - 40.0)).id();
        let mut slowest = f32::MAX;
        for _ in 0..40 * STEPS_PER_SECOND {
            app.update();
            let place = app.world().get::<Transform>(rider).map(|place| place.translation);
            let place = place.unwrap_or(Vec3::NAN);
            if place.z > HERE + 5.0 {
                break;
            }
            let speed = app.world().get::<LinearVelocity>(rider).map_or(0.0, |it| it.length());
            slowest = slowest.min(speed);
            for (who, at) in crossers(&mut app).into_iter().filter(|(who, _)| who.is_solid()) {
                let [length, _, width] = who.size();
                let touches = (place.x - at.x).abs() < length / 2.0 + 0.3
                    && (place.z - at.z).abs() < width / 2.0 + 0.95;
                assert!(!touches, "the rider at {place} touches {who:?} at {at}");
            }
        }
        let world = app.world_mut();
        let end = world.query_filtered::<&Transform, With<OtherRider>>().single(world);
        let end = end.map_or(Vec3::NAN, |end| end.translation);
        assert!(end.z > HERE, "still behind {kind:?}, at {end}");
        assert!(slowest < 1.0, "the rider never waited for {kind:?}: {slowest} m/s");
    }
}
