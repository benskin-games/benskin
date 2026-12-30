use std::{collections::HashSet, time::Duration};

use avian3d::prelude::LinearVelocity;
use benskin_sim::{crossing::Kind, map::PlaceKind, parts::Part};
use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::{
    SimulationPlugin,
    bike::Bike,
    cars::CarsPlugin,
    client::{Client, Passenger},
    ground::Town,
    parts::{Damage, Smashed},
    police::{Check, PolicePlugin},
    riders::{RidersPlugin, Waving},
    stir::{StirPlugin, Stirs},
    theft::{TheftPlugin, Thief},
};

fn words(line: &str) -> Vec<String> {
    line.split_whitespace().map(String::from).collect()
}

#[test]
fn a_demo_always_plays_the_standard_game() {
    let text = copy_of("seed", None).load().unwrap();
    assert_eq!(Seeds::from_text(&text), Some(Seeds::STANDARD));
}

/// The words of a demo that starts, and the scene that they make.
fn started(line: &str) -> (App, Scene) {
    let Ok(Command::Show { unit, options, .. }) = read(&words(line)) else {
        unreachable!("{line} does not start")
    };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .add_plugins((RidersPlugin, PolicePlugin, TheftPlugin, CarsPlugin, StirPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    stage(&mut app, unit, options.map, |scene| options.change(scene));
    app.finish();
    app.cleanup();
    let scene = app.world().resource::<Scene>().clone();
    (app, scene)
}

fn refusal(line: &str) -> String {
    match read(&words(line)) {
        Err(refusal) => refusal,
        Ok(_) => unreachable!("{line} is not refused"),
    }
}

fn wait(app: &mut App, seconds: f32) {
    (0..(seconds * 64.0) as u32).for_each(|_| app.update());
}

fn count<Who: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<Who>>().iter(world).count()
}

fn units(module: &str) -> &'static [Unit] {
    MODULES.iter().find(|it| it.name == module).map_or(&[], |it| it.units)
}

#[test]
fn each_name_is_there_once_and_everything_is_listed() {
    let Ok(Command::Tell(list)) = read(&[]) else { unreachable!("no list") };
    let names: HashSet<_> = MODULES.iter().map(|module| module.name).collect();
    assert_eq!(names.len(), MODULES.len());
    for module in MODULES {
        let names: HashSet<_> = module.units.iter().map(|unit| unit.name).collect();
        assert_eq!(names.len(), module.units.len(), "{}", module.name);
        assert!(list.contains(module.name) && names.iter().all(|name| list.contains(name)));
        let Ok(Command::Tell(units)) = read(&words(module.name)) else { unreachable!("no units") };
        assert!(module.units.iter().all(|unit| units.contains(unit.what)));
    }
}

/// Whoever adds one of these to the game finds out here that `just demo` cannot show it yet.
#[test]
fn every_part_client_party_and_place_has_a_unit() {
    let has = |name: &str| units("bike").iter().any(|unit| unit.name == name);
    assert!(Part::ALL.map(command::spoken).iter().all(|part| has(part)));
    let seated: HashSet<_> = units("client")
        .iter()
        .filter_map(|unit| {
            let mut scene = Scene::default();
            (unit.stage)(&mut App::new(), &mut scene);
            scene.client
        })
        .collect();
    let known = Passenger::ALL.into_iter().filter(|who| !who.is_stranger());
    assert!(known.clone().all(|who| seated.contains(&who)), "{seated:?}");
    assert_eq!(units("crossing").len(), Kind::ALL.len());
    for name in ["crossroads", "market", "bus-station", "police-check", "estate", "lowland"] {
        assert_ne!(place::start(name, Region::default()), Some(place::Start::default()), "{name}");
    }
    let map = crate::street::map();
    assert!(map.places.iter().any(|place| place.kind == PlaceKind::Market));
}

#[test]
fn the_options_change_what_the_unit_chose() {
    let line = "bike seat --hour 20.5 --weather rain --at market --speed 36 --broken wheel,tail-lamp \
                --kit padlock --money -500 --busy --nights 3";
    let (mut app, scene) = started(line);
    assert_eq!((scene.hour, scene.money, scene.busy), (20.5, -500, true));
    assert!((scene.speed.unwrap() - 10.0).abs() < 1e-3);
    app.update();
    let world = app.world_mut();
    assert_eq!(world.resource::<crate::ground::Town>().0.days.nights, 3);
    let (place, damage) =
        world.query_filtered::<(&Transform, &Damage), With<Bike>>().single(world).unwrap();
    assert!(place.translation.xz().distance(scene.start.at) < 0.5, "{place:?}");
    assert_eq!(damage.0.parts().collect::<Vec<_>>(), [Part::Wheel, Part::TailLamp]);
    let day = world.resource::<crate::weather::Day>();
    assert_eq!((day.hour(), day.weather()), (20.5, benskin_sim::weather::Weather::Rain));
}

#[test]
fn a_word_that_nobody_knows_is_refused_with_what_there_is() {
    assert!(refusal("cook").contains("police"));
    assert!(refusal("police cook").contains("corrupt"));
    assert!(refusal("police honest --colour red").contains("--weather"));
    assert!(refusal("police honest --hour").contains("needs a value"));
    assert!(refusal("police honest --hour 30").contains("from 0 to 24"));
    assert!(refusal("police honest --broken roof").contains("tail-lamp"));
    assert!(refusal("police honest --at moon").contains("market"));
    assert!(refusal("police honest --after 3").contains("--picture"));
}

#[test]
fn a_check_waits_ahead_and_the_street_is_empty() {
    let (mut app, _) = started("police corrupt");
    wait(&mut app, 0.5);
    let world = app.world_mut();
    let check = world.query::<&Check>().single(world).unwrap();
    assert_eq!(check.officer(), benskin_sim::checkpoint::Officer::Corrupt);
    assert_eq!(count::<crate::riders::OtherRider>(&mut app), 0);
}

#[test]
fn someone_waits_and_the_seat_is_free() {
    let (mut app, _) = started("client waits");
    wait(&mut app, 0.5);
    assert_eq!((count::<Client>(&mut app), count::<Waving>(&mut app)), (0, 1));
}

#[test]
fn the_driver_leaves_the_bike_and_a_thief_comes() {
    let (mut app, _) = started("theft lost");
    wait(&mut app, 2.0);
    assert_eq!(count::<Thief>(&mut app), 1);
}

/// The speed of the bike after each step, for some seconds.
fn speeds(app: &mut App, seconds: f32) -> Vec<f32> {
    let speed = |app: &mut App| {
        app.update();
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&LinearVelocity, With<Bike>>();
        bikes.single(world).map_or(0.0, |velocity| velocity.xz().length())
    };
    (0..(seconds * 64.0) as u32).map(|_| speed(app)).collect()
}

#[test]
fn the_bike_crashes_by_itself_into_a_wall_and_a_car() {
    for line in ["crash wall", "crash car"] {
        let (mut app, _) = started(line);
        wait(&mut app, 2.5);
        assert_eq!(count::<Client>(&mut app), 1, "{line} scares the client off before the crash");
        let (mut app, _) = started(line);
        let speeds = speeds(&mut app, 4.0);
        assert!(speeds[..110].iter().all(|speed| *speed < 1.0), "{line} starts at once");
        assert!(speeds.iter().any(|speed| *speed > 10.0), "{line} never rides");
        // Without anything in the way, it would still roll.
        assert!(speeds[speeds.len() - 1] < 2.0, "{line} hits nothing: {speeds:?}");
    }
}

#[test]
fn the_bike_smashes_a_bench_and_a_stall_by_itself() {
    #[derive(Resource, Default)]
    struct Hits(usize);
    for line in ["crash bench", "crash stall"] {
        let (mut app, _) = started(line);
        app.init_resource::<Hits>().add_systems(
            Last,
            |mut smashed: MessageReader<Smashed>, mut hits: ResMut<Hits>| {
                hits.0 += smashed.read().count();
            },
        );
        wait(&mut app, 4.0);
        assert!(app.world().resource::<Hits>().0 > 0, "{line} hits nothing");
    }
}

#[test]
fn a_demo_starts_at_any_spot_of_any_map() {
    let (app, scene) = started("place start --map mountain-town --at 0,160,0,20");
    assert_eq!(app.world().resource::<Town>().0.region, Region::MountainTown);
    assert_eq!(scene.start, place::Start { at: Vec2::new(0.0, 160.0), towards: Vec2::NEG_Y });
    assert!(refusal("place start --map moon").contains("mountain-town"));
}

#[test]
fn the_wind_demo_starts_just_before_the_rain() {
    let (mut app, _) = started("weather wind");
    wait(&mut app, 2.0);
    let day = app.world().resource::<crate::weather::Day>();
    assert_eq!(day.weather(), benskin_sim::weather::Weather::Dry);
    assert_eq!(day.wind(), 1.0);
}

#[test]
fn a_car_moves_the_water_with_its_four_tyres() {
    let (mut app, _) = started("weather car");
    app.init_resource::<Touched>();
    app.add_systems(Last, |mut stirs: MessageReader<Stirs>, mut touched: ResMut<Touched>| {
        touched.0.extend(stirs.read().map(|it| it.at));
    });
    wait(&mut app, 12.0);
    let touched = &app.world().resource::<Touched>().0;
    let near = |x: f32| touched.iter().filter(|at| (at.x - x).abs() < 0.2 && at.y < -20.0).count();
    // Its left and its right tyres, on the lane at x = 2.2.
    assert!(near(1.5) > 40 && near(2.9) > 40, "{} and {}", near(1.5), near(2.9));
}

/// Where something touched the water.
#[derive(Resource, Default)]
struct Touched(Vec<Vec2>);

/// Many maps have no ground in their middle, where the first town starts.
#[test]
fn a_demo_starts_on_the_ground_of_every_map() {
    let is_on_the_ground = |line: &str| {
        let (_, Scene { region, start, .. }) = started(line);
        let map = benskin_sim::map::Map::of(region, crate::street::SEED);
        assert!(map.has_ground(start.at.x, start.at.y), "{line}: no ground at {}", start.at);
    };
    for name in Region::ALL.map(Region::key) {
        is_on_the_ground(&format!("weather rain --map {name}"));
    }
    is_on_the_ground("place market --map first-road");
    is_on_the_ground("place start --map first-road --at 0,0,10,0");
}

#[test]
fn the_bike_does_not_fall_in_the_rain_of_the_first_road() {
    let (mut app, scene) = started("weather rain --map first-road");
    wait(&mut app, 3.0);
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&Transform, &Damage), With<Bike>>();
    let (place, damage) = bikes.single(world).unwrap();
    assert!(place.translation.xz().distance(scene.start.at) < 1.0, "it went to {place:?}");
    assert_eq!(damage.0, scene.broken, "it broke");
}
