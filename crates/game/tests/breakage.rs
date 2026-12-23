//! Rides the bike into a bench, without a window.

use std::time::{Duration, Instant};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    breakage::{BreakageViewPlugin, Condition, Piece},
    ground::Shape,
    props::{Bench, bench},
};
use benskin_sim::relief::Relief;
use bevy::{
    log::LogPlugin,
    mesh::VertexAttributeValues,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const FRAME: Duration = Duration::from_millis(16);
const LONGEST_LOAD: Duration = Duration::from_secs(20);

fn start(mut app: App) -> App {
    app.add_plugins(SimulationPlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn simulation() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin));
    start(app)
}

/// Puts one bench across the way, 8 m ahead of a bike that already rides at `speed`, and rides.
fn ride_into_a_bench(app: &mut App, speed: f32, frames: u32) {
    let world = app.world_mut();
    let old: Vec<_> = world.query_filtered::<Entity, With<Bench>>().iter(world).collect();
    old.into_iter().for_each(|bench| world.entity_mut(bench).despawn());
    let mut bikes = world.query_filtered::<(&mut LinearVelocity, &Transform), With<Bike>>();
    let mut ahead = f32::NAN;
    for (mut velocity, place) in bikes.iter_mut(world) {
        velocity.0 = Vec3::NEG_Z * speed;
        ahead = place.translation.z - 8.0;
    }
    // `bench` faces the street: this one stands across it.
    world.spawn(bench(0.0, ahead)).insert(Transform::from_xyz(0.0, 0.0, ahead));
    // Just enough throttle to keep this speed.
    app.insert_resource(Controls { throttle: speed / 14.0, steer: 0.0 });
    (0..frames).for_each(|_| app.update());
}

fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<Entity, F>().iter(world).count()
}

fn tipped(app: &mut App) -> usize {
    let world = app.world_mut();
    let mut benches = world.query::<&Condition>();
    benches.iter(world).filter(|&&bench| bench == Condition::Tipped).count()
}

fn bike_z(app: &mut App) -> f32 {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
    bikes.single(world).map_or(f32::NAN, |bike| bike.translation.z)
}

#[test]
fn a_fast_bike_breaks_the_bench_in_two_and_rides_on() {
    let mut app = simulation();
    ride_into_a_bench(&mut app, 14.0, 120);
    assert_eq!((count::<With<Bench>>(&mut app), count::<With<Piece>>(&mut app)), (0, 2));
    assert!(bike_z(&mut app) < -12.0, "the bike is at {}", bike_z(&mut app));
}

#[test]
fn a_slower_bike_knocks_the_bench_over_whole() {
    let mut app = simulation();
    ride_into_a_bench(&mut app, 6.0, 120);
    assert_eq!((tipped(&mut app), count::<With<Piece>>(&mut app)), (1, 0));
}

/// The ground exists only around the bike.
#[test]
fn a_bench_on_its_side_stays_there_when_the_ground_goes_away() {
    let mut app = simulation();
    ride_into_a_bench(&mut app, 6.0, 400);
    let world = app.world_mut();
    let bench = world.query_filtered::<&Transform, With<Bench>>().single(world).unwrap();
    let height = bench.translation.y;
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    bikes.single_mut(world).unwrap().translation.z = 250.0;
    (0..200).for_each(|_| app.update());
    let world = app.world_mut();
    let bench = world.query_filtered::<&Transform, With<Bench>>().single(world).unwrap();
    assert!((bench.translation.y - height).abs() < 0.01, "it fell to {}", bench.translation);
}

#[test]
fn a_slow_bike_stops_at_the_bench() {
    let mut app = simulation();
    ride_into_a_bench(&mut app, 3.0, 0);
    // Steady at 3 m/s: a held throttle would go faster.
    for _ in 0..300 {
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&mut LinearVelocity, With<Bike>>();
        bikes.single_mut(world).unwrap().z = -3.0;
        app.update();
    }
    let hit = (tipped(&mut app), count::<With<Piece>>(&mut app));
    assert_eq!((count::<With<Bench>>(&mut app), hit), (1, (0, 0)));
    let z = bike_z(&mut app);
    assert!((-7.5..-5.0).contains(&z), "the bike is at {z}, and the bench at -8");
}

#[test]
fn two_hits_in_the_same_step_break_a_bench_once() {
    let mut app = simulation();
    // Long enough for the bike to ride at this speed, but not to reach the bench.
    ride_into_a_bench(&mut app, 14.0, 5);
    let world = app.world_mut();
    let bench = world.query_filtered::<Entity, With<Bench>>().single(world).unwrap();
    let bike = world.query_filtered::<Entity, With<Bike>>().single(world).unwrap();
    let hit =
        CollisionStart { collider1: bench, collider2: bike, body1: Some(bench), body2: Some(bike) };
    let mut twice = world.commands();
    twice.trigger(hit);
    twice.trigger(hit);
    world.flush();
    assert_eq!(count::<With<Piece>>(&mut app), 2);
}

#[test]
fn the_pieces_lie_on_the_ground_and_stop() {
    let mut app = simulation();
    ride_into_a_bench(&mut app, 14.0, 500);
    let world = app.world_mut();
    let mut pieces = world.query_filtered::<(&Transform, Has<RigidBody>), With<Piece>>();
    for (place, moves) in pieces.iter(world) {
        assert!((0.0..0.5).contains(&place.translation.y), "a piece is at {}", place.translation);
        assert!(!moves, "a piece still costs the physics");
    }
}

#[test]
fn many_broken_benches_never_leave_more_than_ten_pieces_nor_trap_the_bike() {
    let mut app = simulation();
    for _ in 0..7 {
        let before = bike_z(&mut app);
        ride_into_a_bench(&mut app, 14.0, 90);
        assert!(bike_z(&mut app) < before - 9.0, "a piece trapped the bike");
    }
    assert_eq!(count::<With<Piece>>(&mut app), 10);
}

/// The corners of each drawn piece, before it moves.
fn drawn_pieces(asset_folder: &str) -> Vec<Vec3> {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(AssetPlugin { file_path: asset_folder.into(), ..default() })
            .set(RenderPlugin {
                render_creation: WgpuSettings { backends: None, ..default() }.into(),
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
        BreakageViewPlugin,
    ));
    let mut app = start(app);
    let loading = Instant::now();
    // Long enough for the model to load, or to be found missing.
    while loading.elapsed() < Duration::from_secs(3) {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    let clock = Instant::now();
    ride_into_a_bench(&mut app, 14.0, 0);
    while count::<With<Piece>>(&mut app) == 0 {
        assert!(clock.elapsed() < LONGEST_LOAD, "the bench does not break");
        app.update();
    }
    let world = app.world_mut();
    let mut drawn = world.query::<(&Mesh3d, Option<&ChildOf>, Has<Piece>)>();
    let mut pieces = world.query_filtered::<&Transform, With<Piece>>();
    let pieces = pieces.query(world);
    let meshes = world.resource::<Assets<Mesh>>();
    let mut corners = Vec::new();
    for (mesh, parent, is_piece) in drawn.query(world).iter() {
        let place = if is_piece { None } else { parent.map(ChildOf::parent) };
        let Some(place) = place.and_then(|piece| pieces.get(piece).ok()) else { continue };
        let positions = meshes.get(mesh).and_then(|mesh| mesh.attribute(Mesh::ATTRIBUTE_POSITION));
        let Some(VertexAttributeValues::Float32x3(points)) = positions else {
            continue;
        };
        corners.extend(points.iter().map(|&at| place.transform_point(at.into())));
    }
    corners
}

#[test]
fn when_it_breaks_the_drawn_pieces_make_the_whole_bench() {
    let corners = drawn_pieces("assets");
    let low = corners.iter().copied().reduce(Vec3::min).unwrap();
    let high = corners.iter().copied().reduce(Vec3::max).unwrap();
    // In one step of the physics, a piece moves less than 15 cm.
    let gap = (high - low - Vec3::new(1.5, 0.49, 0.34)).abs().max_element();
    assert!(gap < 0.15, "the pieces cover {}", high - low);
}
