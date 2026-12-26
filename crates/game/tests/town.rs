//! Rides through the first neighbourhood and out of it without a window.

use std::{collections::BTreeMap, time::Duration};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    client::Client,
    ground::{Ground, Shape, Streamed},
    lamps::StreetLamp,
    parts::{Damage, Obstructs},
    quality::QualityChoice,
    street,
    town::{Beside, Built, Parked},
};
use benskin_sim::{
    crash::Obstacle,
    map::{BuildingKind, Life},
    quality::{Platform, Quality},
    scrapyards,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn place(app: &mut App) -> Transform {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
    bikes.single(world).copied().unwrap_or_default()
}

fn put(app: &mut App, x: f32, z: f32, turn: f32) {
    let y = app.world().resource::<Shape>().0.height(x, z) + bike::SIZE.y / 2.0 + 0.05;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    for mut bike in bikes.iter_mut(world) {
        *bike = Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(turn));
    }
}

/// These tests are about the map: a bent wheel would pull this simple driver into a house.
fn repair(app: &mut App) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Damage, With<Bike>>();
    for mut damage in bikes.iter_mut(world) {
        *damage = Damage::default();
    }
}

/// Rides to each place after the other, and looks at the world at every step.
fn ride_to(app: &mut App, stops: &[(f32, f32)], mut look: impl FnMut(&mut App, Vec3)) -> bool {
    for &stop in stops {
        let stop = Vec2::from(stop);
        let mut arrived = false;
        for _ in 0..8_000 {
            let bike = place(app);
            let way = stop - bike.translation.xz();
            if way.length() < 5.0 {
                arrived = true;
                break;
            }
            let turn = -bike.forward().xz().angle_to(way);
            let throttle = if turn.abs() > 0.5 { 0.3 } else { 1.0 };
            app.insert_resource(Controls { throttle, steer: (2.0 * turn).clamp(-1.0, 1.0) });
            repair(app);
            app.update();
            let at = place(app).translation;
            look(app, at);
        }
        if !arrived {
            return false;
        }
    }
    true
}

/// Whether the bike has ground under it at every step, and never far above or under it.
fn stays_on_the_ground(app: &App, at: Vec3) {
    let above = at.y - bike::SIZE.y / 2.0 - app.world().resource::<Shape>().0.height(at.x, at.z);
    assert!((-0.2..1.0).contains(&above), "the bike is {above} m above the ground at {at}");
}

#[test]
fn the_driver_leaves_the_neighbourhood_reaches_the_end_of_the_road_and_comes_back() {
    let mut app = new_app();
    let stops = [(1.0, -300.0), (0.0, -840.0), (2.0, -820.0), (0.0, -500.0), (0.0, -10.0)];
    assert!(ride_to(&mut app, &stops, |app, at| stays_on_the_ground(app, at)));
}

#[test]
fn two_ways_lead_from_the_market_street_to_the_crossroads() {
    for stops in [
        vec![(0.0, 90.0), (0.0, -150.0)],
        vec![
            // The goods of the traders leave little room to turn.
            (0.0, 86.0),
            (-14.0, 90.0),
            (-60.0, 90.0),
            (-120.0, 88.0),
            // The lane bends.
            (-136.0, 38.0),
            (-112.0, -30.0),
            (-130.0, -92.0),
            (-120.0, -148.0),
            (0.0, -150.0),
        ],
        vec![
            (0.0, 86.0),
            (14.0, 90.0),
            (60.0, 90.0),
            (120.0, 88.0),
            (120.0, -148.0),
            (0.0, -150.0),
        ],
    ] {
        let mut app = new_app();
        assert!(ride_to(&mut app, &stops, |app, at| stays_on_the_ground(app, at)), "{stops:?}");
    }
}

#[test]
fn a_bike_rides_through_a_scrapyard_from_lane_to_lane() {
    for yard in scrapyards::yards(&street::map().places) {
        let mut app = new_app();
        let [start, inside, gap, end] = yard.way();
        let ahead = Vec2::from(inside) - Vec2::from(start);
        put(&mut app, start.0, start.1, f32::atan2(-ahead.x, -ahead.y));
        app.update();
        // The gate has 5.4 m between its feet, and the gap 6.3 m.
        assert!(
            ride_to(&mut app, &[inside, gap, end], |app, at| stays_on_the_ground(app, at)),
            "stuck at {}",
            place(&mut app).translation
        );
    }
}

fn streamed(app: &mut App) -> BTreeMap<String, usize> {
    let world = app.world_mut();
    let mut counts = BTreeMap::new();
    for name in world.query_filtered::<&Name, With<Streamed>>().iter(world) {
        *counts.entry(name.to_string()).or_default() += 1;
    }
    counts
}

#[test]
fn only_what_is_around_the_driver_exists_and_nothing_is_left_behind() {
    let mut app = new_app();
    let mut stay = |x: f32, z: f32| {
        put(&mut app, x, z, 0.0);
        // Eight things appear in each step, and some 1,500 stand around the middle of the town.
        for _ in 0..500 {
            app.update();
        }
        (streamed(&mut app), app.world().entities().count_spawned())
    };
    // Little stands along the road to the other towns.
    // What exists at the start depends on where the bike started: some of it only goes away at a
    // greater distance than it appears.
    stay(1_100.0, -1_010.0);
    let ((home, all), (away, _)) = (stay(0.0, 0.0), stay(1_100.0, -1_010.0));
    let whole = benskin::ground::stretches(&street::map());
    let whole: usize = whole.iter().map(|stretch| stretch.pieces.len()).sum();
    assert!(home["Ground"] < whole / 2, "{} pieces of {whole}", home["Ground"]);
    assert!(away["Ground"] <= 15, "{away:?}");
    assert!(away.get("Building").copied().unwrap_or_default() < home["Building"] / 4, "{away:?}");
    assert_eq!(stay(0.0, 0.0), (home, all));
}

#[test]
fn the_ground_is_there_before_the_bike_and_before_the_other_riders_need_it() {
    let mut app = new_app();
    let road = street::map().ground;
    ride_to(&mut app, &[(0.0, -300.0), (0.0, -700.0)], |app, at| {
        let world = app.world_mut();
        let pieces: Vec<_> =
            world.query::<&Ground>().iter(world).map(|ground| ground.0.area()).collect();
        for ahead in [0.0, 40.0, 85.0] {
            let z = at.z - ahead;
            let there = pieces.iter().any(|area| area.contains(0.0, z));
            assert!(there || !road.iter().any(|area| area.contains(0.0, z)), "no ground at {z}");
        }
    });
}

/// How much a client is shaken on a street: the sum of what they feel over one second and more.
fn shaking(z: f32) -> f32 {
    let mut app = new_app();
    put(&mut app, 112.0, z, std::f32::consts::FRAC_PI_2);
    app.insert_resource(Controls { throttle: 0.7, steer: 0.0 });
    let (mut shaken, mut last) = (0.0, None);
    for step in 0..500 {
        app.update();
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
        let Ok((at, velocity)) = bikes.single(world) else { return shaken };
        // Between the two crossings.
        if at.translation.x < 14.0 {
            break;
        }
        if step > 60 {
            shaken += last.map_or(0.0, |last: f32| (velocity.y - last).abs());
        }
        last = Some(velocity.y);
    }
    shaken
}

#[test]
fn the_rider_feels_the_difference_between_the_good_street_and_the_bad_one() {
    let map = street::map();
    let street = |life| map.streets.iter().find(|street| street.life == life).map(|it| it.from.1);
    let (good, bad) = (street(Life::Axis).unwrap(), street(Life::Trade).unwrap());
    let (good, bad) = (shaking(good), shaking(bad));
    println!("shaken by {good} on the good street, by {bad} on the bad one");
    assert!(bad > 2.0 * good, "{good} on the good street, {bad} on the bad one");
}

#[test]
fn a_careful_ride_on_the_good_road_out_keeps_the_client() {
    let mut app = new_app();
    put(&mut app, 0.0, -330.0, 0.0);
    app.insert_resource(Controls { throttle: 0.6, steer: 0.0 });
    for _ in 0..1_500 {
        app.update();
    }
    assert!(place(&mut app).translation.z < -450.0);
    let world = app.world_mut();
    assert_eq!(world.query::<&Client>().iter(world).count(), 1);
}

#[test]
fn the_crossroads_have_their_landmarks_and_lamps_and_the_traders_street_is_dark() {
    let mut app = new_app();
    let world = app.world_mut();
    let kinds: Vec<_> = world.query::<&Built>().iter(world).map(|built| built.0).collect();
    for kind in [BuildingKind::Shop, BuildingKind::Bank, BuildingKind::TallBuilding] {
        assert!(kinds.contains(&kind), "no {kind:?}");
    }
    let mut lamps = world.query_filtered::<&Transform, With<StreetLamp>>();
    let near = |x: f32, z: f32| {
        let at = Vec3::new(x, 0.0, z);
        lamps.iter(world).filter(|lamp| lamp.translation.distance(at) < 15.0).count()
    };
    let mut near = near;
    assert!(near(0.0, -150.0) > 0);
    assert_eq!(near(-120.0, 90.0), 0);
}

/// Without that, a bike that hits a parked car breaks as if it had hit a wall.
#[test]
fn a_parked_vehicle_gives_way_like_a_vehicle() {
    let mut app = new_app();
    let world = app.world_mut();
    let mut vehicles = world.query_filtered::<Option<&Obstructs>, With<Parked>>();
    let found: Vec<_> = vehicles.iter(world).collect();
    assert!(!found.is_empty(), "no vehicle near the start");
    assert!(found.iter().all(|it| *it == Some(&Obstructs(Obstacle::Vehicle))), "{found:?}");
}

/// What a light level does not show must not stop a bike either.
#[test]
fn only_a_level_that_can_pay_for_them_has_clutter_beside_the_houses() {
    let mut app = new_app();
    let mut count = |tier| {
        app.insert_resource(QualityChoice { tier, platform: Platform::Phone });
        // Only a few things appear in one step.
        (0..60).for_each(|_| app.update());
        app.world_mut().query::<&Beside>().iter(app.world()).count()
    };
    assert_eq!(count(Quality::Low), 0);
    assert!(count(Quality::Medium) > 3);
    assert_eq!(count(Quality::Low), 0);
}
