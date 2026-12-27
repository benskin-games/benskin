//! Rides the bike against every edge of the ground, and along the line between two pieces of it,
//! without a window.

use std::{f32::consts::FRAC_PI_2, time::Duration};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls, Feel},
    ground::Shape,
    knock::Knocked,
    parts::Damage,
    play::groves::{GrassNearby, Trunks},
    street,
    weather::{Day, Wetness},
};
use benskin_sim::{
    clutter::clutter,
    power::high::HighVoltage,
    riding::Handling,
    turbo,
    weather::{Sky, Weather},
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

/// How far from the edge the bike starts, in metres: enough to reach its top speed.
const RUN_UP: f32 = 25.0;
/// How many frames the driver needs to lift a bike that fell.
const LIFTED: u32 = 256;
/// How far from a corner of the map the bike meets the edge, in metres: in the corner itself, the
/// other edge would stop it too.
const FROM_A_CORNER: f32 = 6.0;

fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    // The trees of the edge would stop most bikes before the bank does.
    app.add_systems(FixedUpdate, |mut commands: Commands, trunks: Query<Entity, Added<Trunks>>| {
        trunks.iter().for_each(|it| {
            commands.entity(it).insert(ColliderDisabled);
        });
    });
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// Puts the bike at `x`, `z`, turned to the left by `turn`, and rides at full throttle.
fn start(app: &mut App, x: f32, z: f32, turn: f32) {
    let height = app.world().resource::<Shape>().0.height(x, z) + bike::SIZE.y / 2.0 + 0.05;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(Entity, &mut Transform, &mut Damage), With<Bike>>();
    let Ok((entity, mut bike, mut damage)) = bikes.single_mut(world) else {
        unreachable!("there is one bike")
    };
    // The hits of the last ride broke parts, and a broken bike is slower.
    *damage = Damage::default();
    *bike = Transform::from_xyz(x, height, z).with_rotation(Quat::from_rotation_y(turn));
    // The bike may still lie on its side.
    world.entity_mut(entity).remove::<Knocked>();
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
}

/// The longest side of the map that is tried at one place only, in metres.
const LONGEST_SIDE: f32 = 400.0;

/// A place with a free way to an edge of the map, and the turn that faces the edge.
type Way = (Vec2, f32);

/// A way to each side of the border of the map, at this angle to the one or the other hand, and how
/// many of these sides one cannot ride to. Nothing stands on the way. A side that lies in the sea or
/// across a river does not count.
fn ways(slant: f32) -> (Vec<Way>, usize) {
    let map = street::map();
    let (buildings, objects) = (map.buildings(), map.objects());
    let (vehicles, kept) = (map.vehicles(), clutter(&map));
    let pylons = HighVoltage::of(&map).pylons;
    let (mut ways, mut missing) = (Vec::new(), 0);
    // A town can be one large square, so a long side counts as many.
    let sides = map.outline().into_iter().flat_map(|(from, to)| {
        let (from, to) = (Vec2::from(from), Vec2::from(to));
        let parts = (from.distance(to) / LONGEST_SIDE).ceil().max(1.0) as u8;
        let at = move |part: u8| from.lerp(to, f32::from(part) / f32::from(parts));
        (0..parts).map(move |part| (at(part), at(part + 1)))
    });
    for (from, to) in sides {
        let side = (to - from).normalize().perp();
        let middle = from.midpoint(to);
        let inside =
            if map.has_ground(middle.x + side.x, middle.y + side.y) { side } else { -side };
        let hands = [slant, -slant].map(|slant| inside + slant * inside.perp());
        let edge = |step: u8| from.lerp(to, f32::from(step) / 20.0);
        let is_dry = |&(way, step): &(Vec2, u8)| {
            (0..=20u8).all(|part| {
                let at = edge(step) + way * RUN_UP * f32::from(part) / 20.0;
                !map.waters.is_near(at.x, at.y, 1.5)
            })
        };
        let steps = hands.into_iter().flat_map(|way| (2..18).map(move |step| (way, step)));
        let dry: Vec<(Vec2, u8)> = steps.filter(is_dry).collect();
        if dry.is_empty() {
            continue;
        }
        let free = dry.into_iter().find_map(|(way, step)| {
            let edge = edge(step);
            let to_a_corner = edge.distance(from).min(edge.distance(to));
            let is_free = to_a_corner >= FROM_A_CORNER
                && (0..=20u8).all(|step| {
                    let at = edge + way * RUN_UP * f32::from(step) / 20.0;
                    let on_the_map = step == 0 || map.has_ground(at.x, at.y);
                    on_the_map
                        && buildings.iter().all(|it| it.area.distance(at.x, at.y) > 1.5)
                        && kept.iter().all(|it| it.area.distance(at.x, at.y) > 1.5)
                        && vehicles.iter().all(|it| it.area.distance(at.x, at.y) > 1.5)
                        && objects.iter().all(|it| at.distance(it.at.into()) > 1.5)
                        && pylons.iter().all(|it| it.area().distance(at.x, at.y) > 1.5)
                });
            is_free.then_some((edge + way * RUN_UP, f32::atan2(way.x, way.y)))
        });
        missing += usize::from(free.is_none());
        ways.extend(free);
    }
    (ways, missing)
}

/// Gives a bike that is turned like this its speed at once.
fn push(app: &mut App, turn: f32, speed: f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut LinearVelocity, With<Bike>>();
    let Ok(mut velocity) = bikes.single_mut(world) else { unreachable!("there is one bike") };
    velocity.0 = Quat::from_rotation_y(turn) * Vec3::NEG_Z * speed;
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

fn never_leaves_the_ground(slant: f32, speed: f32) {
    let map = street::map();
    let (ways, missing) = ways(slant);
    assert!(missing <= 1 && ways.len() > 8, "only {} ways, {missing} are missing", ways.len());
    let mut app = new_app();
    // High grass along the edge would slow the bike down, and the edge must hold it at top speed.
    app.world_mut().remove_resource::<GrassNearby>();
    for (from, turn) in ways {
        start(&mut app, from.x, from.y, turn);
        if speed > 0.0 {
            push(&mut app, turn, speed);
        }
        let places = ride(&mut app, 300);
        let fastest = places.iter().map(|(_, speed)| *speed).fold(0.0, f32::max);
        assert!(
            fastest > (0.95 * speed).max(12.0),
            "the bike only reached {fastest} m/s from {from}"
        );
        for (at, _) in places {
            let inside = map.has_ground(at.x, at.z);
            assert!(inside && at.y > -0.1, "the bike left the ground at {at}, from {from}");
        }
    }
}

#[test]
fn a_bike_at_top_speed_never_leaves_the_ground_at_an_edge() {
    never_leaves_the_ground(0.0, 0.0);
}

#[test]
fn the_fastest_ride_never_leaves_the_ground_at_an_edge() {
    never_leaves_the_ground(0.0, turbo::TOP_SPEED);
}

#[test]
fn the_fastest_ride_never_leaves_the_ground_when_it_meets_an_edge_at_an_angle() {
    never_leaves_the_ground(0.5, turbo::TOP_SPEED);
}

#[test]
fn a_bike_at_top_speed_never_leaves_the_ground_when_it_meets_an_edge_at_an_angle() {
    never_leaves_the_ground(0.5, 0.0);
}

/// On wet ground a bike needs longer to stop and to start again.
fn can_ride_away(slant: f32, weather: Weather) {
    let mut app = new_app();
    app.insert_resource(Day::under(Sky::always(weather)));
    let is_wet = weather == Weather::Rain;
    app.insert_resource(Wetness(if is_wet { 1.0 } else { 0.0 }));
    let (comes, goes) = if is_wet { (450, 450) } else { (250, 300) };
    for (from, turn) in ways(slant).0 {
        start(&mut app, from.x, from.y, turn);
        // The driver first lifts a bike that fell.
        ride(&mut app, comes + LIFTED);
        // Back, then away while turning.
        app.insert_resource(Controls { throttle: -1.0, steer: 0.5 });
        let stopped = ride(&mut app, 1)[0].0;
        // It rides in a circle, so the last place may be close to the first.
        let away =
            ride(&mut app, goes).iter().map(|(at, _)| at.distance(stopped)).fold(0.0, f32::max);
        assert!(away > 4.0, "it only came {away} m away from {stopped}");
    }
}

#[test]
fn a_bike_stopped_by_an_edge_can_ride_away() {
    can_ride_away(0.0, Weather::Dry);
}

#[test]
fn a_bike_stopped_by_an_edge_at_an_angle_can_ride_away() {
    can_ride_away(0.5, Weather::Dry);
}

#[test]
fn a_bike_stopped_by_an_edge_can_ride_away_in_the_rain() {
    can_ride_away(0.0, Weather::Rain);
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
