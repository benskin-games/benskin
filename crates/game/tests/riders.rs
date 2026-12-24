//! Rides the bike among other moto-taxis without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls, Feel, Motorbike, Wobbling},
    client::Client,
    ground::Shape,
    hazard::{pothole, puddle},
    riders::{
        Far, OtherRider, RidersPlugin, RidersRoad, Touched, Traffic, Waving, from_the_front,
        the_same_way,
    },
};
use benskin_sim::{
    comfort::Mood,
    contact::Wobble,
    relief::Relief,
    riding::{Handling, TOP_SPEED},
    traffic::{Manner, Side},
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEP: Duration = Duration::from_micros(15_625);
const STEPS_PER_SECOND: u32 = 64;
const ONLY_FROM_THE_FRONT: Traffic = Traffic { seed: 88, from_the_front: 4, ..Traffic::EMPTY };

/// The riders stay on the street of the neighbourhood, as if the road out was closed.
fn new_app(traffic: Traffic, shape: Shape) -> App {
    app_on(RidersRoad::STREET, traffic, shape)
}

fn app_on(road: RidersRoad, traffic: Traffic, shape: Shape) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidersPlugin))
        // These tests count on the quick start and turns of the other riders.
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .insert_resource(shape)
        .insert_resource(traffic)
        .insert_resource(road)
        .init_resource::<Touches>()
        .add_systems(Update, remember_touches);
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// A street with nobody but the riders of the test.
fn quiet_street() -> App {
    new_app(Traffic::EMPTY, Shape(Relief::flat()))
}

#[derive(Resource, Default)]
struct Touches(Vec<Touched>);

fn remember_touches(mut touches: ResMut<Touches>, mut touched: MessageReader<Touched>) {
    touches.0.extend(touched.read());
}

fn touches_of_the_player(app: &App) -> usize {
    app.world().resource::<Touches>().0.iter().filter(|touch| touch.player).count()
}

fn add_rider(app: &mut App, seed: u64, z: f32) -> Entity {
    let shape = app.world().resource::<Shape>().clone();
    app.world_mut().spawn(from_the_front(&shape, seed, 0, z)).id()
}

fn player(app: &mut App) -> Entity {
    let world = app.world_mut();
    world.query_filtered::<Entity, With<Bike>>().single(world).unwrap_or(Entity::PLACEHOLDER)
}

fn place_of(app: &App, bike: Entity) -> Vec3 {
    app.world().get::<Transform>(bike).map_or(Vec3::NAN, |place| place.translation)
}

fn put(app: &mut App, bike: Entity, x: f32) {
    if let Some(mut place) = app.world_mut().get_mut::<Transform>(bike) {
        place.translation.x = x;
    }
}

fn put_at(app: &mut App, bike: Entity, place: Vec3) {
    if let Some(mut bike) = app.world_mut().get_mut::<Transform>(bike) {
        bike.translation = place;
    }
}

/// Every rider, always in the same order: where they are, and whether they are far from the player.
fn riders(app: &mut App) -> Vec<(Vec3, bool)> {
    let world = app.world_mut();
    let mut riders = world.query_filtered::<(Entity, &Transform, Has<Far>), With<OtherRider>>();
    let mut riders: Vec<_> = riders.iter(world).collect();
    riders.sort_by_key(|(entity, ..)| *entity);
    riders.into_iter().map(|(_, place, far)| (place.translation, far)).collect()
}

fn run(app: &mut App, seconds: u32) {
    (0..seconds * STEPS_PER_SECOND).for_each(|_| app.update());
}

#[test]
fn riders_come_from_the_front_and_pass_a_player_who_waits() {
    let mut app = new_app(ONLY_FROM_THE_FRONT, Shape::default());
    let bike = player(&mut app);
    put(&mut app, bike, -3.5);
    assert!(riders(&mut app).iter().all(|(place, _)| place.z < -20.0));
    run(&mut app, 25);
    assert!(riders(&mut app).iter().any(|(place, _)| place.z > 20.0));
}

#[test]
fn the_same_seed_gives_the_same_traffic() {
    let after = |seed| {
        let mut app = new_app(Traffic { seed, ..Traffic::default() }, Shape::default());
        run(&mut app, 12);
        riders(&mut app)
    };
    assert_eq!(after(7), after(7));
    assert_ne!(after(7), after(8));
}

#[test]
fn a_rider_far_away_moves_without_physics() {
    let mut app = quiet_street();
    let rider = add_rider(&mut app, 1, -200.0);
    run(&mut app, 1);
    assert!(app.world().get::<RigidBodyDisabled>(rider).is_some());
    assert!(app.world().get::<ColliderDisabled>(rider).is_some());
    let before = place_of(&app, rider);
    run(&mut app, 2);
    let moved = place_of(&app, rider).z - before.z;
    assert!((moved - 2.0 * 0.65 * TOP_SPEED).abs() < 0.5, "{moved} m");
}

#[test]
fn a_rider_gets_physics_near_the_player_and_keeps_their_speed() {
    let mut app = quiet_street();
    let bike = player(&mut app);
    put(&mut app, bike, -8.0);
    let rider = add_rider(&mut app, 1, -90.0);
    let mut last = place_of(&app, rider);
    let mut had_physics = false;
    for _ in 0..12 * STEPS_PER_SECOND {
        app.update();
        let place = place_of(&app, rider);
        assert!((place.z - last.z) < 0.2 && place.z >= last.z, "from {last} to {place}");
        assert!((place.y - last.y).abs() < 0.1, "from {last} to {place}");
        had_physics |= app.world().get::<Far>(rider).is_none();
        last = place;
    }
    assert!(had_physics);
    assert!(last.z > 0.0, "the rider only reached {last}");
}

#[test]
fn a_rider_starts_again_at_the_other_end_out_of_sight() {
    let mut app = quiet_street();
    let rider = add_rider(&mut app, 1, 280.0);
    run(&mut app, 3);
    let place = place_of(&app, rider);
    assert!(place.z < -250.0, "{place}");
}

#[test]
fn nobody_sees_a_rider_wait_at_the_end_of_the_street() {
    let mut app = quiet_street();
    let bike = player(&mut app);
    app.world_mut().get_mut::<Transform>(bike).unwrap().translation.z = -200.0;
    let rider = add_rider(&mut app, 1, 280.0);
    run(&mut app, 3);
    assert!(place_of(&app, rider).z > 280.0);
    assert_eq!(app.world().get::<Visibility>(rider), Some(&Visibility::Hidden));
}

#[test]
fn a_rider_never_falls_off_the_end_of_the_street_next_to_the_player() {
    let mut app = quiet_street();
    let bike = player(&mut app);
    let near_the_end = Vec3::new(-8.0, 0.6, 270.0);
    if let Some(mut place) = app.world_mut().get_mut::<Transform>(bike) {
        place.translation = near_the_end;
    }
    let rider = add_rider(&mut app, 1, 250.0);
    run(&mut app, 7);
    let place = place_of(&app, rider);
    assert!(place.z < -200.0, "{place}");
}

#[test]
fn a_rider_who_leaves_the_player_behind_keeps_their_line_and_holds_the_bike_steady() {
    let mut app = quiet_street();
    let rider = add_rider(&mut app, 1, 60.0);
    run(&mut app, 1);
    let aside = place_of(&app, rider).x + 1.5;
    put(&mut app, rider, aside);
    let bike = player(&mut app);
    if let Some(mut place) = app.world_mut().get_mut::<Transform>(bike) {
        place.translation.z = -60.0;
    }
    app.world_mut().get_mut::<Wobbling>(rider).unwrap().0 = Wobble::after_a_touch(10.0, true);
    run(&mut app, 1);
    assert!(app.world().get::<Far>(rider).is_some());
    let shift = (place_of(&app, rider).x - aside).abs();
    assert!(shift < 0.1, "the rider jumps {shift} m sideways");
    assert!(app.world().get::<Wobbling>(rider).unwrap().0.is_over());
}

#[test]
fn a_pothole_throws_another_rider_up_too() {
    let mut app = quiet_street();
    let bike = player(&mut app);
    put(&mut app, bike, -8.0);
    let rider = add_rider(&mut app, 1, -40.0);
    let x = place_of(&app, rider).x;
    app.world_mut().spawn(pothole(x, -36.0));
    let mut highest = 0.0f32;
    for _ in 0..2 * STEPS_PER_SECOND {
        app.update();
        highest = highest.max(place_of(&app, rider).y);
    }
    assert!(highest > bike::SIZE.y / 2.0 + 0.1, "{highest} m");
}

/// Rides at full throttle, and grazes a rider who comes from the front.
fn a_touch() -> App {
    let mut app = quiet_street();
    let rider = add_rider(&mut app, 1, -40.0);
    let bike = player(&mut app);
    let x = place_of(&app, rider).x;
    put(&mut app, bike, x + 0.58);
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    for _ in 0..4 * STEPS_PER_SECOND {
        app.update();
        if touches_of_the_player(&app) > 0 {
            break;
        }
        // The rider keeps to their line, whatever they decide.
        put(&mut app, rider, x);
    }
    assert_eq!(touches_of_the_player(&app), 1);
    app
}

#[test]
fn a_touch_makes_both_bikes_wobble() {
    let mut app = a_touch();
    let world = app.world_mut();
    let mut wobbling = world.query_filtered::<&Wobbling, With<Motorbike>>();
    assert_eq!(wobbling.iter(world).filter(|wobbling| !wobbling.0.is_over()).count(), 2);
}

#[test]
fn a_touch_shakes_the_client() {
    let mut app = a_touch();
    run(&mut app, 1);
    let world = app.world_mut();
    let moods: Vec<_> = world.query::<&Client>().iter(world).map(Client::mood).collect();
    assert_ne!(moods, [Mood::Calm]);
}

#[test]
fn a_touch_costs_speed() {
    let mut app = a_touch();
    let bike = player(&mut app);
    let speed = app.world().get::<LinearVelocity>(bike).unwrap().length();
    assert!(speed < TOP_SPEED - 3.0, "still {speed} m/s");
}

#[test]
fn a_bike_that_wobbles_does_not_go_straight() {
    let mut app = a_touch();
    let bike = player(&mut app);
    let mut furthest = 0.0f32;
    for _ in 0..STEPS_PER_SECOND {
        app.update();
        let turned = app.world().get::<Transform>(bike).unwrap().forward().x;
        furthest = furthest.max(turned.abs());
    }
    assert!((0.03..0.3).contains(&furthest), "{furthest}");
}

/// How far beside their line a rider passes a hazard, given by where it is, in metres.
fn aside_from<Hazard: Bundle>(hazard: impl Fn(f32, f32) -> Hazard) -> f32 {
    let mut app = quiet_street();
    let bike = player(&mut app);
    put(&mut app, bike, -8.0);
    let rider = add_rider(&mut app, 1, -60.0);
    let line = place_of(&app, rider).x;
    app.world_mut().spawn(hazard(line, -20.0));
    while place_of(&app, rider).z < -20.0 {
        app.update();
    }
    (place_of(&app, rider).x - line).abs()
}

#[test]
fn a_rider_avoids_a_pothole() {
    let aside = aside_from(pothole);
    assert!(aside > 0.6, "{aside} m beside the middle of the pothole");
}

#[test]
fn a_rider_avoids_the_edge_of_a_puddle_but_not_of_one_that_dried_out() {
    // In the middle of so wide a puddle, a rider does not bother to go around it.
    let aside = aside_from(|x, z| puddle(x + 1.0, z));
    assert!(aside > 0.6, "{aside} m beside their line");
    let aside = aside_from(|x, z| (puddle(x + 1.0, z), ColliderDisabled));
    assert!(aside < 0.1, "{aside} m to avoid a puddle that nobody sees");
}

#[test]
fn a_rider_goes_around_a_player_who_never_moves() {
    for seed in 0..12 {
        let mut app = quiet_street();
        let rider = add_rider(&mut app, seed, -40.0);
        let bike = player(&mut app);
        let x = place_of(&app, rider).x;
        put(&mut app, bike, x);
        let mut seconds = 0;
        while place_of(&app, rider).z < 5.0 {
            run(&mut app, 1);
            seconds += 1;
            assert!(seconds < 30, "seed {seed} is stuck at {}", place_of(&app, rider));
        }
        assert_eq!(touches_of_the_player(&app), 0, "seed {seed}");
    }
}

/// Rides down the whole street. A careful player slows down, reads the arms of the riders around
/// them, and looks for the line with the most room. A careless one goes straight on. `None` when
/// the player never arrives.
fn ride_down_the_street(seed: u64, careful: bool) -> Option<App> {
    let mut app = new_app(Traffic { seed, ..Traffic::default() }, Shape::default());
    let bike = player(&mut app);
    for _ in 0..150 * STEPS_PER_SECOND {
        let place = *app.world().get::<Transform>(bike)?;
        if place.translation.z < -285.0 {
            return Some(app);
        }
        let controls = if careful { careful_controls(&mut app, place) } else { straight_on(place) };
        app.insert_resource(controls);
        app.update();
    }
    None
}

const STRAIGHT_ON: Controls = Controls { throttle: 1.0, steer: 0.0 };

/// Full throttle down the middle of the street, whoever comes.
fn straight_on(place: Transform) -> Controls {
    Controls { throttle: 1.0, steer: towards_the_line(place, 0.0) }
}

/// The steering that brings the bike to the line `x` of the street.
fn towards_the_line(place: Transform, x: f32) -> f32 {
    let wanted = ((x - place.translation.x) * 0.8).clamp(-0.5, 0.5);
    ((place.forward().x - wanted) * 4.0).clamp(-1.0, 1.0)
}

fn careful_controls(app: &mut App, place: Transform) -> Controls {
    let at = place.translation;
    let world = app.world_mut();
    let mut riders = world.query::<(&Transform, &OtherRider)>();
    let around: Vec<(f32, f32)> = riders
        .iter(world)
        .map(|(other, rider)| {
            // An arm out to the right of someone who faces the player is on the player's left.
            let right = other.right().x;
            let aside = match rider.signals().arm_out {
                Some(Side::Right) => right,
                Some(Side::Left) => -right,
                None => 0.0,
            };
            (other.translation.x + aside, at.z - other.translation.z)
        })
        // The camera is 8 m behind the bike, so the player sees who is about to overtake.
        .filter(|(_, ahead)| (-7.0..35.0).contains(ahead))
        .collect();
    let crowded = |line: f32| -> f32 {
        let near = around.iter().filter(|(x, _)| (x - line).abs() < 1.9);
        let room: f32 = near.map(|(x, ahead)| (2.2 - (x - line).abs()) * (40.0 - ahead)).sum();
        // Never cross in front of someone who is already close.
        let between = |x: f32| (x - x.clamp(line.min(at.x), line.max(at.x))).abs() < 1.2;
        let crosses = around.iter().any(|&(x, ahead)| ahead < 14.0 && between(x));
        room + if crosses { 500.0 } else { 0.0 }
    };
    let line = (-8..=8i8)
        .map(|step| f32::from(step) * 0.4)
        .min_by(|&one, &other| {
            let cost = |line: f32| crowded(line) + 6.0 * (line - at.x).abs();
            cost(one).total_cmp(&cost(other))
        })
        .unwrap_or(at.x);
    let blocked =
        around.iter().any(|(x, ahead)| (x - at.x).abs() < 1.3 && (0.0..9.0).contains(ahead));
    Controls {
        throttle: match (blocked, around.is_empty()) {
            (true, _) => 0.12,
            (_, true) => 0.5,
            _ => 0.3,
        },
        steer: towards_the_line(place, line),
    }
}

#[test]
fn a_careful_player_crosses_the_whole_street_without_a_touch() {
    for seed in 0..4 {
        let app = ride_down_the_street(seed, true).unwrap();
        assert_eq!(touches_of_the_player(&app), 0, "seed {seed}");
    }
}

#[test]
fn a_careless_player_does_not() {
    let touched = (0..4)
        .filter(|&seed| touches_of_the_player(&ride_down_the_street(seed, false).unwrap()) > 0);
    assert!(touched.count() >= 2);
}

fn add_the_same_way(app: &mut App, manner: Manner, seed: u64, z: f32) -> Entity {
    let shape = app.world().resource::<Shape>().clone();
    app.world_mut().spawn(the_same_way(&shape, manner, seed, 0, z)).id()
}

#[test]
fn a_loaded_rider_goes_the_same_way_and_the_player_catches_up() {
    for manner in [Manner::ThreeClients, Manner::WithGoat, Manner::WithMattress] {
        let mut app = quiet_street();
        let rider = add_the_same_way(&mut app, manner, 1, -20.0);
        let bike = player(&mut app);
        put(&mut app, bike, -8.0);
        app.insert_resource(STRAIGHT_ON);
        run(&mut app, 7);
        assert!(place_of(&app, rider).z < -40.0, "{manner:?} is at {}", place_of(&app, rider));
        assert!(place_of(&app, bike).z < place_of(&app, rider).z, "{manner:?} is faster");
    }
}

#[test]
fn a_hurried_rider_turns_their_head_and_overtakes_a_slow_player_without_a_touch() {
    for seed in 0..6 {
        let mut app = quiet_street();
        let rider = add_the_same_way(&mut app, Manner::Hurried, seed, 45.0);
        let bike = player(&mut app);
        let x = place_of(&app, rider).x;
        put(&mut app, bike, x);
        app.insert_resource(Controls { throttle: 0.4, steer: 0.0 });
        let mut turned = false;
        for _ in 0..14 * STEPS_PER_SECOND {
            app.update();
            turned |= app.world().get::<OtherRider>(rider).unwrap().signals().head.is_some();
        }
        let (rider, bike) = (place_of(&app, rider), place_of(&app, bike));
        assert!(rider.z < bike.z - 5.0, "seed {seed}: still behind, {rider} and {bike}");
        assert!(turned, "seed {seed}: no clue");
        assert_eq!(touches_of_the_player(&app), 0, "seed {seed}");
    }
}

#[test]
fn loads_start_in_front_of_the_player_and_hurried_riders_behind() {
    let mut app = new_app(Traffic { from_the_front: 0, ..Traffic::default() }, Shape::default());
    let world = app.world_mut();
    let mut riders = world.query::<(&OtherRider, &Transform)>();
    let manners = |behind: bool| {
        let there = riders.iter(world).filter(|(_, place)| (place.translation.z > 0.0) == behind);
        there.map(|(rider, _)| rider.manner()).collect::<Vec<_>>()
    };
    let [ahead, behind] = [false, true].map(manners);
    assert_eq!(behind, [Manner::Hurried; 2]);
    assert_eq!(ahead.len(), 2);
    assert!(ahead.iter().all(|manner| manner.pace() < Manner::Ordinary.pace()), "{ahead:?}");
}

#[test]
fn a_mattress_touches_what_a_bare_bike_would_pass() {
    let touches = |manner| {
        let mut app = quiet_street();
        let rider = add_the_same_way(&mut app, manner, 1, 86.0);
        let bike = player(&mut app);
        let line = place_of(&app, rider).x;
        // There is no hazard at this end of the street.
        put_at(&mut app, bike, Vec3::new(line + 0.9, 0.6, 90.0));
        app.insert_resource(STRAIGHT_ON);
        for _ in 0..3 * STEPS_PER_SECOND {
            put(&mut app, rider, line);
            app.update();
        }
        touches_of_the_player(&app)
    };
    assert_eq!(touches(Manner::ThreeClients), 0);
    assert!(touches(Manner::WithMattress) > 0);
}

#[test]
fn a_rider_takes_a_client_who_waves_then_goes_on() {
    let mut app = new_app(Traffic { seed: 5, clients: 1, ..Traffic::EMPTY }, Shape(Relief::flat()));
    let world = app.world_mut();
    let waving = world.query_filtered::<(Entity, &Transform), With<Waving>>();
    let (client, z) =
        { waving }.single(world).map(|(it, place)| (it, place.translation.z)).unwrap();
    let bike = player(&mut app);
    put_at(&mut app, bike, Vec3::new(-12.0, 0.6, z));
    let rider = add_rider(&mut app, 1, z - 45.0);
    let (mut still, mut stopped_at) = (0, 0.0);
    for _ in 0..16 * STEPS_PER_SECOND {
        app.update();
        if app.world().get::<LinearVelocity>(rider).unwrap().length() < 0.2 {
            still += 1;
            stopped_at = place_of(&app, rider).z;
        }
    }
    let seconds = still as f32 / STEPS_PER_SECOND as f32;
    assert!((3.5..6.0).contains(&seconds), "still for {seconds} s");
    assert!((stopped_at - z).abs() < 8.0, "stopped at {stopped_at} for a client at {z}");
    assert!(place_of(&app, rider).z > z + 10.0, "the rider never leaves");
    assert!(!app.world().get::<Waving>(client).unwrap().waits());
}

#[test]
fn one_rider_takes_one_client() {
    let mut app = new_app(Traffic { seed: 5, clients: 2, ..Traffic::EMPTY }, Shape::default());
    let world = app.world_mut();
    let mut waving = world.query_filtered::<(Entity, &mut Transform), With<Waving>>();
    for ((_, mut client), z) in waving.iter_mut(world).zip([-150.0, -154.0]) {
        client.translation.z = z;
    }
    let clients: Vec<_> = waving.iter(world).map(|(client, _)| client).collect();
    let bike = player(&mut app);
    put_at(&mut app, bike, Vec3::new(-12.0, 0.8, -150.0));
    add_rider(&mut app, 1, -195.0);
    run(&mut app, 14);
    let waits = |client: &&Entity| app.world().get::<Waving>(**client).unwrap().waits();
    assert_eq!(clients.iter().filter(waits).count(), 1);
}

#[test]
fn someone_else_waits_somewhere_else_later() {
    let mut app = new_app(Traffic { seed: 5, clients: 1, ..Traffic::EMPTY }, Shape::default());
    let world = app.world_mut();
    let mut waving = world.query_filtered::<Entity, With<Waving>>();
    let client = waving.single(world).unwrap();
    let before = place_of(&app, client);
    let bike = player(&mut app);
    put_at(&mut app, bike, before.with_x(-12.0));
    add_rider(&mut app, 1, before.z - 45.0);
    run(&mut app, 45);
    assert!(app.world().get::<Waving>(client).unwrap().waits());
    assert!(place_of(&app, client).distance(before) > 1.0);
}

/// Eight riders, and people who wave, around a player who stands beside the road.
#[test]
fn a_crowded_street_never_stops_for_good() {
    for seed in 0..2 {
        let mut app = new_app(Traffic { seed, ..Traffic::default() }, Shape::default());
        let bike = player(&mut app);
        put_at(&mut app, bike, Vec3::new(-9.0, 0.8, -120.0));
        let mut places = vec![riders(&mut app)];
        assert_eq!(places[0].len(), 8);
        for _ in 0..90 {
            run(&mut app, 1);
            places.push(riders(&mut app));
        }
        // To move to and fro does not count.
        for (before, after) in places.iter().zip(&places[25..]) {
            for ((before, _), (after, _)) in before.iter().zip(after) {
                let waits_at_an_end = after.z.abs() > 285.0;
                let went_on = (after.z - before.z).abs() > 5.0;
                assert!(went_on || waits_at_an_end, "seed {seed}: stuck at {after}");
            }
        }
    }
}

#[test]
fn riders_stay_upright_on_the_road() {
    let mut app = new_app(Traffic::default(), Shape::default());
    for _ in 0..40 {
        run(&mut app, 1);
        let relief = app.world().resource::<Shape>().0.clone();
        for (place, _) in riders(&mut app) {
            let height = place.y - relief.height(place.x, place.z);
            assert!(place.x.abs() < 4.5, "off the road at {place}");
            assert!((0.2..1.5).contains(&height), "{height} m above the ground at {place}");
        }
    }
}

/// Puts the player on the road out of the neighbourhood, and lets a minute pass.
#[test]
fn the_riders_and_the_clients_follow_the_player_out_of_the_neighbourhood() {
    let mut app = app_on(RidersRoad::default(), Traffic::default(), Shape::default());
    let bike = player(&mut app);
    put(&mut app, bike, -560.0);
    for _ in 0..60 * STEPS_PER_SECOND {
        app.update();
    }
    let world = app.world_mut();
    let z = world.get::<Transform>(bike).map_or(0.0, |place| place.translation.z);
    let mut riders = world.query_filtered::<&Transform, With<OtherRider>>();
    let near = riders.iter(world).filter(|place| (place.translation.z - z).abs() < 300.0);
    assert_eq!(near.count(), 8);
    let mut clients = world.query::<(&Transform, &Waving)>();
    let waiting = clients.iter(world).filter(|(_, client)| client.waits());
    let near = waiting.filter(|(place, _)| (place.translation.z - z).abs() < 300.0);
    assert!(near.count() >= 1, "nobody waits on the road out");
}

/// Puts the player among the winding lanes, far from the main street.
#[test]
fn the_clients_follow_the_player_into_the_lanes_and_back() {
    let mut app = app_on(RidersRoad::default(), Traffic::default(), Shape::default());
    let bike = player(&mut app);
    let mut waiting_after_a_while = |x: f32| {
        if let Some(mut place) = app.world_mut().get_mut::<Transform>(bike) {
            place.translation = Vec3::new(x, 1.0, -10.0);
        }
        for _ in 0..30 * STEPS_PER_SECOND {
            app.update();
        }
        let world = app.world_mut();
        let mut clients = world.query::<(&Transform, &Waving)>();
        let waiting = clients.iter(world).filter(|(_, client)| client.waits());
        waiting.map(|(place, _)| place.translation).collect::<Vec<_>>()
    };
    let lane = Vec3::new(-306.0, 1.0, -10.0);
    let waiting = waiting_after_a_while(lane.x);
    assert_eq!(waiting.len(), 2);
    assert!(waiting.iter().all(|at| at.distance(lane) < 160.0), "{waiting:?}");
    let waiting = waiting_after_a_while(0.0);
    assert!(waiting.iter().any(|at| at.x.abs() < 6.0), "{waiting:?}");
}
