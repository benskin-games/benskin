//! Rides the bike against every edge of the ground, and along the line between two pieces of it,
//! without a window.

use std::{f32::consts::FRAC_PI_2, time::Duration};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls, Feel},
    ground::Shape,
    parts::Damage,
    street,
};
use benskin_sim::riding::Handling;
use bevy::{prelude::*, time::TimeUpdateStrategy};

/// How far from the edge the bike starts, in metres: enough to reach its top speed.
const RUN_UP: f32 = 25.0;

fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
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
    let mut bikes = world.query_filtered::<(&mut Transform, &mut Damage), With<Bike>>();
    let Ok((mut bike, mut damage)) = bikes.single_mut(world) else {
        unreachable!("there is one bike")
    };
    // The hits of the last ride broke parts, and a broken bike is slower.
    *damage = Damage::default();
    *bike = Transform::from_xyz(x, height, z).with_rotation(Quat::from_rotation_y(turn));
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
}

/// A place with a free way to an edge of the map, and the turn that faces the edge.
type Way = (Vec2, f32);

/// Two ways to each side of the border of the map, one of them at an angle. No building stands
/// there.
fn ways() -> Vec<Way> {
    let map = street::map();
    let buildings = map.buildings();
    let mut ways = Vec::new();
    for (from, to) in map.outline() {
        let (from, to) = (Vec2::from(from), Vec2::from(to));
        let side = (to - from).normalize().perp();
        let middle = from.midpoint(to);
        let inside =
            if map.has_ground(middle.x + side.x, middle.y + side.y) { side } else { -side };
        for slant in [0.0, 0.5] {
            let way = inside + slant * inside.perp();
            let free = (2..18u8).find_map(|step| {
                let edge = from.lerp(to, f32::from(step) / 20.0);
                let is_free = (0..=20u8).all(|step| {
                    let at = edge + way * RUN_UP * f32::from(step) / 20.0;
                    let on_the_map = step == 0 || map.has_ground(at.x, at.y);
                    on_the_map && buildings.iter().all(|it| it.area.distance(at.x, at.y) > 1.5)
                });
                is_free.then_some(edge + way * RUN_UP)
            });
            let turn = f32::atan2(way.x, way.y);
            ways.extend(free.map(|start| (start, turn)));
        }
    }
    ways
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
    let map = street::map();
    let ways = ways();
    assert!(ways.len() >= 2 * map.outline().len() - 2, "only {} ways", ways.len());
    let mut app = new_app();
    for (from, turn) in ways {
        start(&mut app, from.x, from.y, turn);
        let places = ride(&mut app, 300);
        let fastest = places.iter().map(|(_, speed)| *speed).fold(0.0, f32::max);
        assert!(fastest > 12.0, "the bike only reached {fastest} m/s from {from}");
        for (at, _) in places {
            let inside = map.has_ground(at.x, at.z);
            assert!(inside && at.y > -0.1, "the bike left the ground at {at}, from {from}");
        }
    }
}

#[test]
fn a_bike_stopped_by_an_edge_can_ride_away() {
    let mut app = new_app();
    for (from, turn) in ways() {
        start(&mut app, from.x, from.y, turn);
        ride(&mut app, 250);
        // Back, then away while turning.
        app.insert_resource(Controls { throttle: -1.0, steer: 0.5 });
        let stopped = ride(&mut app, 1)[0].0;
        let away = ride(&mut app, 300).last().unwrap().0;
        assert!(away.distance(stopped) > 4.0, "from {stopped} to {away}");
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
