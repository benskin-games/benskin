//! Rides past dogs, goats and hens with a temper, without a window.

use std::time::Duration;

use avian3d::prelude::Position;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel, Wobbling},
    busy::{Busy, Paid},
    chase::{Beasts, Bitten, ChasePlugin, Chased, Chaser, chaser},
    client::Client,
    crossing::{Crosser, CrossingPlugin, Crossings, add_party},
    ground::Shape,
    on_foot::{ChangeSeat, OnFoot, Steps},
    parts::Damage,
    purse::Purse,
};
use benskin_sim::{
    chase::{Beast, Home, Nature, Phase},
    comfort::Mood,
    crossing,
    on_foot::Push,
    relief::Relief,
    riding::Handling,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEPS_PER_SECOND: u32 = 64;
/// Where the animal of a test lives: before the first bump of the street.
const HERE: f32 = -20.0;

#[derive(Resource, Default)]
struct Seen {
    chased: Vec<Chased>,
    bitten: Vec<Bitten>,
}

fn remember(
    mut seen: ResMut<Seen>,
    mut chased: MessageReader<Chased>,
    mut bitten: MessageReader<Bitten>,
) {
    seen.chased.extend(chased.read());
    seen.bitten.extend(bitten.read());
}

fn new_app(beasts: Beasts, crossings: Crossings) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .add_plugins((CrossingPlugin, ChasePlugin))
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(beasts)
        .insert_resource(crossings)
        .init_resource::<Seen>()
        .add_systems(Update, remember);
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// A street with one animal beside the road.
fn street_with(beast: Beast) -> App {
    let mut app = new_app(Beasts::EMPTY, Crossings::EMPTY);
    let shape = app.world().resource::<Shape>().clone();
    let home = Home { beast, at: (5.6, HERE), towards: (-1.0, 0.0), nature: Nature::Cross };
    app.world_mut().spawn(chaser(&shape, home, 1, &[]));
    app
}

fn run(app: &mut App, seconds: u32) {
    (0..seconds * STEPS_PER_SECOND).for_each(|_| app.update());
}

#[test]
fn a_slow_rider_is_bitten_wobbles_and_has_an_angry_client() {
    for beast in [Beast::Dog, Beast::Goat] {
        let mut app = street_with(beast);
        app.insert_resource(Controls { throttle: 0.35, steer: 0.0 });
        let mut wobbled = false;
        for _ in 0..12 * STEPS_PER_SECOND {
            app.update();
            let world = app.world_mut();
            wobbled |= world.query::<&Wobbling>().iter(world).any(|it| !it.0.is_over());
        }
        let bitten = &app.world().resource::<Seen>().bitten;
        assert_eq!(bitten.len(), 1, "{beast:?}: {bitten:?}");
        assert!(wobbled, "{beast:?}");
        let world = app.world_mut();
        let moods: Vec<_> = world.query::<&Client>().iter(world).map(Client::mood).collect();
        assert_eq!(moods, [Mood::Worried], "{beast:?}");
        let damage = world.query_filtered::<&Damage, With<Bike>>().single(world).copied();
        assert_eq!(damage.ok(), Some(Damage::default()), "{beast:?}");
    }
}

#[test]
fn a_fast_rider_is_chased_and_gets_away() {
    let mut app = street_with(Beast::Dog);
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    run(&mut app, 8);
    let seen = app.world().resource::<Seen>();
    assert_eq!((seen.chased.len(), seen.bitten.len()), (1, 0));
}

#[test]
fn an_animal_that_nobody_sees_is_back_home() {
    let mut app = street_with(Beast::Dog);
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    run(&mut app, 20);
    let world = app.world_mut();
    let mut dogs = world.query::<(&Chaser, &Transform, &Visibility)>();
    let (dog, place, look) = dogs.single(world).unwrap();
    assert!(matches!(dog.phase(), Phase::Rests(_)), "{:?}", dog.phase());
    assert!(place.translation.xz().distance(Vec2::new(5.6, HERE)) < 0.01, "{place:?}");
    assert_eq!(*look, Visibility::Hidden);
}

/// The hen stands where the walker waits.
#[test]
fn a_hen_makes_someone_run_across_the_road() {
    let crossing_time = |has_hen: bool| {
        let mut app = new_app(Beasts::EMPTY, Crossings::EMPTY);
        let shape = app.world().resource::<Shape>().clone();
        let mut commands = app.world_mut().commands();
        add_party(&mut commands, &shape, crossing::Kind::Walker, 3, HERE);
        app.world_mut().flush();
        app.update();
        let x = |app: &mut App| {
            let world = app.world_mut();
            let place = world.query_filtered::<&Transform, With<Crosser>>().single(world);
            place.map_or(f32::NAN, |place| place.translation.x)
        };
        let from = x(&mut app);
        if has_hen {
            let home = Home {
                beast: Beast::Hen,
                at: (from, HERE + 1.0),
                towards: (0.0, -1.0),
                nature: Nature::Cross,
            };
            app.world_mut().spawn(chaser(&shape, home, 1, &[]));
        }
        let steps = (0..30 * STEPS_PER_SECOND)
            .take_while(|_| {
                app.update();
                x(&mut app) * from.signum() > -4.0
            })
            .count();
        (steps, app.world().resource::<Seen>().bitten.len())
    };
    let ((calm, _), (chased, bites)) = (crossing_time(false), crossing_time(true));
    assert!(chased * 10 < calm * 8, "{chased} steps against {calm}");
    assert!((1..=3).contains(&bites), "{bites}");
}

/// The driver, beside his bike if he got off, and this animal one metre in front of him.
fn driver_and(beast: Beast, gets_off: bool) -> App {
    let mut app = new_app(Beasts::EMPTY, Crossings::EMPTY);
    run(&mut app, 1);
    if gets_off {
        app.world_mut().write_message(ChangeSeat);
        run(&mut app, 2);
        assert!(driver(&mut app).is_some());
    }
    let at = driver(&mut app).unwrap_or_else(|| place_of::<Bike>(&mut app).unwrap_or_default());
    put(&mut app, beast, at - Vec3::Z);
    app
}

fn put(app: &mut App, beast: Beast, at: Vec3) {
    put_with(app, beast, Nature::Cross, at);
}

fn put_with(app: &mut App, beast: Beast, nature: Nature, at: Vec3) {
    let shape = app.world().resource::<Shape>().clone();
    let home = Home { beast, at: (at.x, at.z), towards: (0.0, 1.0), nature };
    app.world_mut().spawn(chaser(&shape, home, 1, &[]));
}

fn place_of<Who: Component>(app: &mut App) -> Option<Vec3> {
    let world = app.world_mut();
    let mut places = world.query_filtered::<&Transform, With<Who>>();
    places.single(world).ok().map(|place| place.translation)
}

fn driver(app: &mut App) -> Option<Vec3> {
    place_of::<OnFoot>(app)
}

fn bites(app: &App) -> usize {
    app.world().resource::<Seen>().bitten.len()
}

#[test]
fn cross_animals_attack_the_driver_off_his_bike_and_take_no_money() {
    for (beast, gets_off, attacks) in [
        (Beast::Hen, true, true),
        (Beast::Hen, false, false),
        (Beast::Dog, true, true),
        (Beast::Goat, true, true),
    ] {
        let mut app = driver_and(beast, gets_off);
        let cash = app.world().resource::<Purse>().wallet().cash;
        run(&mut app, 5);
        assert_eq!(bites(&app) > 0, attacks, "{beast:?}, off the bike: {gets_off}");
        assert_eq!(app.world().resource::<Purse>().wallet().cash, cash);
        let world = app.world_mut();
        let moods: Vec<_> = world.query::<&Client>().iter(world).map(Client::mood).collect();
        assert_eq!(moods, [Mood::Calm], "{beast:?}: the client on the seat minds nothing");
    }
}

#[test]
fn a_driver_who_runs_gets_away_from_a_hen() {
    let mut app = driver_and(Beast::Hen, true);
    // The hen is in front of him, so he runs the other way.
    app.insert_resource(Steps(Push { right: 0.0, ahead: -1.0 }));
    run(&mut app, 6);
    let seen = app.world().resource::<Seen>();
    assert_eq!((seen.chased.len(), seen.bitten.len()), (1, 0));
}

#[test]
fn a_hen_waits_until_the_driver_has_paid() {
    let mut app = driver_and(Beast::Hen, true);
    app.world_mut().write_message(Paid);
    app.update();
    let is_busy = |app: &mut App| place_of::<Busy>(app).is_some();
    assert!(is_busy(&mut app));
    while is_busy(&mut app) {
        assert_eq!(bites(&app), 0);
        app.update();
    }
    run(&mut app, 5);
    assert!(bites(&app) > 0);
}

#[test]
fn a_hen_far_from_the_parked_bike_still_sees_the_driver() {
    let mut app = driver_and(Beast::Dog, true);
    let far = driver(&mut app).unwrap_or_default() - Vec3::Z * 150.0;
    let world = app.world_mut();
    let mut places = world.query_filtered::<&mut Position, With<OnFoot>>();
    places.iter_mut(world).for_each(|mut place| place.0 = far);
    put(&mut app, Beast::Hen, far - Vec3::Z);
    run(&mut app, 5);
    assert!(bites(&app) > 0);
}

/// The animal of this nature, once it has lived for five seconds with the driver on foot beside it.
fn meets_the_driver(nature: Nature) -> (App, f32) {
    let mut app = new_app(Beasts::EMPTY, Crossings::EMPTY);
    run(&mut app, 1);
    app.world_mut().write_message(ChangeSeat);
    run(&mut app, 2);
    let him = driver(&mut app).unwrap_or_default();
    put_with(&mut app, Beast::Dog, nature, him - Vec3::Z * 2.5);
    run(&mut app, 5);
    assert_eq!(app.world().resource::<Seen>().chased, [], "{nature:?}");
    let far = place_of::<Chaser>(&mut app).unwrap_or_default().distance(him);
    (app, far)
}

#[test]
fn a_shy_dog_keeps_away_from_the_driver_and_one_with_an_owner_stays() {
    assert!(meets_the_driver(Nature::Shy).1 > 7.0);
    let (_, far) = meets_the_driver(Nature::Owned);
    assert!((2.4..2.8).contains(&far), "{far}");
}

#[test]
fn a_friendly_dog_walks_with_the_driver() {
    let (mut app, _) = meets_the_driver(Nature::Friendly);
    let from = driver(&mut app).unwrap_or_default();
    app.insert_resource(Steps(Push { right: 0.0, ahead: -0.5 }));
    run(&mut app, 8);
    let him = driver(&mut app).unwrap_or_default();
    let dog = place_of::<Chaser>(&mut app).unwrap_or_default();
    assert!(him.distance(from) > 5.0, "{him} from {from}");
    assert!(dog.distance(him) < 3.0, "{dog} and {him}");
    let world = app.world_mut();
    assert!(world.query::<&Chaser>().iter(world).all(Chaser::is_friend));
}

#[test]
fn the_game_starts_with_dogs_goats_and_hens() {
    let mut app = new_app(Beasts::default(), Crossings::default());
    let world = app.world_mut();
    let there: Vec<_> = world.query::<&Chaser>().iter(world).map(Chaser::beast).collect();
    for beast in Beast::ALL {
        assert!(there.contains(&beast), "no {beast:?} in {there:?}");
    }
}
