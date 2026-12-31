//! Rides the bike past people and animals who cross, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel},
    client::Client,
    crossing::{Crosser, Crossing, CrossingPlugin, Crossings, Scared, add_party},
    floored::Floored,
    ground::Shape,
    knock::Knocked,
    noise::Clash,
    parts::Damage,
    riders::{OtherRider, RidersPlugin, Traffic, from_the_front},
};
use benskin_sim::{
    comfort::Mood,
    crossing::{Kind, Who},
    relief::Relief,
    riding::Handling,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEPS_PER_SECOND: u32 = 64;
/// Where the party of a test crosses: before the first bump, which also shakes the client.
const HERE: f32 = -45.0;

/// Every hit that made a noise.
#[derive(Resource, Default)]
struct Thuds(Vec<Clash>);

fn remember_thuds(mut thuds: ResMut<Thuds>, mut clashes: MessageReader<Clash>) {
    thuds.0.extend(clashes.read());
}

#[derive(Resource, Default)]
struct Scares(Vec<f32>);

fn remember_scares(mut scares: ResMut<Scares>, mut scared: MessageReader<Scared>) {
    scares.0.extend(scared.read().map(|scared| scared.speed));
}

fn new_app(crossings: Crossings) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, CrossingPlugin))
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(crossings)
        .init_resource::<Scares>()
        .init_resource::<Thuds>()
        .add_systems(Update, (remember_scares, remember_thuds));
    app
}

fn start(app: &mut App) {
    app.finish();
    app.cleanup();
    app.update();
}

/// A street where one party crosses.
fn street_with(kind: Kind, seed: u64, z: f32) -> App {
    let mut app = new_app(Crossings::EMPTY);
    start(&mut app);
    add(&mut app, kind, seed, z);
    app
}

fn add(app: &mut App, kind: Kind, seed: u64, z: f32) {
    let shape = app.world().resource::<Shape>().clone();
    add_party(&mut app.world_mut().commands(), &shape, kind, seed, z);
    app.world_mut().flush();
}

fn run(app: &mut App, seconds: u32) {
    (0..seconds * STEPS_PER_SECOND).for_each(|_| app.update());
}

fn bike(app: &mut App) -> Vec3 {
    let world = app.world_mut();
    let place = world.query_filtered::<&Transform, With<Bike>>().single(world);
    place.map_or(Vec3::NAN, |place| place.translation)
}

fn mood(app: &mut App) -> Option<Mood> {
    let world = app.world_mut();
    world.query::<&Client>().single(world).ok().map(Client::mood)
}

/// How many parts of the bike are broken.
fn broken(app: &mut App) -> usize {
    let world = app.world_mut();
    let damage = world.query_filtered::<&Damage, With<Bike>>().single(world);
    damage.map_or(0, |it| it.0.parts().count())
}

/// Whether the bike lies on its side.
fn lies(app: &mut App) -> bool {
    let world = app.world_mut();
    world.query_filtered::<(), (With<Bike>, With<Knocked>)>().iter(world).next().is_some()
}

fn crossers(app: &mut App) -> Vec<(Who, Vec3)> {
    let world = app.world_mut();
    let mut crossers = world.query::<(Entity, &Crosser, &Transform)>();
    let mut crossers: Vec<_> = crossers.iter(world).collect();
    crossers.sort_by_key(|(entity, ..)| *entity);
    crossers.into_iter().map(|(_, crosser, place)| (crosser.who, place.translation)).collect()
}

/// Rides straight at pupils who cross at `z` until one is hit, and returns the mood of the client then.
fn mood_after_a_scare(throttle: f32, z: f32) -> Option<Mood> {
    (0..8).find_map(|seed| {
        let mut app = street_with(Kind::Pupils, seed, z);
        app.insert_resource(Controls { throttle, steer: 0.0 });
        while bike(&mut app).z > z - 3.0 {
            app.update();
            if !app.world().resource::<Scares>().0.is_empty() {
                return mood(&mut app);
            }
        }
        None
    })
}

#[test]
fn a_hit_at_full_speed_costs_the_client_and_a_part() {
    let mut app = street_with(Kind::Walker, SELLER, HERE);
    assert_eq!(broken(&mut app), 0);
    assert!(ride_into_a_walker(&mut app, 13.0).unwrap().0);
    assert_eq!(mood(&mut app), None, "the client stays after the fall");
    assert!(broken(&mut app) > 0, "nothing breaks");
}

/// At 20 km/h the bike loses speed, but nobody falls off it.
#[test]
fn a_softer_hit_slows_the_bike_and_leaves_it_upright() {
    let mut app = street_with(Kind::Walker, SELLER, HERE);
    let (falls, _, lost) = ride_into_a_walker(&mut app, 5.0).unwrap();
    assert!(falls, "the seller stays on his feet");
    assert!((1.0..5.0).contains(&lost), "it loses {lost} m/s");
    assert!(!lies(&mut app), "the bike falls");
}

#[test]
fn a_hit_by_a_slow_bike_leaves_the_client_calm() {
    assert_eq!(mood_after_a_scare(0.3, -32.0), Some(Mood::Calm));
}

/// A player who only holds the throttle is stopped, and rides on once the herd has passed.
#[test]
fn a_herd_stops_a_bike_until_it_has_passed() {
    let mut app = street_with(Kind::Herd, 2, HERE);
    while !crossers(&mut app).iter().any(|(who, at)| *who == Who::Zebu && at.x.abs() < 0.8) {
        app.update();
    }
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    let mut steps = 0;
    while bike(&mut app).z > HERE - 5.0 {
        app.update();
        steps += 1;
        let bike = bike(&mut app);
        assert!(steps < 40 * STEPS_PER_SECOND, "still behind the herd, at {bike}");
        for (who, zebu) in crossers(&mut app) {
            let inside = (bike.x - zebu.x).abs() < 1.15 && (bike.z - zebu.z).abs() < 0.65;
            assert!(who != Who::Zebu || !inside, "the bike at {bike} is in the zebu at {zebu}");
        }
    }
    assert!(steps > 6 * STEPS_PER_SECOND, "the herd never stopped the bike");
}

#[test]
fn nobody_far_from_the_player_moves() {
    let mut app = new_app(Crossings::default());
    start(&mut app);
    let far = |app: &mut App| -> Vec<_> {
        crossers(app).into_iter().filter(|(_, at)| at.z.abs() > 110.0).collect()
    };
    let before = far(&mut app);
    run(&mut app, 10);
    assert!(before.len() > 10);
    assert_eq!(far(&mut app), before);
}

#[test]
fn the_street_has_parties_of_every_kind() {
    let mut app = new_app(Crossings::default());
    start(&mut app);
    let world = app.world_mut();
    let kinds: Vec<_> = world.query::<&Crossing>().iter(world).map(Crossing::kind).collect();
    for kind in Kind::ALL {
        let count = kinds.iter().filter(|&&it| it == kind).count();
        assert!((1..=2).contains(&count), "{count} parties of {kind:?}");
    }
    // A party that finds no room between the crossroads stays at home.
    assert!(kinds.len() + 1 >= 2 * Kind::ALL.len(), "{} parties", kinds.len());
}

#[test]
fn everyone_who_crosses_stands_on_the_ground() {
    let mut app = new_app(Crossings::default());
    app.insert_resource(Shape::default());
    start(&mut app);
    run(&mut app, 12);
    let shape = app.world().resource::<Shape>().clone();
    for (who, at) in crossers(&mut app) {
        let above = at.y - who.size()[1] / 2.0 - shape.0.height(at.x, at.z);
        assert!(above.abs() < 0.03, "{who:?} at {at} is {above} m above the ground");
    }
}

/// The player waits beside the road, near enough for everyone to act.
#[test]
fn another_rider_waits_for_a_herd_and_a_handcart_then_goes_on() {
    for kind in [Kind::Herd, Kind::Handcart] {
        let mut app = new_app(Crossings::EMPTY);
        app.add_plugins(RidersPlugin).insert_resource(Traffic::EMPTY);
        start(&mut app);
        let world = app.world_mut();
        let mut player = world.query_filtered::<&mut Transform, With<Bike>>();
        if let Ok(mut player) = player.single_mut(world) {
            player.translation.x = -14.0;
        }
        add(&mut app, kind, 2, HERE);
        while !crossers(&mut app).iter().any(|(_, at)| at.x.abs() < 3.0) {
            app.update();
        }
        let shape = app.world().resource::<Shape>().clone();
        let rider = app.world_mut().spawn(from_the_front(&shape, 1, 0, HERE - 40.0)).id();
        let mut slowest = f32::MAX;
        for _ in 0..40 * STEPS_PER_SECOND {
            app.update();
            let place = app.world().get::<Transform>(rider).map(|place| place.translation);
            let place = place.unwrap_or(Vec3::NAN);
            if place.z > HERE + 5.0 {
                break;
            }
            let speed = app.world().get::<LinearVelocity>(rider).map_or(0.0, |it| it.length());
            slowest = slowest.min(speed);
            for (who, at) in crossers(&mut app).into_iter().filter(|(who, _)| who.is_solid()) {
                let [length, _, width] = who.size();
                let touches = (place.x - at.x).abs() < length / 2.0 + 0.3
                    && (place.z - at.z).abs() < width / 2.0 + 0.95;
                assert!(!touches, "the rider at {place} touches {who:?} at {at}");
            }
        }
        let world = app.world_mut();
        let end = world.query_filtered::<&Transform, With<OtherRider>>().single(world);
        let end = end.map_or(Vec3::NAN, |end| end.translation);
        assert!(end.z > HERE, "still behind {kind:?}, at {end}");
        assert!(slowest < 1.0, "the rider never waited for {kind:?}: {slowest} m/s");
    }
}

/// Lets a walker step on the road, and puts the bike 5 m before them, at this speed. The number of the
/// walker is `seed % 7`. Returns whether they fell, the slowest the bike went, and the most speed it lost at
/// once, or nothing when nobody steps on the road.
fn ride_into_a_walker(app: &mut App, speed: f32) -> Option<(bool, f32, f32)> {
    let on_the_road = |app: &mut App| {
        let world = app.world_mut();
        let mut walkers = world.query_filtered::<&Transform, With<Crosser>>();
        let place = walkers.iter(world).next().map(|it| it.translation);
        place.filter(|it| it.x.abs() < 1.0)
    };
    let walker = (0..60 * STEPS_PER_SECOND).find_map(|_| {
        app.update();
        on_the_road(app)
    })?;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    let (mut place, mut velocity) = bikes.single_mut(world).ok()?;
    place.translation = Vec3::new(walker.x, 0.55, walker.z + 5.0);
    velocity.0 = Vec3::ZERO;
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    let (mut falls, mut slowest, mut lost) = (false, f32::MAX, 0.0_f32);
    let mut before = speed;
    // A client who is pulled away at once gets off.
    for step in 1..=speed as u8 {
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&mut LinearVelocity, With<Bike>>();
        bikes.single_mut(world).ok()?.0 = Vec3::NEG_Z * f32::from(step);
        app.update();
    }
    for _ in 0..STEPS_PER_SECOND {
        app.update();
        let world = app.world_mut();
        falls |= world.query::<&Floored>().iter(world).next().is_some();
        let mut bikes = world.query_filtered::<&LinearVelocity, With<Bike>>();
        let now = bikes.single(world).ok()?.length();
        (slowest, lost, before) = (slowest.min(now), lost.max(before - now), now);
    }
    Some((falls, slowest, lost))
}

/// Another seed gives another look: this one is a seller.
const SELLER: u64 = 1;
const MOTHER: u64 = 7;

#[test]
fn a_fast_bike_knocks_a_seller_over_who_gets_up_again() {
    let mut app = street_with(Kind::Walker, SELLER, HERE);
    // Nobody steps on the road far from the player.
    let (falls, slowest, _) = ride_into_a_walker(&mut app, 13.0).unwrap();
    assert!(falls, "the seller stays on his feet");
    assert!(slowest < 6.0, "the bike rides on as if nothing happened: {slowest} m/s");
    let thuds = &app.world().resource::<Thuds>().0;
    assert_eq!(thuds.len(), 1, "{thuds:?}");
    assert!(thuds[0].crash().loudness() > 90.0, "nobody hears it: {thuds:?}");
    // A party that the player leaves behind stands still.
    app.insert_resource(Controls { throttle: 0.0, steer: 0.0 });
    run(&mut app, 4);
    let lie = |app: &mut App| {
        let world = app.world_mut();
        world.query_filtered::<(), (With<Floored>, With<Crosser>)>().iter(world).count()
    };
    assert_eq!(lie(&mut app), 1, "he jumps up at once");
    run(&mut app, 9);
    assert_eq!(lie(&mut app), 0, "he never gets up");
}

#[test]
fn a_fast_bike_knocks_a_mother_with_her_baby_over_too() {
    let mut app = street_with(Kind::Walker, MOTHER, HERE);
    assert!(ride_into_a_walker(&mut app, 13.0).unwrap().0);
}
