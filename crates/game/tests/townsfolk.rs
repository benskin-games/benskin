//! The people who live in the town, without a window.

use std::time::Duration;

use avian3d::prelude::{LinearVelocity, TransformInterpolation};
use benskin::{
    SimulationPlugin,
    bike::Bike,
    bystanders::{Astray, Bystander},
    floored::Floored,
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

/// The town, with the player in front of a bar.
fn before_a_bar() -> Option<App> {
    let mut app = town(Townsfolk { most: 200, ..FOLK });
    let bars = app.world().resource::<Town>().0.buildings();
    let bar = bars.into_iter().find(|it| it.kind == BuildingKind::Terrace)?;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    let mut place = bikes.single_mut(world).ok()?;
    let before = Vec2::from(bar.area.middle()) + Vec2::from(bar.towards) * 12.0;
    (place.translation.x, place.translation.z) = before.into();
    run(&mut app, 6);
    Some(app)
}

fn sitting(app: &mut App) -> Vec<(Entity, Townsperson, Vec3)> {
    bodies(app).into_iter().filter(|it| it.1.does == Does::Sits).collect()
}

#[test]
fn guests_sit_at_a_bar_and_stay_while_the_player_looks() {
    let mut app = before_a_bar().unwrap();
    let sit = |app: &mut App| sitting(app).into_iter().map(|it| (it.0, it.2)).collect::<Vec<_>>();
    let before = sit(&mut app);
    assert!(before.len() >= 2, "{}", before.len());
    run(&mut app, 640);
    let after = sit(&mut app);
    assert!(before.iter().all(|it| after.contains(it)), "{before:?} and then {after:?}");
}

/// The bike comes at this person from 8 m away on this side of them, and rides on. Returns whether they fell.
/// `None` when one of them is not there.
fn ride_at(app: &mut App, who: Entity, from: Vec3, speed: f32) -> Option<bool> {
    let at = app.world().get::<Transform>(who)?.translation;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<Entity, With<Bike>>();
    let bike = bikes.single(world).ok()?;
    world.entity_mut(bike).remove::<TransformInterpolation>();
    let height = world.get::<Transform>(bike)?.translation.y;
    let mut falls = false;
    for step in 0..(10.0 / speed * 64.0) as u32 {
        let world = app.world_mut();
        let mut place = world.get_mut::<Transform>(bike)?;
        if step == 0 {
            *place = Transform::from_translation((at + from * 8.0).with_y(height));
        }
        place.look_to(-from, Vec3::Y);
        world.get_mut::<LinearVelocity>(bike)?.0 = -from * speed;
        app.update();
        falls |= app.world().get::<Floored>(who).is_some();
    }
    app.world_mut().get_mut::<LinearVelocity>(bike)?.0 = Vec3::ZERO;
    Some(falls)
}

/// Those who stand near the player and whom a bike can knock over, or not.
fn standing(app: &mut App, can_fall: bool) -> Vec<Entity> {
    let world = app.world_mut();
    let mut people = world.query::<(Entity, &Townsperson, &Bystander)>();
    let people = people.iter(world).filter(|it| it.2.can_fall == can_fall);
    people.filter(|it| matches!(it.1.does, Does::Stands(..))).map(|it| it.0).collect()
}

#[test]
fn a_fast_bike_knocks_people_over_and_they_go_back_to_the_others() {
    let mut fell = 0;
    // A thing of the street can stand between the bike and one of them.
    for number in 0..10 {
        if fell == 2 {
            break;
        }
        let mut app = town(FOLK);
        let Some(who) = standing(&mut app, true).get(number).copied() else { break };
        let home = app.world().get::<Transform>(who).unwrap().translation;
        if !ride_at(&mut app, who, Vec3::Z, 14.0).unwrap() {
            continue;
        }
        fell += 1;
        run(&mut app, 4 * 64);
        assert!(app.world().get::<Floored>(who).is_some(), "nobody gets up at once");
        let lies = app.world().get::<Transform>(who).unwrap().translation;
        assert!(lies.distance(home) > 1.0, "the bike does not throw them");
        for _ in 0..(20 * 64) {
            app.update();
            if app.world().get::<Astray>(who).is_none() {
                break;
            }
        }
        let back = app.world().get::<Transform>(who).unwrap().translation;
        assert!(app.world().get::<Astray>(who).is_none(), "they stay at {back}");
        assert!(back.distance(home) < 0.6, "they are {} m from their place", back.distance(home));
    }
    assert!(fell >= 2, "only {fell} fell");
}

#[test]
fn a_child_of_the_town_never_falls() {
    let mut tried = 0;
    for seed in 5..9 {
        let mut app = town(Townsfolk { seed, ..FOLK });
        let Some(who) = standing(&mut app, false).first().copied() else { continue };
        tried += 1;
        assert!(!ride_at(&mut app, who, Vec3::Z, 14.0).unwrap(), "a child falls");
    }
    assert!(tried > 1, "no child is out");
}

#[test]
fn a_guest_whom_a_fast_bike_hits_falls_off_the_chair_and_nobody_stays_seated() {
    let mut fell = 0;
    for number in 0..4 {
        let mut app = before_a_bar().unwrap();
        let mut guests = sitting(&mut app).into_iter().filter(|it| it.1.who.can_fall(it.1.number));
        let Some((who, guest, chair)) = guests.nth(number) else { break };
        // They look along the front of the bar, to the right one from the left chair.
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
        let street = bikes.single(world).unwrap().translation - chair;
        let front = guest.towards.perp();
        let front = front * front.dot(street.xz()).signum();
        if !ride_at(&mut app, who, Vec3::new(front.x, 0.0, front.y), 14.0).unwrap() {
            continue;
        }
        fell += 1;
        run(&mut app, 32);
        let does = app.world().get::<Townsperson>(who).unwrap().does;
        assert_ne!(does, Does::Sits, "someone sits on the ground");
        for _ in 0..(30 * 64) {
            app.update();
            if app.world().get::<Astray>(who).is_none() {
                break;
            }
        }
        let place = app.world().get::<Transform>(who).unwrap().translation;
        assert!(app.world().get::<Astray>(who).is_none(), "{number}: {chair}, now {place}");
    }
    assert!(fell >= 2, "only {fell} fell");
}
