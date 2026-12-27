//! Films what moves beside the bike as a fast screen shows it, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    breakage::Piece,
    client::Client,
    crossing::{Crosser, CrossingPlugin, Crossings, add_party},
    ground::Shape,
    hazard::{Goat, goat},
    props::{Bench, bench},
    rides::Travels,
    runaway::{Flees, Runner},
    view::ViewPlugin,
    way_home::{GotOff, WalksHome},
};
use benskin_sim::{crossing::Kind, relief::Relief};
use bevy::{ecs::query::QueryFilter, input::InputPlugin, prelude::*, time::TimeUpdateStrategy};

const FRAMES_PER_SECOND: u32 = 120;
/// Who moves less than this in a frame stands still, in metres.
const STILL: f32 = 0.001;

/// What the player holds: the reader of the keys writes over `Controls`.
#[derive(Resource, Default)]
struct Held(Controls);

fn game() -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
        .add_plugins((SimulationPlugin, ViewPlugin, CrossingPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            Duration::from_secs(1) / FRAMES_PER_SECOND,
        ))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(Crossings::EMPTY)
        .init_resource::<Held>()
        .add_systems(FixedPreUpdate, |held: Res<Held>, mut controls: ResMut<Controls>| {
            *controls = held.0;
        });
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn first<Filter: QueryFilter>(app: &mut App) -> Option<Entity> {
    app.world_mut().query_filtered::<Entity, Filter>().iter(app.world()).next()
}

/// How many of the next `frames` show this one at the same place as the frame before.
fn still_frames(app: &mut App, who: Entity, frames: usize) -> usize {
    let place = |app: &App| app.world().get::<Transform>(who).map(|it| it.translation);
    let mut before = place(app);
    (0..frames)
        .filter(|_| {
            app.update();
            let now = place(app);
            let moved = before.zip(now).map(|(before, now)| before.distance(now));
            before = now;
            moved.is_none_or(|moved| moved < STILL)
        })
        .count()
}

#[test]
fn a_goat_walks_in_every_frame() {
    let mut app = game();
    app.world_mut().spawn(goat(0.0, -20.0));
    (0..10).for_each(|_| app.update());
    let goat = first::<With<Goat>>(&mut app).unwrap();
    assert_eq!(still_frames(&mut app, goat, 60), 0);
}

#[test]
fn someone_who_crosses_walks_in_every_frame() {
    let mut app = game();
    let shape = app.world().resource::<Shape>().clone();
    add_party(&mut app.world_mut().commands(), &shape, Kind::Pupils, 1, -45.0);
    for _ in 0..60 * FRAMES_PER_SECOND {
        app.update();
        let world = app.world_mut();
        let mut crossers = world.query::<(Entity, &Crosser)>();
        let walker = crossers.iter(world).find(|(_, crosser)| crosser.moves).map(|it| it.0);
        if let Some(walker) = walker {
            (0..10).for_each(|_| app.update());
            assert_eq!(still_frames(&mut app, walker, 60), 0);
            return;
        }
    }
    unreachable!("nobody crossed");
}

#[test]
fn a_client_who_got_off_walks_home_in_every_frame() {
    let mut app = game();
    let client = first::<With<Client>>(&mut app).unwrap();
    app.world_mut().despawn(client);
    app.world_mut().write_message(GotOff { client, who: None, to: None });
    (0..10).for_each(|_| app.update());
    let walker = first::<With<WalksHome>>(&mut app).unwrap();
    assert_eq!(still_frames(&mut app, walker, 60), 0);
}

#[test]
fn the_pieces_of_a_bench_fly_in_every_frame() {
    let mut app = game();
    let world = app.world_mut();
    let old: Vec<_> = world.query_filtered::<Entity, With<Bench>>().iter(world).collect();
    old.into_iter().for_each(|bench| world.entity_mut(bench).despawn());
    let mut bikes = world.query_filtered::<(&mut LinearVelocity, &Transform), With<Bike>>();
    let (mut velocity, place) = bikes.single_mut(world).unwrap();
    velocity.0 = Vec3::NEG_Z * 14.0;
    // `bench` faces the street: this one stands across it.
    let ahead = Transform::from_xyz(0.0, 0.0, place.translation.z - 8.0);
    world.spawn(bench(0.0, ahead.translation.z)).insert(ahead);
    app.insert_resource(Held(Controls { throttle: 1.0, steer: 0.0 }));
    for _ in 0..3 * FRAMES_PER_SECOND {
        app.update();
        if let Some(piece) = first::<With<Piece>>(&mut app) {
            (0..4).for_each(|_| app.update());
            assert_eq!(still_frames(&mut app, piece, 30), 0);
            return;
        }
    }
    unreachable!("the bench never broke");
}

#[test]
fn a_client_who_flees_runs_in_every_frame() {
    let mut app = game();
    let client = first::<With<Client>>(&mut app).unwrap();
    app.world_mut().entity_mut(client).remove::<Travels>().insert(Flees::default());
    let mut warned = 0;
    for _ in 0..60 * FRAMES_PER_SECOND {
        let world = app.world_mut();
        warned += u32::from(world.query::<&Flees>().iter(world).any(|it| it.clue().is_some()));
        let mut bikes = world.query_filtered::<&LinearVelocity, With<Bike>>();
        let stands = bikes.single(world).unwrap().length() < 0.1;
        // Rides on after the first sign, then stops until the client jumps off.
        let throttle = match warned {
            0..360 => 0.4,
            _ if stands => 0.0,
            _ => -1.0,
        };
        app.insert_resource(Held(Controls { throttle, steer: 0.0 }));
        app.update();
        if let Some(runner) = first::<With<Runner>>(&mut app) {
            (0..10).for_each(|_| app.update());
            assert_eq!(still_frames(&mut app, runner, 60), 0);
            return;
        }
    }
    unreachable!("the client never jumped off");
}

/// Something that a rule puts far away, some steps after the start.
#[derive(Component)]
struct Leaps;

#[test]
fn what_a_rule_puts_far_away_is_never_seen_on_the_way() {
    const FROM: Vec3 = Vec3::new(0.0, 50.0, -100.0);
    const TO: Vec3 = Vec3::new(0.0, 50.0, 200.0);
    let mut app = game();
    let one = app
        .world_mut()
        .spawn((Leaps, Transform::from_translation(FROM), TransformInterpolation))
        .id();
    app.add_systems(
        FixedUpdate,
        |mut steps: Local<u8>, mut leaps: Query<&mut Transform, With<Leaps>>| {
            *steps += 1;
            if *steps == 10 {
                leaps.iter_mut().for_each(|mut it| it.translation = TO);
            }
        },
    );
    let seen: Vec<Vec3> = (0..40)
        .map(|_| {
            app.update();
            app.world().get::<Transform>(one).unwrap().translation
        })
        .collect();
    assert!(seen.last().is_some_and(|it| it.distance(TO) < 0.01));
    let on_the_way: Vec<_> =
        seen.iter().filter(|it| it.distance(FROM).min(it.distance(TO)) > 0.01).collect();
    assert!(on_the_way.is_empty(), "seen at {on_the_way:?}");
}
