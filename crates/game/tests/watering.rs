//! Rides past animals who drink from puddles, without a window.

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel},
    ground::Shape,
    parts::Damage,
    stir::Stirs,
    watering::{Drinker, Watering, WateringPlugin},
};
use benskin_sim::{
    relief::Relief,
    riding::Handling,
    watering::{Guest, Phase},
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEPS_PER_SECOND: u32 = 64;
/// The first puddle that never dries out.
const PUDDLE: Vec2 = Vec2::new(2.2, -48.0);

fn new_app(watering: Watering) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, WateringPlugin))
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(watering);
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn run(app: &mut App, seconds: u32) {
    (0..seconds * STEPS_PER_SECOND).for_each(|_| app.update());
}

/// The animal of the first puddle: what it is and does, where it is, and whether anyone sees it.
fn first(app: &mut App) -> Option<(Guest, Phase, Vec2, Visibility)> {
    let world = app.world_mut();
    let mut drinkers = world.query::<(&Drinker, &Transform, &Visibility)>();
    drinkers
        .iter(world)
        .map(|(it, place, look)| (it.guest(), it.phase(), place.translation.xz(), *look))
        .find(|it| it.2.distance(PUDDLE) < 10.0)
}

#[test]
fn a_pig_plays_in_the_first_puddle_when_the_game_starts() {
    let mut app = new_app(Watering::default());
    run(&mut app, 1);
    let (guest, phase, at, look) = first(&mut app).unwrap();
    assert_eq!((guest, look), (Guest::Pig, Visibility::Inherited));
    assert!(matches!(phase, Phase::Plays(_)), "{phase:?}");
    assert!(at.distance(PUDDLE) < 0.1, "{at}");
}

#[test]
fn the_pig_leaves_the_road_when_the_player_comes_and_the_bike_is_not_hurt() {
    let mut app = new_app(Watering::default());
    app.insert_resource(Controls { throttle: 0.7, steer: 0.0 });
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    bikes.single_mut(world).unwrap().translation.x = PUDDLE.x;
    let mut closest = f32::MAX;
    let mut fled = false;
    for _ in 0..12 * STEPS_PER_SECOND {
        app.update();
        let Some((_, phase, pig, _)) = first(&mut app) else { continue };
        fled |= phase == Phase::Flees;
        let world = app.world_mut();
        let bike = world.query_filtered::<&Transform, With<Bike>>().single(world).unwrap();
        closest = closest.min(bike.translation.xz().distance(pig));
    }
    assert!(fled);
    assert!(closest > 2.0, "{closest}");
    let world = app.world_mut();
    let damage = world.query_filtered::<&Damage, With<Bike>>().single(world).copied();
    assert_eq!(damage.ok(), Some(Damage::default()));
}

#[derive(Resource, Default)]
struct Touches(Vec<Stirs>);

#[test]
fn the_pig_splashes_while_it_rolls_and_laps_while_it_drinks() {
    let mut app = new_app(Watering::default());
    app.init_resource::<Touches>().add_systems(
        Update,
        |mut stirs: MessageReader<Stirs>, mut touches: ResMut<Touches>| {
            touches.0.extend(stirs.read().filter(|it| it.at.distance(PUDDLE) < 0.6));
        },
    );
    run(&mut app, 18);
    let touches = &app.world().resource::<Touches>().0;
    let count = |strength: f32| touches.iter().filter(|it| it.strength == strength).count();
    assert!((24..=32).contains(&count(0.9)), "{}", count(0.9));
    assert!((6..=12).contains(&count(0.15)), "{}", count(0.15));
}

#[test]
fn no_animal_comes_without_a_seed() {
    let mut app = new_app(Watering { seed: None });
    run(&mut app, 1);
    assert!(first(&mut app).is_none());
}
