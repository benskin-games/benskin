//! Rides the bike among other moto-taxis without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls, Motorbike, Wobbling},
    client::Client,
    ground::Shape,
    hazard::{pothole, puddle},
    riders::{Far, OtherRider, RidersPlugin, Touched, Traffic, from_the_front},
};
use benskin_sim::{comfort::Mood, contact::Wobble, relief::Relief, riding::TOP_SPEED};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEP: Duration = Duration::from_micros(15_625);
const STEPS_PER_SECOND: u32 = 64;
const NO_TRAFFIC: Traffic = Traffic { seed: 0, from_the_front: 0 };

fn new_app(traffic: Traffic, shape: Shape) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidersPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .insert_resource(shape)
        .insert_resource(traffic)
        .init_resource::<Touches>()
        .add_systems(Update, remember_touches);
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// A street with nobody but the riders of the test.
fn quiet_street() -> App {
    new_app(NO_TRAFFIC, Shape(Relief::flat()))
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

/// Every rider: where they are, and whether they are far from the player.
fn riders(app: &mut App) -> Vec<(Vec3, bool)> {
    let world = app.world_mut();
    let mut riders = world.query_filtered::<(&Transform, Has<Far>), With<OtherRider>>();
    riders.iter(world).map(|(place, far)| (place.translation, far)).collect()
}

fn run(app: &mut App, seconds: u32) {
    (0..seconds * STEPS_PER_SECOND).for_each(|_| app.update());
}

#[test]
fn riders_come_from_the_front_and_pass_a_player_who_waits() {
    let mut app = new_app(Traffic::default(), Shape::default());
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

/// Rides down the whole street. A careful player slows down, reads the arm of the rider who comes
/// towards them, and goes to the other side. A careless one goes straight on. `None` when the player
/// never arrives.
fn ride_down_the_street(seed: u64, careful: bool) -> Option<App> {
    let mut app = new_app(Traffic { seed, ..Traffic::default() }, Shape::default());
    let bike = player(&mut app);
    for _ in 0..120 * STEPS_PER_SECOND {
        let place = *app.world().get::<Transform>(bike)?;
        if place.translation.z < -285.0 {
            return Some(app);
        }
        let controls = if careful { careful_controls(&mut app, place) } else { STRAIGHT_ON };
        app.insert_resource(controls);
        app.update();
    }
    None
}

const STRAIGHT_ON: Controls = Controls { throttle: 1.0, steer: 0.0 };

fn careful_controls(app: &mut App, place: Transform) -> Controls {
    let at = place.translation;
    let world = app.world_mut();
    let mut riders = world.query::<(&Transform, &OtherRider)>();
    let coming = riders
        .iter(world)
        .map(|(other, rider)| (other.translation, rider.signals().arm_out))
        .filter(|(other, _)| (-1.0..35.0).contains(&(at.z - other.z)))
        .max_by(|one, other| one.0.z.total_cmp(&other.0.z));
    // The right of someone who faces the player is on the player's left.
    let line = match coming {
        Some((other, Some(benskin_sim::traffic::Side::Left))) => other.x - 2.0,
        Some((other, _)) => other.x + 2.0,
        None => 1.5,
    };
    let lean = place.forward().x;
    let wanted = ((line.clamp(-3.5, 3.5) - at.x) * 0.8).clamp(-0.5, 0.5);
    Controls {
        throttle: if coming.is_some() { 0.25 } else { 0.5 },
        steer: ((lean - wanted) * 4.0).clamp(-1.0, 1.0),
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
