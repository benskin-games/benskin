//! Rides from one town to the next at top speed, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    client::Client,
    ground::Shape,
    parts::Damage,
    travel,
};
use benskin_sim::{comfort::Mood, region::Region, riding::TOP_SPEED};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAME: Duration = Duration::from_micros(15_625);
/// A part of the road between Vieux Kwat and Grand Tchop, over two hills: where the bike starts, and the
/// next corners.
const ROAD: [Vec2; 5] = [
    Vec2::new(-740.0, -690.0),
    Vec2::new(-560.0, -715.0),
    Vec2::new(-340.0, -680.0),
    Vec2::new(-140.0, -660.0),
    Vec2::new(60.0, -720.0),
];
/// The bike keeps to the right of the middle, in metres.
const ASIDE: f32 = 1.6;
/// The rider looks this far ahead, in metres.
const LOOKS: f32 = 30.0;
/// This far from the ground, the wheels no longer touch it, in metres.
const IN_THE_AIR: f32 = 0.12;

/// The nearest place of the road this far ahead of `at`.
fn ahead(at: Vec2) -> Vec2 {
    let parts = ROAD.windows(2).map(|ends| {
        let way = ends[1] - ends[0];
        let along = (at - ends[0]).dot(way.normalize()).clamp(0.0, way.length());
        (ends[0], way, along, at.distance(ends[0] + way.normalize() * along))
    });
    let parts: Vec<_> = parts.collect();
    let on = (0..parts.len())
        .min_by(|one, other| parts[*one].3.total_cmp(&parts[*other].3))
        .unwrap_or(0);
    let mut left = parts[on].2 + LOOKS;
    for (from, way, ..) in &parts[on..] {
        if left <= way.length() {
            let forward = way.normalize();
            return from + forward * left + Vec2::new(-forward.y, forward.x) * ASIDE;
        }
        left -= way.length();
    }
    ROAD[ROAD.len() - 1]
}

#[test]
fn a_client_enjoys_the_fastest_ride_from_one_town_to_the_next() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    travel::start_on(&mut app, Region::SecondRoad);
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let start = ahead(ROAD[0] - (ROAD[1] - ROAD[0]).normalize() * LOOKS);
    let height = world.resource::<Shape>().0.height(start.x, start.y) + 0.55;
    let way = ROAD[1] - ROAD[0];
    let place = Transform::from_xyz(start.x, height, start.y)
        .looking_to(Vec3::new(way.x, 0.0, way.y), Vec3::Y);
    for mut bike in world.query_filtered::<&mut Transform, With<Bike>>().iter_mut(world) {
        *bike = place;
    }
    let (mut frames, mut flies, mut fastest) = (0u32, 0u32, 0.0f32);
    for _ in 0..64 * 40 {
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
        let (bike, speed) = bikes.iter(world).next().map(|it| (*it.0, it.1.length())).unwrap();
        let at = bike.translation.xz();
        if at.distance(ROAD[ROAD.len() - 1]) < LOOKS {
            break;
        }
        let wanted = (ahead(at) - at).normalize();
        let heading = bike::heading(&bike).xz().normalize();
        let steer = (-4.0 * heading.perp_dot(wanted)).clamp(-1.0, 1.0);
        let ground = world.resource::<Shape>().0.height(at.x, at.y);
        let over = bike.translation.y - 0.5 - ground;
        (frames, flies) = (frames + 1, flies + u32::from(over > IN_THE_AIR));
        fastest = fastest.max(speed);
        app.insert_resource(Controls { throttle: 1.0, steer });
        app.update();
    }
    let world = app.world_mut();
    let damage = *world.query_filtered::<&Damage, With<Bike>>().single(world).unwrap();
    let moods: Vec<_> = world.query::<&Client>().iter(world).map(Client::mood).collect();
    assert_eq!((damage, moods), (Damage::default(), vec![Mood::Calm]));
    assert!(
        fastest > 2.4 * TOP_SPEED && flies == 0,
        "{fastest} m/s, {flies} of {frames} frames in the air"
    );
}
