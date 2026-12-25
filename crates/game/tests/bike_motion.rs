//! Watches the bike move, without a window.

use std::time::{Duration, Instant};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel},
    bike_motion::{BikeMotionPlugin, Moving, OnStand, Pose},
    bike_view::{BikeBoxes, BikeLook, BikeViewPlugin, Driver},
    client::Client,
    ground::Shape,
    view::ViewPlugin,
};
use benskin_sim::{comfort::Mood, relief::Relief, riding::Handling};
use bevy::{
    input::InputPlugin,
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const FAST: Controls = Controls { throttle: 1.0, steer: 0.0 };
const LEFT: Controls = Controls { throttle: 1.0, steer: 1.0 };
const BRAKE: Controls = Controls { throttle: -1.0, steer: 0.0 };
const FRAME: Duration = Duration::from_millis(16);

/// The game and what the player sees, on flat ground. A folder without the model leaves the boxes.
fn game(asset_folder: &str) -> App {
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
        SimulationPlugin,
        ViewPlugin,
        BikeViewPlugin,
        BikeMotionPlugin,
    ))
    // These tests count on the quick start and turns of the other riders.
    .insert_resource(Feel(Handling::OTHERS))
    .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
    .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app
}

/// The bike as boxes, then as its model.
fn both_looks() -> [App; 2] {
    let mut boxes = game("no-such-folder");
    let mut model = game("assets");
    hold(&mut boxes, Controls::default(), 60);
    // The first frame puts the boxes there. Before it, none are there to wait for.
    model.update();
    assert!(has_boxes(&mut model), "no boxes stand in for the model");
    let start = Instant::now();
    while has_boxes(&mut model) {
        model.update();
        assert!(start.elapsed() < Duration::from_secs(20), "the model never loads");
        std::thread::sleep(Duration::from_millis(5));
    }
    hold(&mut model, Controls::default(), 60);
    assert!(has_boxes(&mut boxes), "the boxes are gone");
    [boxes, model]
}

fn has_boxes(app: &mut App) -> bool {
    let world = app.world_mut();
    world.query::<&BikeBoxes>().iter(world).count() > 0
}

/// The game sets the controls from the keyboard before each step, so the test sets them after.
fn hold(app: &mut App, controls: Controls, frames: u32) {
    #[derive(Resource)]
    struct Held(Controls);
    if !app.world().contains_resource::<Held>() {
        app.add_systems(FixedPreUpdate, |held: Res<Held>, mut asked: ResMut<Controls>| {
            *asked = held.0;
        });
    }
    app.insert_resource(Held(controls));
    for _ in 0..frames {
        app.update();
    }
}

fn place<Shown: Component>(app: &mut App) -> Option<Transform> {
    let world = app.world_mut();
    world.query_filtered::<&Transform, With<Shown>>().single(world).ok().copied()
}

/// Where a part is, inside what holds it.
fn part(app: &mut App, name: &str) -> Option<Transform> {
    let world = app.world_mut();
    let mut parts = world.query::<(&Name, &Transform)>();
    parts.iter(world).find(|(found, _)| found.as_str() == name).map(|(_, &place)| place)
}

/// Height of a part above the ground.
fn height(app: &mut App, name: &str) -> Option<f32> {
    let world = app.world_mut();
    let mut parts = world.query::<(&Name, &GlobalTransform)>();
    let (_, place) = parts.iter(world).find(|(found, _)| found.as_str() == name)?;
    Some(place.translation().y)
}

fn turned(before: Transform, after: Transform) -> f32 {
    before.rotation.angle_between(after.rotation)
}

#[test]
fn the_wheels_roll_until_a_hard_brake_locks_them() {
    for mut app in both_looks() {
        for wheel in ["wheel_front", "wheel_rear"] {
            hold(&mut app, FAST, 60);
            let rolling = part(&mut app, wheel).unwrap();
            hold(&mut app, FAST, 1);
            assert!(turned(rolling, part(&mut app, wheel).unwrap()) > 0.1, "{wheel} does not roll");
            hold(&mut app, BRAKE, 5);
            let locked = part(&mut app, wheel).unwrap();
            hold(&mut app, BRAKE, 5);
            assert!(turned(locked, part(&mut app, wheel).unwrap()) < 1e-3, "{wheel} is not locked");
        }
    }
}

#[test]
fn the_handlebar_follows_the_steering_and_holds_the_front_wheel() {
    for mut app in both_looks() {
        let straight = part(&mut app, "handlebar").unwrap();
        hold(&mut app, LEFT, 30);
        let left = straight.rotation.inverse() * part(&mut app, "handlebar").unwrap().rotation;
        assert!(left.to_euler(EulerRot::YXZ).0 > 0.1, "{left}");
        let world = app.world_mut();
        let mut parts = world.query::<(&Name, &ChildOf)>();
        let holder = parts.iter(world).find(|(name, _)| name.as_str() == "wheel_front").unwrap().1;
        assert_eq!(world.get::<Name>(holder.parent()).unwrap().as_str(), "handlebar");
    }
}

#[test]
fn the_bike_leans_into_a_turn_with_everyone_on_it() {
    for mut app in both_looks() {
        hold(&mut app, LEFT, 60);
        let leans = [
            place::<BikeLook>(&mut app).unwrap(),
            place::<Driver>(&mut app).unwrap(),
            place::<Client>(&mut app).unwrap(),
        ];
        for lean in leans {
            assert!(lean.up().x < -0.2, "leans by {}", lean.up().x);
        }
        assert!(place::<Bike>(&mut app).unwrap().up().y > 0.999, "the real bike leans too");
    }
}

#[test]
fn the_body_moves_on_its_wheels_when_the_bike_lands() {
    for mut app in both_looks() {
        let (frame, wheel) =
            (height(&mut app, "frame").unwrap(), height(&mut app, "wheel_rear").unwrap());
        let front = height(&mut app, "wheel_front").unwrap();
        let world = app.world_mut();
        world.query_filtered::<&mut LinearVelocity, With<Bike>>().single_mut(world).unwrap().y =
            2.0;
        let mut lowest = f32::MAX;
        for _ in 0..90 {
            hold(&mut app, Controls::default(), 1);
            lowest = lowest.min(height(&mut app, "frame").unwrap() - frame);
            assert!(height(&mut app, "wheel_rear").unwrap() > wheel - 0.01, "the rear wheel sinks");
            assert!(
                height(&mut app, "wheel_front").unwrap() > front - 0.01,
                "the front wheel sinks"
            );
        }
        assert!(lowest < -0.03, "the body only goes {lowest} m down");
    }
}

#[test]
fn people_bend_under_the_brakes_and_jump_on_a_bump() {
    for mut app in both_looks() {
        let (driver, client) =
            (place::<Driver>(&mut app).unwrap(), place::<Client>(&mut app).unwrap());
        hold(&mut app, FAST, 120);
        hold(&mut app, BRAKE, 40);
        for bent in [place::<Driver>(&mut app).unwrap(), place::<Client>(&mut app).unwrap()] {
            assert!(bent.up().z < -0.1, "bends by {}", bent.up().z);
        }
        hold(&mut app, Controls::default(), 120);
        let world = app.world_mut();
        world.query_filtered::<&mut LinearVelocity, With<Bike>>().single_mut(world).unwrap().y =
            3.0;
        let mut highest = Vec2::ZERO;
        for _ in 0..90 {
            hold(&mut app, Controls::default(), 1);
            let look = place::<BikeLook>(&mut app).unwrap().translation.y + 0.5;
            let above =
                |now: Transform, rest: Transform| now.translation.y - rest.translation.y - look;
            let hop = Vec2::new(
                above(place::<Driver>(&mut app).unwrap(), driver),
                above(place::<Client>(&mut app).unwrap(), client),
            );
            highest = highest.max(hop);
        }
        assert!(highest.min_element() > 0.02, "they only jump {highest} m");
    }
}

#[test]
fn the_stand_is_folded_until_the_driver_gets_off() {
    for mut app in both_looks() {
        let folded = part(&mut app, "stand").unwrap();
        let world = app.world_mut();
        let bike = world.query_filtered::<Entity, With<Bike>>().single(world).unwrap();
        world.entity_mut(bike).insert(OnStand);
        hold(&mut app, Controls::default(), 60);
        assert!(turned(folded, part(&mut app, "stand").unwrap()) > 1.5, "the stand does not move");
    }
}

/// A turn, bumps, then the brakes.
fn drive(app: &mut App, frames_per_second: u32) {
    app
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            Duration::from_secs(1) / frames_per_second,
        ))
        .add_systems(FixedPreUpdate, |time: Res<Time>, mut controls: ResMut<Controls>| {
            let steer = if (2.0..2.3).contains(&time.elapsed_secs()) { 0.3 } else { 0.0 };
            let throttle = if time.elapsed_secs() < 6.5 { 1.0 } else { -1.0 };
            *controls = Controls { throttle, steer };
        });
}

/// A ride on the real street, without a picture.
fn street(moves: bool, frames_per_second: u32, seconds: u32) -> (App, Vec<Pose>) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin));
    drive(&mut app, frames_per_second);
    if moves {
        app.add_plugins(BikeMotionPlugin);
    }
    app.finish();
    app.cleanup();
    let mut poses = Vec::new();
    for _ in 0..seconds * frames_per_second {
        app.update();
        let world = app.world_mut();
        let share = world.resource::<Time<Fixed>>().overstep_fraction();
        if let Ok(moving) = world.query::<&Moving>().single(world) {
            poses.push(moving.shown(share));
        }
    }
    (app, poses)
}

#[test]
fn what_the_player_sees_never_changes_the_ride() {
    let ride = |moves| {
        let (mut app, _) = street(moves, 60, 8);
        let world = app.world_mut();
        let mood: Option<Mood> = world.query::<&Client>().single(world).ok().map(Client::mood);
        let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
        let (&place, &velocity) = bikes.single(world).unwrap();
        (place, velocity, mood)
    };
    assert_eq!(ride(true), ride(false));
}

#[test]
fn the_movement_is_the_same_at_30_60_and_120_frames_per_second() {
    let at = |rate: u32| -> Vec<Pose> {
        let (_, poses) = street(true, rate, 8);
        // The poses that all three rates show, at the same times.
        poses.into_iter().step_by((rate / 30) as usize).collect()
    };
    let slow = at(30);
    assert_eq!(slow.len(), 240);
    assert!(slow.iter().any(|pose| pose.body.abs() > 0.03), "the street does not shake the bike");
    for rate in [60, 120] {
        for (one, other) in slow.iter().zip(at(rate)) {
            let pairs = [
                (one.handlebar, other.handlebar),
                (one.lean, other.lean),
                (one.body, other.body),
                (one.sway, other.sway),
                (one.hop, other.hop),
            ];
            let widest = pairs.iter().map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            assert!(widest < 1e-3, "{one:?} is not {other:?} at {rate} frames per second");
        }
    }
}

/// The rules only move 64 times per second, so without care every other frame would stand still.
#[test]
fn a_wheel_moves_in_every_frame_at_120_frames_per_second() {
    let (_, poses) = street(true, 120, 3);
    let moved = poses[120..].windows(2).map(|pair| (pair[1].roll - pair[0].roll).abs());
    assert!(moved.clone().all(|by| by > 0.05), "{:?}", moved.fold(f32::MAX, f32::min));
}

/// Rides with a camera, and returns where the player sees the bike and the camera in each frame.
fn filmed(frames_per_second: u32, seconds: u32, ground: Relief) -> (App, Vec<[Vec3; 2]>) {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin, SimulationPlugin, ViewPlugin))
        .insert_resource(Shape(ground));
    drive(&mut app, frames_per_second);
    app.finish();
    app.cleanup();
    let mut film = Vec::new();
    for _ in 0..seconds * frames_per_second {
        app.update();
        let shown = (place::<Bike>(&mut app), place::<Camera3d>(&mut app));
        let (Some(bike), Some(camera)) = shown else { unreachable!("no bike or no camera") };
        film.push([bike.translation, camera.translation]);
    }
    (app, film)
}

/// The physics only moves the bike 64 times per second. A fast screen shows it in between too.
#[test]
fn the_bike_and_the_camera_glide_at_120_frames_per_second() {
    let (_, film) = filmed(120, 3, Relief::flat());
    // The first second has the start, where the bike hardly moves.
    let film = &film[120..];
    let moved = film.windows(2).map(|pair| pair[1][0].distance(pair[0][0]));
    let slowest = moved.fold(f32::MAX, f32::min);
    assert!(slowest > 0.01, "the bike moved only {slowest} m in a frame");
    let away: Vec<f32> = film.iter().map(|[bike, camera]| bike.distance(*camera)).collect();
    let jump = away.windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max);
    assert!(jump < 0.02, "the camera jumped by {jump} m towards or away from the bike");
}

#[test]
fn the_smooth_picture_never_changes_the_ride() {
    let ends = |mut app: App| {
        let world = app.world_mut();
        let mut bikes =
            world.query_filtered::<(&Position, &Rotation, &LinearVelocity), With<Bike>>();
        let (&place, &turned, &velocity) = bikes.single(world).unwrap();
        (place, turned, velocity)
    };
    let (filmed, _) = filmed(120, 8, Shape::default().0);
    let (alone, _) = street(false, 120, 8);
    assert_eq!(ends(filmed), ends(alone));
}
