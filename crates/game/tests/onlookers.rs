//! People who come out of the houses to see a crash, without a window.

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    bike::Bike,
    noise::{Clash, Noise, NoisePlugin},
    onlookers::{MostOnlookers, OnlookersPlugin, Watches},
    seeds::Seeds,
    stir::Wades,
};
use benskin_sim::{
    crash::Obstacle,
    noise::{BARK, Source},
    onlookers::Does,
    seeds::Seeds as Rule,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEPS_PER_SECOND: u32 = 64;

fn town() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .add_plugins((NoisePlugin, OnlookersPlugin))
        .insert_resource(MostOnlookers(5))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn run(app: &mut App, steps: u32) {
    (0..steps).for_each(|_| app.update());
}

/// The bike hits a car this fast, where it stands.
fn crash(app: &mut App, closing: f32) -> Vec3 {
    let world = app.world_mut();
    let bike = world.query_filtered::<&Transform, With<Bike>>().single(world);
    let at = bike.map_or(Vec3::ZERO, |bike| bike.translation);
    world.write_message(Clash { at, one: Obstacle::Bike, other: Obstacle::Vehicle, closing });
    at
}

fn people(app: &mut App) -> Vec<(Does, f32)> {
    let world = app.world_mut();
    let mut people = world.query::<(&Watches, &Transform)>();
    people.iter(world).map(|it| (it.0.does(), it.0.at().distance(it.1.translation.xz()))).collect()
}

#[test]
fn people_come_to_a_hard_crash_look_at_it_and_go_home() {
    let mut app = town();
    crash(&mut app, 16.0);
    run(&mut app, 8);
    assert!(people(&mut app).len() >= 3, "{:?}", people(&mut app));
    let world = app.world_mut();
    let mut dry = world.query_filtered::<(), (With<Watches>, Without<Wades>)>();
    assert_eq!(dry.iter(world).count(), 0, "their feet do not stir the water");
    run(&mut app, 14 * STEPS_PER_SECOND);
    let there = people(&mut app);
    let looks: Vec<_> = there.iter().filter(|it| matches!(it.0, Does::Looks(_))).collect();
    assert!(looks.len() >= 2 && looks.iter().all(|it| it.1 < 7.5), "{there:?}");
    run(&mut app, 50 * STEPS_PER_SECOND);
    assert_eq!(people(&mut app), []);
}

#[test]
fn each_game_has_its_own_onlookers() {
    let come = |game: u64| {
        let mut app = town();
        app.insert_resource(Seeds(Rule::of_game(game)));
        crash(&mut app, 16.0);
        run(&mut app, 8);
        people(&mut app)
    };
    assert_eq!(come(1), come(1));
    assert_ne!(come(1), come(2));
}

#[test]
fn nobody_comes_out_for_a_scratch() {
    let mut app = town();
    crash(&mut app, 1.0);
    run(&mut app, 2);
    assert_eq!(people(&mut app), []);
}

#[test]
fn whoever_looks_runs_home_from_a_dog_and_leaves_soon_after_the_player() {
    for barks in [true, false] {
        let mut app = town();
        let at = crash(&mut app, 16.0);
        run(&mut app, 14 * STEPS_PER_SECOND);
        if barks {
            app.world_mut().write_message(Noise { source: Source::Bark, at, loudness: BARK });
        } else {
            let world = app.world_mut();
            let mut bike = world.query_filtered::<&mut Transform, With<Bike>>();
            bike.single_mut(world).unwrap().translation.z -= 15.0;
        }
        run(&mut app, 4 * STEPS_PER_SECOND);
        let there = people(&mut app);
        assert!(there.iter().all(|it| it.0 == Does::Leaves), "{barks}: {there:?}");
    }
}
