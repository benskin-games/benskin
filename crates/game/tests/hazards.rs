//! Rides the bike over potholes, puddles and goats without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls, Feel},
    client::Client,
    ground::Shape,
    hazard::{Goat, POTHOLE_SIZE, PUDDLE_SIZE, Pothole, Puddle, goat, pothole, puddle},
};
use benskin_sim::{comfort::Mood, relief::Relief, riding::Handling};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const PAST_THE_HAZARD_AT_FULL_THROTTLE: u32 = 280;
const PAST_THE_HAZARD_SLOWLY: u32 = 750;

/// On flat ground, so each test judges its hazard alone.
fn new_app(hazards: impl FnOnce(&mut World)) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
        .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    hazards(app.world_mut());
    app.update();
    app
}

fn ride_with(hazards: impl FnOnce(&mut World), controls: Controls, frames: u32) -> App {
    let mut app = new_app(hazards);
    app.insert_resource(controls);
    for _ in 0..frames {
        app.update();
    }
    app
}

fn bike_pose(app: &mut App) -> Option<(Transform, Vec3)> {
    let world = app.world_mut();
    let mut query = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
    query.single(world).ok().map(|(transform, velocity)| (*transform, velocity.0))
}

fn mood(app: &mut App) -> Option<Mood> {
    let world = app.world_mut();
    let mut query = world.query::<&Client>();
    query.single(world).ok().map(Client::mood)
}

/// The goat of this test: the street has its own goats, further away.
fn goat_x(app: &mut App) -> Option<f32> {
    let world = app.world_mut();
    let mut query = world.query_filtered::<&Transform, With<Goat>>();
    let mut goats = query.iter(world).map(|transform| transform.translation);
    goats.find(|goat| (goat.z + 30.0).abs() < 25.0).map(|goat| goat.x)
}

/// The puddle ends at z = -32, and the back wheel leaves it one bike length later.
const STILL_STEERING_ON_THE_WAY_OUT: f32 = -33.5;
const STRAIGHT_BEFORE_THE_WAY_OUT: f32 = -31.0;

/// Steers left from z = -28 until `until`, and returns how far the bike got.
fn steer_until(app: &mut App, until: f32, throttle: f32, frames: u32) -> f32 {
    let mut lowest = f32::INFINITY;
    for _ in 0..frames {
        let Some((transform, _)) = bike_pose(app) else { break };
        let z = transform.translation.z;
        lowest = lowest.min(z);
        let steer = if (until..=-28.0).contains(&z) { 1.0 } else { 0.0 };
        app.insert_resource(Controls { throttle, steer });
        app.update();
    }
    lowest
}

fn max_sideways_while_steering(in_puddle: bool, throttle: f32, frames: u32) -> (f32, f32) {
    let mut app = new_app(|world| {
        if in_puddle {
            world.spawn(puddle(0.0, -30.0));
        }
    });
    let mut max_sideways = 0.0f32;
    let mut max_y = f32::MIN;
    for _ in 0..frames {
        let Some((pose, _)) = bike_pose(&mut app) else { break };
        let steer = if (STILL_STEERING_ON_THE_WAY_OUT..=-28.0).contains(&pose.translation.z) {
            1.0
        } else {
            0.0
        };
        app.insert_resource(Controls { throttle, steer });
        app.update();
        let Some((transform, velocity)) = bike_pose(&mut app) else { break };
        max_y = max_y.max(transform.translation.y);
        if steer != 0.0 {
            let sideways = velocity.dot(*transform.right());
            max_sideways = max_sideways.max(sideways.abs());
        }
    }
    (max_sideways, max_y)
}

fn spawn_goat_when_bike_reaches(app: &mut App, x: f32, spawned: &mut bool) {
    let Some((transform, _)) = bike_pose(app) else { return };
    if !*spawned && transform.translation.z <= -28.0 {
        app.world_mut().spawn(goat(x, -30.0));
        *spawned = true;
    }
}

/// Rides straight over a pothole and returns the highest point of the bike once it has settled.
fn ride_over_a_pothole(throttle: f32, frames: u32) -> (App, f32) {
    let mut app = new_app(|world| {
        world.spawn(pothole(0.0, -30.0));
    });
    app.insert_resource(Controls { throttle, steer: 0.0 });
    let mut highest = f32::MIN;
    for _ in 0..frames {
        app.update();
        let Some((Transform { translation: position, .. }, _)) = bike_pose(&mut app) else { break };
        if position.z < -20.0 {
            highest = highest.max(position.y);
        }
    }
    (app, highest)
}

#[test]
fn a_pothole_shakes_the_client_at_full_throttle() {
    let mut app = ride_with(
        |world| {
            world.spawn(pothole(0.0, -30.0));
        },
        Controls { throttle: 1.0, steer: 0.0 },
        PAST_THE_HAZARD_AT_FULL_THROTTLE,
    );
    assert_eq!(mood(&mut app).unwrap(), Mood::Worried);
}

#[test]
fn a_pothole_taken_slowly_leaves_the_client_calm() {
    let (mut app, highest) = ride_over_a_pothole(0.3, PAST_THE_HAZARD_SLOWLY);
    assert!(highest > 0.52, "the bike never felt the pothole: highest y = {highest}");
    let z = bike_pose(&mut app).unwrap().0.translation.z;
    assert!(z < -35.0, "bike only reached z = {z}");
    assert_eq!(mood(&mut app).unwrap(), Mood::Calm);
}

#[test]
fn passing_beside_a_pothole_leaves_the_client_calm() {
    let mut app = ride_with(
        |world| {
            world.spawn(pothole(3.0, -30.0));
        },
        Controls { throttle: 1.0, steer: 0.0 },
        PAST_THE_HAZARD_AT_FULL_THROTTLE,
    );
    let z = bike_pose(&mut app).unwrap().0.translation.z;
    assert!(z < -35.0, "bike only reached z = {z}");
    assert_eq!(mood(&mut app).unwrap(), Mood::Calm);
}

#[test]
fn a_pothole_throws_the_bike_up_at_full_throttle() {
    let (_, highest) = ride_over_a_pothole(1.0, PAST_THE_HAZARD_AT_FULL_THROTTLE);
    assert!(highest > 0.7, "bike only reached y = {highest}");
}

#[test]
fn leaving_a_puddle_sideways_shakes_the_client_at_full_throttle() {
    let mut app = new_app(|world| {
        world.spawn(puddle(0.0, -30.0));
    });
    let until = STILL_STEERING_ON_THE_WAY_OUT;
    let lowest = steer_until(&mut app, until, 1.0, PAST_THE_HAZARD_AT_FULL_THROTTLE);
    assert!(lowest < -35.0, "bike only reached z = {lowest}");
    assert_eq!(mood(&mut app).unwrap(), Mood::Worried);
}

#[test]
fn straightening_before_leaving_a_puddle_keeps_the_client_calm() {
    let mut app = new_app(|world| {
        world.spawn(puddle(0.0, -30.0));
    });
    let until = STRAIGHT_BEFORE_THE_WAY_OUT;
    let lowest = steer_until(&mut app, until, 1.0, PAST_THE_HAZARD_AT_FULL_THROTTLE);
    assert!(lowest < -35.0, "bike only reached z = {lowest}");
    assert_eq!(mood(&mut app).unwrap(), Mood::Calm);
}

#[test]
fn steering_in_a_puddle_slowly_leaves_the_client_calm() {
    let mut app = new_app(|world| {
        world.spawn(puddle(0.0, -30.0));
    });
    let lowest = steer_until(&mut app, STILL_STEERING_ON_THE_WAY_OUT, 0.3, PAST_THE_HAZARD_SLOWLY);
    assert!(lowest < -28.0, "bike never entered the puddle: lowest z = {lowest}");
    assert_eq!(mood(&mut app).unwrap(), Mood::Calm);
}

#[test]
fn crossing_a_puddle_straight_leaves_the_client_calm() {
    let mut app = ride_with(
        |world| {
            world.spawn(puddle(0.0, -30.0));
        },
        Controls { throttle: 1.0, steer: 0.0 },
        PAST_THE_HAZARD_AT_FULL_THROTTLE,
    );
    let z = bike_pose(&mut app).unwrap().0.translation.z;
    assert!(z < -35.0, "bike only reached z = {z}");
    assert_eq!(mood(&mut app).unwrap(), Mood::Calm);
}

#[test]
fn a_puddle_lets_the_bike_slide_sideways() {
    let (sideways, highest) =
        max_sideways_while_steering(true, 1.0, PAST_THE_HAZARD_AT_FULL_THROTTLE);
    assert!(sideways > 1.0, "bike slid only {sideways} m/s sideways");
    assert!(highest <= 0.6, "puddle lifted the bike to y = {highest}");
}

#[test]
fn a_puddle_taken_slowly_still_slides_the_bike_a_little() {
    let (sideways, _) = max_sideways_while_steering(true, 0.3, PAST_THE_HAZARD_SLOWLY);
    assert!((0.3..1.2).contains(&sideways), "bike slid {sideways} m/s sideways");
}

#[test]
fn dry_road_holds_the_bike_while_steering() {
    let (sideways, _) = max_sideways_while_steering(false, 1.0, PAST_THE_HAZARD_AT_FULL_THROTTLE);
    assert!(sideways < 0.5, "bike slid {sideways} m/s sideways on dry road");
}

/// Rides into a goat and returns the biggest loss of forward speed between two frames.
fn ride_into_a_goat(goat_x: f32, throttle: f32, frames: u32) -> (App, f32) {
    let mut app = new_app(|_| {});
    app.insert_resource(Controls { throttle, steer: 0.0 });
    let mut spawned = false;
    let mut previous_speed = 0.0f32;
    let mut biggest_drop = 0.0f32;
    for _ in 0..frames {
        spawn_goat_when_bike_reaches(&mut app, goat_x, &mut spawned);
        app.update();
        let Some((transform, velocity)) = bike_pose(&mut app) else { break };
        let speed = velocity.dot(*transform.forward());
        biggest_drop = biggest_drop.max(previous_speed - speed);
        previous_speed = speed;
    }
    assert!(spawned, "the bike never reached z = -28");
    (app, biggest_drop)
}

#[test]
fn a_goat_shakes_the_client_and_slows_the_bike_at_full_throttle() {
    let (mut app, drop) = ride_into_a_goat(0.0, 1.0, PAST_THE_HAZARD_AT_FULL_THROTTLE);
    assert!(drop > 3.0, "forward speed dropped only {drop} m/s");
    assert_eq!(mood(&mut app).unwrap(), Mood::Worried);
}

#[test]
fn a_goat_bumped_slowly_leaves_the_client_calm() {
    let (mut app, drop) = ride_into_a_goat(0.0, 0.3, PAST_THE_HAZARD_SLOWLY);
    assert!(drop > 1.0, "the bike never bumped the goat: drop {drop} m/s");
    let z = bike_pose(&mut app).unwrap().0.translation.z;
    assert!(z < -35.0, "bike only reached z = {z}");
    assert_eq!(mood(&mut app).unwrap(), Mood::Calm);
}

#[test]
fn a_bumped_goat_runs_out_of_the_street() {
    let (mut app, drop) = ride_into_a_goat(0.0, 1.0, PAST_THE_HAZARD_AT_FULL_THROTTLE);
    assert!(drop > 3.0, "the bike never bumped the goat: drop {drop} m/s");
    app.insert_resource(Controls::default());
    for _ in 0..1_100 {
        app.update();
    }
    assert_eq!(goat_x(&mut app), None, "the goat is still in the street");
}

#[test]
fn a_bumped_goat_lies_there_for_a_while_and_then_runs_away_from_the_bike() {
    let slightly_left = -0.5;
    let (mut app, drop) = ride_into_a_goat(slightly_left, 1.0, PAST_THE_HAZARD_AT_FULL_THROTTLE);
    assert!(drop > 3.0, "the bike never bumped the goat: drop {drop} m/s");
    // It has stopped to slide after a second.
    (0..64).for_each(|_| app.update());
    let lies = goat_x(&mut app).unwrap();
    assert!((-2.5..slightly_left).contains(&lies), "the goat slid to x = {lies}");
    (0..64).for_each(|_| app.update());
    assert_eq!(goat_x(&mut app), Some(lies), "it is up at once");
    let runs = (0..64 * 10).find_map(|_| {
        app.update();
        goat_x(&mut app).filter(|x| (x - lies).abs() > 1.0)
    });
    assert!(runs.is_some_and(|x| x < lies), "it lies at {lies} and runs to {runs:?}");
}

#[test]
fn the_middle_of_the_street_is_clear_where_the_tests_ride() {
    let mut app = new_app(|_| {});
    let world = app.world_mut();
    let mut goats = world.query_filtered::<&Transform, With<Goat>>();
    let first_goat = goats.iter(world).map(|goat| goat.translation.z).fold(f32::MIN, f32::max);
    assert!(first_goat < -175.0, "a goat walks at z = {first_goat}");

    let mut flat =
        world.query_filtered::<(&Transform, Has<Puddle>), Or<(With<Pothole>, With<Puddle>)>>();
    for (transform, is_puddle) in flat.iter(world) {
        let Vec3 { x, z, .. } = transform.translation;
        let width = if is_puddle { PUDDLE_SIZE.x } else { POTHOLE_SIZE.x };
        let edge = x.abs() - width / 2.0;
        assert!(z < -175.0 || edge > bike::SIZE.x / 2.0, "a hazard at {x}, {z} is in the way");
    }
}

#[test]
fn the_street_has_potholes_puddles_and_goats() {
    let mut app = new_app(|_| {});
    let world = app.world_mut();
    let kinds = [
        world.query::<&Pothole>().iter(world).count(),
        world.query::<&Puddle>().iter(world).count(),
        world.query::<&Goat>().iter(world).count(),
    ];
    assert!(kinds.iter().all(|&count| count > 0), "potholes, puddles, goats: {kinds:?}");
}

#[test]
fn a_goat_nobody_bumps_walks_from_one_side_to_the_other() {
    let mut app = new_app(|world| {
        world.spawn(goat(0.0, -30.0));
    });
    let mut seen = Vec::new();
    for _ in 0..1_000 {
        app.update();
        seen.extend(goat_x(&mut app));
    }
    let leftmost = seen.iter().copied().fold(f32::MAX, f32::min);
    let rightmost = seen.iter().copied().fold(f32::MIN, f32::max);
    assert!((-6.0..-4.0).contains(&leftmost), "leftmost x = {leftmost}");
    assert!((4.0..6.0).contains(&rightmost), "rightmost x = {rightmost}");
}
