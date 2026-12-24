//! Rides past dogs, goats and hens with a temper, without a window.

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel, Wobbling},
    chase::{Beasts, Bitten, ChasePlugin, Chased, Chaser, chaser},
    client::Client,
    crossing::{Crosser, CrossingPlugin, Crossings, add_party},
    ground::Shape,
    parts::Damage,
};
use benskin_sim::{
    chase::{Beast, Home, Phase},
    comfort::Mood,
    crossing,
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
    let home = Home { beast, at: (5.6, HERE), towards: (-1.0, 0.0) };
    app.world_mut().spawn(chaser(&shape, home, 1, &[]));
    app
}

fn run(app: &mut App, seconds: u32) {
    (0..seconds * STEPS_PER_SECOND).for_each(|_| app.update());
}

#[test]
fn a_slow_rider_is_bitten_wobbles_and_loses_nothing() {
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
        assert_eq!(moods, [Mood::Calm], "{beast:?}");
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
            let home = Home { beast: Beast::Hen, at: (from, HERE + 1.0), towards: (0.0, -1.0) };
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

#[test]
fn the_game_starts_with_dogs_goats_and_hens() {
    let mut app = new_app(Beasts::default(), Crossings::default());
    let world = app.world_mut();
    let there: Vec<_> = world.query::<&Chaser>().iter(world).map(Chaser::beast).collect();
    for beast in Beast::ALL {
        assert!(there.contains(&beast), "no {beast:?} in {there:?}");
    }
}
