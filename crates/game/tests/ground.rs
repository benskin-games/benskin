//! Rides the bike on the uneven ground without a window.

use std::{sync::LazyLock, time::Duration};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    bumps::Bump,
    client::{Client, Passenger},
    ground::{Shape, Town},
    hazard::{GOAT_SIZE, Goat, Pothole, Puddle, pothole},
    parts::Damage,
    rides::{GoesTo, Patience},
    street,
};
use benskin_sim::{
    comfort::{Comfort, Mood},
    map::{BumpKind, SpeedBump},
    relief::{Hole, Relief, Surface},
    riding::TOWN_THROTTLE,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

/// A speed change that the client minds, in metres per second.
const FELT: f32 = 1.2;
const CAREFUL: f32 = 0.3;
const END_OF_THE_STREET: f32 = -290.0;

fn new_app(shape: Shape) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(shape);
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn put_bike_at(app: &mut App, x: f32, z: f32) {
    let y = app.world().resource::<Shape>().0.height(x, z) + 0.6;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    for mut bike in bikes.iter_mut(world) {
        bike.translation = Vec3::new(x, y, z);
    }
}

/// What happened on a straight ride.
struct Ride {
    end: Vec3,
    /// `None` once the client got off.
    mood: Option<Mood>,
    /// Each speed change that the client minds.
    jolts: Vec<f32>,
    /// Lowest and highest place of the bottom of the bike above the ground, once it has landed.
    lowest: f32,
    highest: f32,
    /// Furthest pitch down and up, in radians.
    nose_down: f32,
    nose_up: f32,
    /// How far the bike leaned to a side at most, in radians.
    lean: f32,
    /// How far the bike turned away from the street at most, in radians.
    turn: f32,
}

impl Ride {
    /// How much the client minds this ride: a mood changes with this sum.
    fn shaking(&self) -> f32 {
        self.jolts.iter().map(|jolt| (jolt - FELT).powi(2)).sum()
    }
}

fn ride(app: &mut App, throttle: f32, until: f32) -> Ride {
    app.insert_resource(Controls { throttle, steer: 0.0 });
    let mut ride = Ride {
        end: Vec3::ZERO,
        mood: None,
        jolts: Vec::new(),
        lowest: f32::MAX,
        highest: f32::MIN,
        nose_down: 0.0,
        nose_up: 0.0,
        lean: 0.0,
        turn: 0.0,
    };
    let mut last = Vec3::ZERO;
    for _ in 0..6_000 {
        app.update();
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<(&Transform, &LinearVelocity), With<Bike>>();
        let Ok((bike, &LinearVelocity(velocity))) = bikes.single(world) else { break };
        let bike = *bike;
        let jolt = velocity.distance(last);
        last = velocity;
        if jolt > FELT {
            ride.jolts.push(jolt);
        }

        ride.end = bike.translation;
        let ground = world.resource::<Shape>().0.height(ride.end.x, ride.end.z);
        let above = ride.end.y - bike::SIZE.y / 2.0 - ground;
        ride.lowest = ride.lowest.min(above);
        ride.highest = ride.highest.max(above);
        let (turn, pitch, lean) = bike.rotation.to_euler(EulerRot::YXZ);
        ride.nose_down = ride.nose_down.min(pitch);
        ride.nose_up = ride.nose_up.max(pitch);
        ride.lean = ride.lean.max(lean.abs());
        ride.turn = ride.turn.max(turn.abs());
        if ride.end.z < until {
            break;
        }
    }
    let world = app.world_mut();
    ride.mood = world.query::<&Client>().single(world).ok().map(Client::mood);
    ride
}

/// The whole street with everything on it, down the middle. The client goes to its end.
fn ride_the_whole_street(throttle: f32) -> Ride {
    let mut app = new_app(Shape::default());
    let world = app.world_mut();
    let mut clients = world.query_filtered::<(Entity, &Passenger), With<Client>>();
    let Ok((client, &who)) = clients.single(world) else { unreachable!("no client") };
    let to = GoesTo(Vec2::new(0.0, END_OF_THE_STREET));
    world.entity_mut(client).insert((to, Patience::new(who, END_OF_THE_STREET.abs())));
    ride(&mut app, throttle, END_OF_THE_STREET)
}

static CAREFUL_RIDE: LazyLock<Ride> = LazyLock::new(|| ride_the_whole_street(CAREFUL));
/// At 50 km/h over every hole. Faster, a hole bends the front wheel, and the bike pulls to a side.
static CARELESS_RIDE: LazyLock<Ride> = LazyLock::new(|| ride_the_whole_street(TOWN_THROTTLE));

#[test]
fn a_careful_ride_down_the_street_keeps_the_client_calm() {
    let ride = &*CAREFUL_RIDE;
    assert!(ride.end.z < END_OF_THE_STREET, "the bike only reached {}", ride.end);
    assert_eq!(ride.mood, Some(Mood::Calm), "jolts: {:?}", ride.jolts);
}

#[test]
fn a_fast_ride_down_the_street_loses_the_client() {
    let ride = &*CARELESS_RIDE;
    assert!(ride.end.z < END_OF_THE_STREET, "the bike only reached {}", ride.end);
    assert_eq!(ride.mood, None);
}

/// A ride over one speed bump on level ground.
fn ride_over_a_bump(kind: BumpKind, throttle: f32) -> Ride {
    let mut app = App::new();
    let mut map = street::map();
    map.bumps = vec![SpeedBump { kind, ..SpeedBump::built(-60.0) }];
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Town(map))
        .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let mut others =
        world.query_filtered::<Entity, Or<(With<Pothole>, With<Puddle>, With<Goat>)>>();
    for other in others.iter(world).collect::<Vec<_>>() {
        world.despawn(other);
    }
    ride(&mut app, throttle, -75.0)
}

#[test]
fn both_kinds_of_speed_bump_shake_a_fast_bike_and_spare_a_slow_one() {
    for kind in [BumpKind::Built, BumpKind::Laid] {
        let (slow, fast) = (ride_over_a_bump(kind, CAREFUL), ride_over_a_bump(kind, 1.0));
        println!("{kind:?}: slow {:?}, fast {:?}, {} m high", slow.jolts, fast.jolts, fast.highest);
        assert!(slow.end.z < -75.0 && fast.end.z < -75.0, "{kind:?} stops the bike");
        assert_eq!(slow.mood, Some(Mood::Calm), "{kind:?}: {:?}", slow.jolts);
        assert!(fast.shaking() > 1.0 && fast.shaking() > 4.0 * slow.shaking(), "{kind:?}");
    }
}

/// How many riders go down the street to measure the ground, each from a start of their own.
const RIDERS: u8 = 8;

/// Without this test, the bumps and potholes could hide a ground that nobody feels.
///
/// The bike jumps over the small waves of the ground, and a start a little further on changes where it
/// lands. So the test takes the average of several rides.
#[test]
fn the_shape_of_the_ground_alone_shakes_the_client_at_full_throttle() {
    let shaking = (0..RIDERS).map(|rider| {
        let mut app = new_app(Shape(Relief::uneven(street::SEED, Vec::new())));
        let world = app.world_mut();
        let mut others = world
            .query_filtered::<Entity, Or<(With<Bump>, With<Pothole>, With<Puddle>, With<Goat>)>>();
        for other in others.iter(world).collect::<Vec<_>>() {
            world.despawn(other);
        }
        // A hard landing may bend the wheel by chance, and the bike then leaves the street.
        app.add_systems(Update, |mut bike: Single<&mut Damage, With<Bike>>| {
            **bike = Damage::default()
        });
        put_bike_at(&mut app, 0.0, -0.1 * f32::from(rider));
        let ride = ride(&mut app, 1.0, END_OF_THE_STREET);
        assert!(ride.end.z < END_OF_THE_STREET, "the bike only reached {}", ride.end);
        ride.shaking()
    });
    let shaking: Vec<f32> = shaking.collect();
    let average = shaking.iter().sum::<f32>() / f32::from(RIDERS);
    println!("a ride shakes the client by {average} on average: {shaking:?}");
    let mut client = Comfort::default();
    client.jolt(FELT + average.sqrt());
    assert_ne!(client.mood(), Mood::Calm, "{average} on average: {shaking:?}");
}

#[test]
fn the_bike_never_sinks_into_the_ground() {
    for ride in [&*CAREFUL_RIDE, &*CARELESS_RIDE] {
        assert!(ride.lowest > -0.05, "the bike went {} m under the ground", -ride.lowest);
    }
}

#[test]
fn a_careful_bike_stays_on_the_ground() {
    let highest = CAREFUL_RIDE.highest;
    assert!(highest < 0.2, "the bike flew {highest} m above the ground");
}

#[test]
fn the_bike_never_leans_to_a_side() {
    for ride in [&*CAREFUL_RIDE, &*CARELESS_RIDE] {
        assert!(ride.lean < 0.01, "the bike leaned by {} radians", ride.lean);
    }
}

#[test]
fn only_the_controls_turn_the_bike() {
    for ride in [&*CAREFUL_RIDE, &*CARELESS_RIDE] {
        assert!(ride.turn < 0.001, "the ground turned the bike by {} radians", ride.turn);
    }
}

#[test]
fn the_bike_pitches_down_into_a_dip_and_up_out_of_it() {
    let dip = Hole {
        x: 0.0,
        z: -15.0,
        half_width: 5.0,
        half_length: 5.0,
        depth: 0.5,
        holds_water: false,
    };
    let mut app = new_app(Shape(Relief::flat().with_holes(vec![dip])));
    // The steepest slope of this dip is 0.15.
    let into = ride(&mut app, CAREFUL, dip.z);
    assert!((-0.17..-0.1).contains(&into.nose_down), "nose down: {}", into.nose_down);
    assert!(into.nose_up < 0.02, "nose up on the way down: {}", into.nose_up);
    let out_of = ride(&mut app, CAREFUL, -25.0);
    assert!((0.1..0.17).contains(&out_of.nose_up), "nose up: {}", out_of.nose_up);
}

/// One pothole on level ground, with or without its hole.
fn ride_over_a_pothole(hole: Option<Hole>, throttle: f32) -> Ride {
    let mut app = new_app(Shape(Relief::flat().with_holes(hole.into_iter().collect())));
    app.world_mut().spawn(pothole(0.0, -30.0));
    // The next speed bump of the main street is at -46.
    ride(&mut app, throttle, -43.0)
}

#[test]
fn the_shape_of_a_pothole_does_not_shake_the_client_a_second_time() {
    for throttle in [CAREFUL, 0.5, 0.75, 1.0] {
        let kick_only = ride_over_a_pothole(None, throttle).shaking();
        let with_shape = ride_over_a_pothole(Some(street::hole(0.0, -30.0)), throttle).shaking();
        // The client complains at 5.
        assert!(
            with_shape < kick_only + 0.75,
            "at throttle {throttle}, the shape adds {}",
            with_shape - kick_only
        );
    }
}

#[test]
fn a_bike_that_falls_back_on_a_pothole_is_not_kicked_again() {
    let ride = ride_over_a_pothole(None, 0.6);
    assert_eq!(ride.jolts.len(), 2, "one kick and one landing: {:?}", ride.jolts);
}

#[test]
fn the_collider_follows_the_height_rule() {
    // Only the ground around the bike exists, so the bike goes along.
    for part in 0..5i16 {
        let mut app = new_app(Shape::default());
        put_bike_at(&mut app, 0.0, 240.0 - 120.0 * f32::from(part));
        for _ in 0..200 {
            app.update();
        }
        assert_the_collider_follows_the_height_rule(&mut app, 300 * part..300 * (part + 1));
    }
}

fn assert_the_collider_follows_the_height_rule(app: &mut App, steps: std::ops::Range<i16>) {
    let world = app.world_mut();
    let mut pieces =
        world.query_filtered::<(&Transform, &Collider), With<benskin::ground::Ground>>();
    let mut height = |x: f32, z: f32| {
        pieces.iter(world).find_map(|(piece, collider)| {
            let from = Vec3::new(x, 5.0, z);
            let hit =
                collider.cast_ray(piece.translation, piece.rotation, from, Vec3::NEG_Y, 9.0, true);
            hit.map(|(distance, _)| from.y - distance)
        })
    };
    let relief = &world.resource::<Shape>().0;
    for step in steps {
        // Steps that never repeat the same place in a cell.
        let (x, z) = (f32::from(step % 23) * 0.51 - 5.6, 299.9 - f32::from(step) * 0.399);
        let Some(height) = height(x, z) else { unreachable!("no ground at {x}, {z}") };
        let difference = height - relief.height(x, z);
        assert!(difference.abs() < 0.015, "{difference} m apart at {x}, {z}");
    }
}

type HoleInTheRoad = Or<(With<Puddle>, With<Pothole>)>;

#[test]
fn a_puddle_lies_in_a_dip_and_a_pothole_is_a_hole() {
    let mut app = new_app(Shape::default());
    let world = app.world_mut();
    let mut hazards =
        world.query_filtered::<(&Transform, Has<Puddle>, Has<ColliderDisabled>), HoleInTheRoad>();
    let relief = &world.resource::<Shape>().0;
    assert!(hazards.iter(world).count() > 0);
    for (hazard, is_puddle, is_empty) in hazards.iter(world) {
        let Vec3 { x, y, z } = hazard.translation;
        let (bottom, rim) = (relief.height(x, z), relief.rim(x, z));
        assert!(bottom < rim - 0.05, "no hole at {x}, {z}");
        assert_eq!(relief.surface(x, z), Surface::WetEarth);
        if is_puddle {
            assert!(
                (bottom < y || is_empty) && y < rim,
                "the water at {x}, {z} does not lie in the dip"
            );
        }
    }
}

#[test]
fn goats_walk_on_the_ground() {
    let mut app = new_app(Shape::default());
    for _ in 0..200 {
        app.update();
    }
    let world = app.world_mut();
    let mut goats = world.query_filtered::<&Transform, With<Goat>>();
    let relief = &world.resource::<Shape>().0;
    assert!(goats.iter(world).count() > 0);
    for goat in goats.iter(world) {
        let Vec3 { x, y, z } = goat.translation;
        let above = y - GOAT_SIZE.y / 2.0 - relief.height(x, z);
        assert!(above.abs() < 0.01, "a goat at {x}, {z} is {above} m above the ground");
    }
}
