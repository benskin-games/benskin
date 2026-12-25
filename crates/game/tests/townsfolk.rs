//! The people who live in the town, without a window.

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    bike::Bike,
    ground::Town,
    noise::NoisePlugin,
    townsfolk::{Together, Townsfolk, TownsfolkPlugin, Townsperson},
    travel::Journey,
};
use benskin_sim::{map::BuildingKind, townsfolk::Does};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FOLK: Townsfolk = Townsfolk { seed: 5, most: 25, reach: 80.0 };

fn town(folk: Townsfolk) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .add_plugins((NoisePlugin, TownsfolkPlugin))
        .insert_resource(folk)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    run(&mut app, 4);
    app
}

fn run(app: &mut App, steps: u32) {
    (0..steps).for_each(|_| app.update());
}

fn bodies(app: &mut App) -> Vec<(Entity, Townsperson, Vec3)> {
    let world = app.world_mut();
    let mut people = world.query::<(Entity, &Townsperson, &Transform)>();
    people.iter(world).map(|it| (it.0, *it.1, it.2.translation)).collect()
}

fn companies(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Together>().iter(world).count()
}

#[test]
fn the_street_is_full_from_the_first_moment_and_never_too_full() {
    let mut app = town(FOLK);
    assert!(companies(&mut app) >= 15, "{}", companies(&mut app));
    let before = bodies(&mut app);
    for _ in 0..10 {
        run(&mut app, 64);
        assert!(companies(&mut app) <= FOLK.most + 3, "{}", companies(&mut app));
    }
    let after = bodies(&mut app);
    let moved = before.iter().filter(|(person, _, from)| {
        after.iter().any(|it| it.0 == *person && it.2.distance(*from) > 3.0)
    });
    assert!(moved.count() * 3 > before.len(), "too few of {} walk", before.len());
}

#[test]
fn people_follow_the_player_to_another_street() {
    let mut app = town(FOLK);
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    let mut place = bikes.single_mut(world).unwrap();
    place.translation.z -= 150.0;
    let here = place.translation;
    run(&mut app, 6);
    let there = bodies(&mut app);
    assert!(there.len() >= 5, "{}", there.len());
    let far = there.iter().filter(|it| it.2.distance(here) > FOLK.reach * 1.2);
    assert_eq!(far.count(), 0);
}

#[test]
fn an_empty_town_stays_empty() {
    let mut app = town(Townsfolk::EMPTY);
    run(&mut app, 64);
    assert_eq!(bodies(&mut app).len(), 0);
}

#[test]
fn who_stands_keeps_still_and_who_walks_looks_ahead() {
    let mut app = town(FOLK);
    run(&mut app, 128);
    let before = bodies(&mut app);
    run(&mut app, 1);
    let after = bodies(&mut app);
    let mut walks = 0;
    for (person, was, from) in before {
        let Some((_, now, to)) = after.iter().find(|it| it.0 == person) else { continue };
        let step = (to - from).xz();
        if was.does == Does::Walks && step.length() > 0.01 {
            walks += 1;
            assert!(step.normalize().dot(now.towards) > 0.0, "{person} walks backwards");
        }
    }
    assert!(walks > 5, "{walks}");
}

#[test]
fn people_stay_on_their_map() {
    let mut app = town(FOLK);
    run(&mut app, 64);
    let before = bodies(&mut app);
    let gate = app.world().resource::<Town>().0.gates[0];
    // The picture is dark, so the map changes in the next step.
    app.insert_resource(Journey::Leaves(gate, 1.0));
    run(&mut app, 2);
    let region = app.world().resource::<Town>().0.region;
    assert_eq!(region, gate.to);
    let after = bodies(&mut app);
    assert!(before.iter().all(|old| after.iter().all(|new| new.0 != old.0)));
    // Nobody is left who has no body.
    let world = app.world_mut();
    let all: Vec<_> = world.query::<&Together>().iter(world).flat_map(|it| it.bodies()).collect();
    assert!(all.iter().all(|body| after.iter().any(|it| it.0 == **body)));
}

/// Puts the bike in front of the tables of a bar.
fn go_to_a_bar(app: &mut App) {
    let bars = app.world().resource::<Town>().0.buildings();
    let bar = bars.into_iter().find(|it| it.kind == BuildingKind::Terrace).unwrap();
    let (middle, front) = (Vec2::from(bar.area.middle()), Vec2::from(bar.towards));
    let at = middle + front * 12.0;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    let mut place = bikes.single_mut(world).unwrap();
    (place.translation.x, place.translation.z) = at.into();
}

#[test]
fn guests_sit_at_a_bar_and_stay_while_the_player_looks() {
    let mut app = town(Townsfolk { most: 200, ..FOLK });
    go_to_a_bar(&mut app);
    run(&mut app, 6);
    let sit = |app: &mut App| {
        let all = bodies(app).into_iter();
        all.filter(|it| it.1.does == Does::Sits).map(|it| (it.0, it.2)).collect::<Vec<_>>()
    };
    let before = sit(&mut app);
    assert!(before.len() >= 2, "{}", before.len());
    run(&mut app, 640);
    let after = sit(&mut app);
    assert!(before.iter().all(|it| after.contains(it)), "{before:?} and then {after:?}");
}
