//! The driver kicks animals away, without a window.

use std::time::Duration;

use avian3d::prelude::Position;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel},
    chase::{Beasts, Bitten, ChasePlugin, Chaser, chaser},
    crossing::{Crosser, CrossingPlugin, Crossings, add_party},
    floored::Floored,
    ground::Shape,
    kick::{CanKick, Kick, KickLanded, Kicked, Kicks},
    noise::NoisePlugin,
    on_foot::{ChangeSeat, OnFoot},
    purse::Purse,
};
use benskin_sim::{
    chase::{Beast, Home, Nature, Phase},
    crossing::{self, Who},
    relief::Relief,
    riding::Handling,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEPS_PER_SECOND: u32 = 64;

#[derive(Resource, Default)]
struct Seen {
    landed: usize,
    bitten: usize,
}

fn remember(
    mut seen: ResMut<Seen>,
    mut landed: MessageReader<KickLanded>,
    mut bitten: MessageReader<Bitten>,
) {
    seen.landed += landed.read().count();
    seen.bitten += bitten.read().count();
}

fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .add_plugins((CrossingPlugin, ChasePlugin, NoisePlugin))
        .insert_resource(Feel(Handling::OTHERS))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Shape(Relief::flat()))
        .insert_resource(Beasts::EMPTY)
        .insert_resource(Crossings::EMPTY)
        .init_resource::<Seen>()
        .add_systems(Update, remember);
    app.finish();
    app.cleanup();
    run(&mut app, 1.0);
    app
}

fn run(app: &mut App, seconds: f32) {
    (0..(seconds * STEPS_PER_SECOND as f32) as u32).for_each(|_| app.update());
}

/// He gets off, and has the time for it.
fn get_off(app: &mut App) {
    app.world_mut().write_message(ChangeSeat);
    run(app, 1.6);
    assert!(place_of::<OnFoot>(app).is_some());
}

fn place_of<Who: Component>(app: &mut App) -> Option<Vec3> {
    let world = app.world_mut();
    let mut places = world.query_filtered::<&Transform, With<Who>>();
    places.single(world).ok().map(|place| place.translation)
}

fn put(app: &mut App, beast: Beast, at: Vec3) {
    let shape = app.world().resource::<Shape>().clone();
    let home = Home { beast, at: (at.x, at.z), towards: (0.0, 1.0), nature: Nature::Cross };
    app.world_mut().spawn(chaser(&shape, home, 1, &[]));
}

fn phase(app: &mut App) -> Phase {
    let world = app.world_mut();
    world.query::<&Chaser>().single(world).map_or(Phase::Returns, Chaser::phase)
}

fn is_down(app: &mut App) -> bool {
    let world = app.world_mut();
    world.query::<&Floored>().iter(world).count() > 0
}

fn seen(app: &App) -> (usize, usize) {
    let seen = app.world().resource::<Seen>();
    (seen.landed, seen.bitten)
}

fn kick(app: &mut App) {
    app.world_mut().write_message(Kick);
}

/// Lets time pass until this animal bites.
fn bites(app: &mut App) -> bool {
    for _ in 0..12 * STEPS_PER_SECOND {
        app.update();
        if matches!(phase(app), Phase::Bites(..)) {
            return true;
        }
    }
    false
}

#[test]
fn a_kick_on_foot_ends_the_attack_of_a_hen() {
    let mut app = new_app();
    get_off(&mut app);
    let driver = place_of::<OnFoot>(&mut app).unwrap();
    // Behind his back: he turns to whoever attacks him.
    put(&mut app, Beast::Hen, driver + Vec3::Z);
    assert!(bites(&mut app));
    let cash = app.world().resource::<Purse>().wallet().cash;
    kick(&mut app);
    run(&mut app, 0.5);
    assert_eq!(seen(&app).0, 1);
    assert!(is_down(&mut app) && matches!(phase(&mut app), Phase::Flees(..)));
    let bites = seen(&app).1;
    run(&mut app, 14.0);
    assert_eq!(seen(&app).1, bites, "it leaves him in peace");
    assert_eq!(app.world().resource::<Purse>().wallet().cash, cash);
}

#[test]
fn a_kick_from_the_bike_shakes_off_a_dog_and_a_goat() {
    for beast in [Beast::Dog, Beast::Goat] {
        let mut app = new_app();
        let bike = place_of::<Bike>(&mut app).unwrap();
        put(&mut app, beast, Vec3::new(5.6, 0.0, bike.z - 14.0));
        app.insert_resource(Controls { throttle: 0.35, steer: 0.0 });
        assert!(bites(&mut app));
        assert!(app.world().resource::<CanKick>().0, "the button shows");
        kick(&mut app);
        run(&mut app, 0.5);
        assert_eq!(seen(&app).0, 1, "{beast:?}");
        assert!(matches!(phase(&mut app), Phase::Flees(..)), "{:?}", phase(&mut app));
        let world = app.world_mut();
        assert!(!world.query::<&Chaser>().iter(world).any(Chaser::has_cloth), "it lets go");
        let lies = place_of::<Chaser>(&mut app).unwrap();
        run(&mut app, 3.5);
        let now = place_of::<Chaser>(&mut app).unwrap();
        assert!(is_down(&mut app) && now.distance(lies) < 2.5, "it lies there: {lies} to {now}");
        run(&mut app, 6.0);
        let gone = place_of::<Chaser>(&mut app).unwrap();
        assert!(!is_down(&mut app) && gone.distance(now) > 2.0, "it ran off: {now} to {gone}");
        assert_eq!(seen(&app).1, 1, "{beast:?} never bites again");
    }
}

#[test]
fn a_kick_into_the_air_hits_nobody_and_ends() {
    let mut app = new_app();
    get_off(&mut app);
    let kicks = |app: &mut App| {
        let world = app.world_mut();
        world.query::<&Kicks>().iter(world).count()
    };
    assert!(!app.world().resource::<CanKick>().0);
    kick(&mut app);
    run(&mut app, 0.1);
    // A second press meanwhile is not a second kick.
    kick(&mut app);
    run(&mut app, 0.1);
    assert_eq!(kicks(&mut app), 1);
    run(&mut app, 1.0);
    assert_eq!((kicks(&mut app), seen(&app)), (0, (0, 0)));
}

/// He gets off the bike beside a party that waits, and kicks at whoever is in front of him.
fn kicked_in(kind: crossing::Kind) -> Vec<Who> {
    let mut app = new_app();
    // The first of a party waits here.
    let waits = Vec3::X * 5.0;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Position, &mut Transform), With<Bike>>();
    for (mut position, mut place) in bikes.iter_mut(world) {
        place.translation = Vec3::new(waits.x + 0.75, place.translation.y, waits.z + 0.7);
        position.0 = place.translation;
    }
    get_off(&mut app);
    let driver = place_of::<OnFoot>(&mut app).unwrap_or_default();
    assert!(driver.xz().distance(waits.xz()) < 0.9, "{driver}");
    let shape = app.world().resource::<Shape>().clone();
    let mut commands = app.world_mut().commands();
    add_party(&mut commands, &shape, kind, 3, waits.z);
    app.world_mut().flush();
    let mut kicked = Vec::new();
    for _ in 0..5 {
        kick(&mut app);
        run(&mut app, 0.8);
        let world = app.world_mut();
        kicked
            .extend(world.query_filtered::<&Crosser, With<Kicked>>().iter(world).map(|it| it.who));
    }
    kicked
}

#[test]
fn he_kicks_hens_and_zebus_but_never_people_or_chicks() {
    assert_eq!(kicked_in(crossing::Kind::Walker), []);
    assert_eq!(kicked_in(crossing::Kind::Pupils), []);
    for (kind, only) in [(crossing::Kind::Hens, Who::Hen), (crossing::Kind::Herd, Who::Zebu)] {
        let kicked = kicked_in(kind);
        assert!(!kicked.is_empty() && kicked.iter().all(|who| *who == only), "{kicked:?}");
    }
}
