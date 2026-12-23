//! Rides the bike against every edge of the ground, and along the line between two pieces of it,
//! without a window.

use std::{
    f32::consts::{FRAC_PI_2, FRAC_PI_4, PI},
    time::Duration,
};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    ground::Shape,
    street,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

/// Towards the sides and the ends of the street, then towards its corners, as a turn to the left.
const WAYS: [f32; 8] =
    [0.0, FRAC_PI_2, PI, -FRAC_PI_2, FRAC_PI_4, 3.0 * FRAC_PI_4, -FRAC_PI_4, -3.0 * FRAC_PI_4];
/// How far from the edge the bike starts, in metres: enough to reach its top speed.
const RUN_UP: f32 = 25.0;

fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// Puts the bike at `x`, `z`, turned to the left by `turn`, and rides at full throttle.
fn start(app: &mut App, x: f32, z: f32, turn: f32) {
    let height = app.world().resource::<Shape>().0.height(x, z) + bike::SIZE.y / 2.0 + 0.05;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    let Ok(mut bike) = bikes.single_mut(world) else { unreachable!("there is one bike") };
    *bike = Transform::from_xyz(x, height, z).with_rotation(Quat::from_rotation_y(turn));
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
}

/// Starts the bike near the edge that it faces.
fn face_the_edge(app: &mut App, turn: f32) {
    let ahead = Quat::from_rotation_y(turn) * Vec3::NEG_Z;
    let edge = Vec3::new(street::WIDTH / 2.0, 0.0, street::HALF_LENGTH);
    let from = |ahead: f32, edge: f32| {
        if ahead.abs() < 0.1 { 0.0 } else { ahead.signum() * (edge - RUN_UP) }
    };
    start(app, from(ahead.x, edge.x), from(ahead.z, edge.z), turn);
}

fn ride(app: &mut App, frames: u32) -> Vec<(Vec3, f32)> {
    let mut places = Vec::new();
    for _ in 0..frames {
        app.update();
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
        let Ok((bike, velocity)) = bikes.single(world) else { unreachable!("there is one bike") };
        places.push((bike.translation, velocity.xz().length()));
    }
    places
}

#[test]
fn a_bike_at_top_speed_never_leaves_the_ground_at_an_edge() {
    for turn in WAYS {
        let mut app = new_app();
        face_the_edge(&mut app, turn);
        let places = ride(&mut app, 600);
        let fastest = places.iter().map(|(_, speed)| *speed).fold(0.0, f32::max);
        assert!(fastest > 12.0, "the bike only reached {fastest} m/s towards {turn}");
        for (at, _) in places {
            let inside = at.x.abs() < street::WIDTH / 2.0 && at.z.abs() < street::HALF_LENGTH;
            assert!(inside && at.y > 0.0, "the bike left the ground at {at}, towards {turn}");
        }
    }
}

#[test]
fn a_bike_stopped_by_an_edge_can_ride_away() {
    for turn in WAYS {
        let mut app = new_app();
        face_the_edge(&mut app, turn);
        ride(&mut app, 400);
        // Back, then away while turning.
        app.insert_resource(Controls { throttle: -1.0, steer: 0.5 });
        let stopped = ride(&mut app, 1)[0].0;
        let away = ride(&mut app, 300).last().unwrap().0;
        assert!(away.distance(stopped) > 4.0, "from {stopped} to {away}, towards {turn}");
    }
}

/// Two pieces of ground meet at 0. A bike that crossed the street there fell between them for ever.
#[test]
fn a_bike_that_falls_between_two_pieces_of_ground_comes_back() {
    let mut app = new_app();
    start(&mut app, 5.0, 0.0, -FRAC_PI_2);
    let places = ride(&mut app, 90);
    let relief = &app.world().resource::<Shape>().0;
    let above = |at: Vec3| at.y - bike::SIZE.y / 2.0 - relief.height(at.x, at.z);
    for &(at, _) in &places {
        assert!(above(at) > -1.0, "the bike is {} m under the ground at {at}", -above(at));
    }
    let end = places.last().unwrap().0;
    assert!(above(end).abs() < 0.2, "the bike ends {} m above the ground", above(end));
}
