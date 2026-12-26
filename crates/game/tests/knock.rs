//! Rides the bike into something solid, without a window: it bounces back, turns, or falls and
//! gets up again.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel, heading},
    client::Client,
    floored::Floored,
    ground::Shape,
    knock::Knocked,
    on_foot::{ChangeSeat, OnFoot},
    parts::Obstructs,
    play::groves::GrassNearby,
    riders::{self, OtherRider, RidersPlugin, Traffic},
    way_home::WalksHome,
};
use benskin_sim::{
    crash::Obstacle,
    relief::Relief,
    riding::{Handling, TOP_SPEED},
    shock::Moment,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_millis(16);
const BACK: Controls = Controls { throttle: -1.0, steer: 0.0 };
/// A line beside the town, on which nothing stands.
const EMPTY: f32 = 150.0;

/// A bike with this speed on flat ground, 6 m before something 8 m wide, turned by this angle.
fn before_a_wall(speed: f32, turned: f32, obstacle: Obstacle) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(Controls { throttle: speed / TOP_SPEED, steer: 0.0 })
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    // High grass grows on this line, and these hits need their full speed.
    app.world_mut().remove_resource::<GrassNearby>();
    let world = app.world_mut();
    let turned = Quat::from_rotation_y(turned);
    world.spawn((
        RigidBody::Static,
        Collider::cuboid(16.0, 4.0, 1.0),
        Obstructs(obstacle),
        Transform::from_xyz(EMPTY, 1.0, -6.0).with_rotation(turned),
    ));
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        place.translation = Vec3::new(EMPTY, 0.55, 0.0);
        velocity.0 = Vec3::NEG_Z * speed;
    }
    app
}

/// The bike at each step for this long, with the throttle open until the hit.
fn ride(app: &mut App, seconds: f32) -> Vec<(Transform, Vec3, Option<Knocked>)> {
    let steps = (seconds / FRAME.as_secs_f32()) as usize;
    (0..steps)
        .filter_map(|_| {
            app.update();
            let world = app.world_mut();
            let mut bikes = world
                .query_filtered::<(&Transform, &LinearVelocity, Option<&Knocked>), With<Bike>>();
            let now = bikes.iter(world).next().map(|it| (*it.0, it.1.0, it.2.copied()));
            if now.is_some_and(|it| it.2.is_some()) {
                app.insert_resource(Controls::default());
            }
            now
        })
        .collect()
}

#[test]
fn a_slow_hit_sends_the_bike_back_and_the_driver_rides_on() {
    let mut app = before_a_wall(4.0, 0.0, Obstacle::Wall);
    let way = ride(&mut app, 3.5);
    let nearest = way.iter().map(|it| it.0.translation.z).fold(f32::MAX, f32::min);
    let back = way.iter().map(|it| it.1.z).fold(0.0, f32::max);
    assert!(way.iter().any(|it| it.2.is_some()), "nothing knocked the bike");
    assert!((0.2..1.5).contains(&back), "it goes back at {back} m/s");
    assert!(way.iter().filter_map(|it| it.2).all(|it| !it.lies()));
    let last = way.last().unwrap();
    assert!(last.2.is_none() && last.0.translation.z > nearest + 0.05);
}

#[test]
fn a_fast_hit_throws_the_bike_on_its_side_until_the_driver_lifts_it() {
    let mut app = before_a_wall(12.0, 0.0, Obstacle::Vehicle);
    let way = ride(&mut app, 3.0);
    assert!(way.iter().filter_map(|it| it.2).any(|it| it.lies()));
    assert_eq!(way.last().unwrap().2.map(|it| it.moment()), Some(Moment::Returns));
    ride(&mut app, 2.0);
    app.insert_resource(BACK);
    let way = ride(&mut app, 1.0);
    let (_, velocity, knocked) = *way.last().unwrap();
    assert!(knocked.is_none() && velocity.length() > 0.2, "{velocity}, {knocked:?}");
}

#[test]
fn a_wall_at_an_angle_turns_the_bike_along_it() {
    for turned in [0.8_f32, -0.8] {
        let mut app = before_a_wall(7.0, turned, Obstacle::Wall);
        let way = ride(&mut app, 1.6);
        let ahead = heading(&way.last().unwrap().0);
        let left = Vec3::NEG_Z.cross(ahead).y;
        // This wall pushes to the other side.
        assert!(left * turned < -0.05, "{ahead} at a wall turned by {turned}");
    }
}

#[test]
fn nobody_gets_off_a_bike_that_lies_on_the_street() {
    let mut app = before_a_wall(12.0, 0.0, Obstacle::Wall);
    ride(&mut app, 2.5);
    app.world_mut().write_message(ChangeSeat);
    ride(&mut app, 0.2);
    let world = app.world_mut();
    assert_eq!(world.query::<&OnFoot>().iter(world).count(), 0);
}

#[test]
fn a_client_falls_with_the_bike_and_walks_away_once_they_are_up() {
    let mut app = before_a_wall(0.0, 0.0, Obstacle::Wall);
    // Faster step by step, or the client would mind the start already.
    for speed in 1..=12 {
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
        for (mut place, mut velocity) in bikes.iter_mut(world) {
            place.translation.z = 0.0;
            velocity.0 = Vec3::NEG_Z * speed as f32;
        }
        app.update();
    }
    let walker = |app: &mut App| {
        let world = app.world_mut();
        let mut walkers = world.query_filtered::<(&Transform, Option<&Floored>), With<WalksHome>>();
        walkers.iter(world).next().map(|(place, floored)| (place.translation, floored.copied()))
    };
    while walker(&mut app).is_none() {
        ride(&mut app, 0.02);
    }
    assert_eq!(app.world_mut().query::<&Client>().iter(app.world()).count(), 0);
    let (start, floored) = walker(&mut app).unwrap();
    assert!(floored.is_some_and(|it| it.thrown.length() > 1.0), "{floored:?}");
    ride(&mut app, 6.0);
    let (lies, floored) = walker(&mut app).unwrap();
    assert!(lies == start && floored.is_some(), "from {start} to {lies}");
    ride(&mut app, 8.0);
    let (walks, floored) = walker(&mut app).unwrap();
    assert!(walks.distance(start) > 0.5 && floored.is_none(), "from {start} to {walks}");
}

#[test]
fn two_bikes_that_meet_head_on_both_fall_and_both_ride_on() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidersPlugin))
        .insert_resource(Traffic::EMPTY)
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(Controls { throttle: 1.0, steer: 0.0 })
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    // High grass grows on this line, and these hits need their full speed.
    app.world_mut().remove_resource::<GrassNearby>();
    let world = app.world_mut();
    let rider = riders::from_the_front(&Shape(Relief::flat()), 1, 0, 0.0);
    let turned = Quat::from_rotation_y(std::f32::consts::PI);
    let place = Transform::from_xyz(EMPTY, 0.55, -6.0).with_rotation(turned);
    let rider = world.spawn(rider).insert((place, LinearVelocity(Vec3::Z * 9.0))).id();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        place.translation = Vec3::new(EMPTY, 0.55, 0.0);
        velocity.0 = Vec3::NEG_Z * 12.0;
    }
    while app.world().get::<Knocked>(rider).is_none() {
        app.update();
    }
    (0..2).for_each(|_| app.update());
    // The hit turns the other one back at once. They may have swerved, so the push can go aside.
    let away = app.world().get::<Knocked>(rider).unwrap().away;
    let speed = app.world().get::<LinearVelocity>(rider).unwrap().dot(away);
    assert!(speed > 1.0, "nothing pushes the other one: {speed} m/s");
    let way = ride(&mut app, 1.0);
    assert!(way.last().unwrap().2.is_some_and(|it| it.lies()), "the player does not lie");
    let other = app.world().get::<Knocked>(rider);
    assert!(other.is_some_and(Knocked::lies), "the other one does not lie: {other:?}");
    let way = ride(&mut app, 5.0);
    assert!(way.last().unwrap().2.is_none());
    let world = app.world_mut();
    let mut riders =
        world.query_filtered::<(&LinearVelocity, Option<&Knocked>), With<OtherRider>>();
    let (velocity, knocked) = riders.get(world, rider).unwrap();
    assert!(knocked.is_none() && velocity.length() > 1.0, "{velocity:?}, {knocked:?}");
}
