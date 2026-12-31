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
    clutter::Clutter,
    crash::Obstacle,
    map::{BuildingKind, Life},
    quality::{Platform, Quality},
    riding::TOWN_THROTTLE,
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

/// Rides to each place after the other at the pace of a town, and looks at the world at every step.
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
            let throttle = if turn.abs() > 0.5 { 0.3 } else { TOWN_THROTTLE };
            app.insert_resource(Controls { throttle, steer: (2.0 * turn).clamp(-1.0, 1.0) });
            repair(app);
            app.update();
            let at = place(app).translation;
            look(app, at);
        }
        if !arrived {
            println!("the bike stops at {} on its way to {stop}", place(app).translation);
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

/// Along the good road that leaves the centre in the north.
const ROAD_OUT: [(f32, f32); 8] = [
    (1.0, -340.0),
    (4.8, -409.3),
    (17.4, -480.3),
    (45.0, -580.0),
    (60.2, -659.6),
    (62.0, -700.0),
    (43.9, -800.1),
    (36.0, -830.0),
];

const MAIN_STREET_ENDS: f32 = -330.0;

#[test]
fn the_driver_leaves_the_neighbourhood_reaches_the_end_of_the_road_and_comes_back() {
    let mut app = new_app();
    let back = ROAD_OUT.iter().rev().copied().chain([(0.0, -10.0)]);
    let stops: Vec<_> = ROAD_OUT.into_iter().chain([(43.0, -800.0)]).chain(back.skip(2)).collect();
    assert!(ride_to(&mut app, &stops, |app, at| stays_on_the_ground(app, at)));
}

#[test]
fn two_ways_lead_from_the_market_street_to_the_crossroads() {
    for stops in [
        vec![(0.0, 90.0), (0.0, -150.0)],
        vec![
            (0.0, 34.0),
            (-30.7, 31.2),
            (-87.0, 28.7),
            (-93.9, -48.7),
            (-97.9, -105.9),
            (-131.5, -97.4),
            (-170.0, -90.8),
            (-151.7, -12.8),
            (-199.5, -7.8),
            // A wire hangs low over the lane. The side of its pole is free.
            (-196.5, -28.0),
            (-196.5, -46.0),
            (-199.0, -61.7),
            (-205.0, -96.6),
            (-217.7, -140.3),
            (-226.9, -180.0),
            (-200.0, -180.0),
            (-128.3, -173.2),
            (0.0, -150.0),
        ],
        vec![
            (0.0, -2.0),
            (89.9, -1.3),
            (94.5, -46.1),
            (89.7, -69.5),
            (134.7, -71.3),
            (130.0, -128.0),
            (73.8, -136.3),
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
    // Where the middle of the road is, this far north.
    let middle = |z: f32| {
        let bend = ROAD_OUT.windows(2).find(|ends| (ends[1].1..=ends[0].1).contains(&z));
        bend.map_or(0.0, |ends| {
            let ((from_x, from), (to_x, to)) = (ends[0], ends[1]);
            from_x + (to_x - from_x) * (from - z) / (from - to)
        })
    };
    ride_to(&mut app, &ROAD_OUT[..6], |app, at| {
        let world = app.world_mut();
        let pieces: Vec<_> =
            world.query::<&Ground>().iter(world).map(|ground| ground.0.area()).collect();
        // The other riders keep to the main street.
        let far = if at.z - 85.0 > MAIN_STREET_ENDS { 85.0 } else { 30.0 };
        for ahead in [0.0, 30.0, far] {
            let z = at.z - ahead;
            let x = middle(z);
            let there = pieces.iter().any(|area| area.contains(x, z));
            assert!(there || !road.iter().any(|area| area.contains(x, z)), "no ground at {z}");
        }
    });
}

/// How much a client is shaken on a straight street: the sum of what they feel over 60 m.
fn shaking(from: Vec2, to: Vec2) -> f32 {
    let mut app = new_app();
    let way = (to - from).normalize();
    // The corner behind it belongs to another street.
    let start = from + way * 6.0;
    put(&mut app, start.x, start.y, f32::atan2(-way.x, -way.y));
    app.insert_resource(Controls { throttle: 0.7, steer: 0.0 });
    let (mut shaken, mut last) = (0.0, None);
    for step in 0..800 {
        app.update();
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
        let Ok((at, velocity)) = bikes.single(world) else { return shaken };
        if (at.translation.xz() - start).dot(way) > 60.0 {
            return shaken;
        }
        if step > 60 {
            shaken += last.map_or(0.0, |last: f32| (velocity.y - last).abs());
        }
        last = Some(velocity.y);
    }
    unreachable!("something stands in the way from {from} to {to}")
}

#[test]
fn the_rider_feels_the_difference_between_the_good_street_and_the_bad_one() {
    let map = street::map();
    let good = (Vec2::new(0.0, -150.0), Vec2::new(-128.3, -173.2));
    let bad = (Vec2::new(193.6, -1026.2), Vec2::new(168.9, -949.2));
    for ((from, to), life) in [(good, Life::Axis), (bad, Life::Trade)] {
        let is_there = map.streets.iter().any(|it| {
            it.life == life && [it.from, it.to].into_iter().any(|end| Vec2::from(end) == from)
        });
        assert!(is_there, "no street of {life:?} from {from} to {to}");
    }
    let (good, bad) = (shaking(good.0, good.1), shaking(bad.0, bad.1));
    println!("shaken by {good} on the good street, by {bad} on the bad one");
    assert!(bad > 2.0 * good, "{good} on the good street, {bad} on the bad one");
}

#[test]
fn a_careful_ride_on_the_good_road_out_keeps_the_client() {
    let mut app = new_app();
    // The road goes 10 m to the east over these 120 m.
    put(&mut app, 0.0, -330.0, -f32::atan2(10.0, 120.0));
    app.insert_resource(Controls { throttle: 0.6, steer: 0.0 });
    for _ in 0..1_500 {
        app.update();
        if place(&mut app).translation.z < -455.0 {
            break;
        }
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
        let mut beside = app.world_mut().query::<&Beside>();
        // The player pays at the water of a washer, so that is there on every level.
        beside.iter(app.world()).filter(|it| it.0 != Clutter::Wash).count()
    };
    assert_eq!(count(Quality::Low), 0);
    assert!(count(Quality::Medium) > 3);
    assert_eq!(count(Quality::Low), 0);
}
