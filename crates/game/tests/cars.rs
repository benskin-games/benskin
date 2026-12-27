//! Lets cars drive on the main roads around the bike, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Feel},
    cars::{Car, Cars, CarsPlugin, put},
    cars_view::CarsViewPlugin,
    crossing::{Crosser, CrossingPlugin, Crossings, add_party},
    ground::{Shape, Town},
    headlamp::HeadlampSwitch,
    quality::QualityChoice,
    riders::{OtherRider, RidersPlugin, Traffic, from_the_front},
    tricycle_drivers::TricycleDriversPlugin,
    walking::Model,
    weather::Day,
};
use benskin_sim::{
    cars::{DRIVES, LINE, LOST, Lane, SHOWS, lanes},
    crossing::Kind,
    map::VehicleKind,
    quality::{Platform, Quality},
    relief::Relief,
    riding::Handling,
    weather::{Sky, Weather},
};
use bevy::{ecs::system::RunSystemOnce, prelude::*, time::TimeUpdateStrategy};

const STEPS_PER_SECOND: u32 = 64;

fn new_app(count: u8) -> App {
    start(count, |_| {})
}

fn start(count: u8, extend: impl FnOnce(&mut App)) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        SimulationPlugin,
        CrossingPlugin,
        RidersPlugin,
        CarsPlugin,
    ))
    .insert_resource(Feel(Handling::OTHERS))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
    .insert_resource(Shape(Relief::flat()))
    .insert_resource(Crossings::EMPTY)
    .insert_resource(Traffic::EMPTY)
    .insert_resource(Cars { count, ..default() });
    extend(&mut app);
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn run(app: &mut App, seconds: u32) {
    (0..seconds * STEPS_PER_SECOND).for_each(|_| app.update());
}

/// The lane of the main street towards `+z` or `-z`.
fn main_street(app: &App, towards: f32) -> Option<Lane> {
    let lanes = lanes(&app.world().resource::<Town>().0);
    lanes.into_iter().find(|it| it.towards == towards)
}

/// Puts the only car on the main street.
fn put_the_car(app: &mut App, towards: f32, z: f32) -> Option<Entity> {
    let lane = main_street(app, towards)?;
    let world = app.world_mut();
    let car = world.query_filtered::<Entity, With<Car>>().single(world).ok()?;
    put(&mut world.entity_mut(car), lane, z);
    Some(car)
}

fn put_the_bike(app: &mut App, x: f32, z: f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    for mut bike in bikes.iter_mut(world) {
        (bike.translation.x, bike.translation.z) = (x, z);
    }
}

fn place(app: &App, entity: Entity) -> Vec3 {
    app.world().get::<Transform>(entity).map_or(Vec3::NAN, |place| place.translation)
}

fn bike(app: &mut App) -> Vec3 {
    let world = app.world_mut();
    let place = world.query_filtered::<&Transform, With<Bike>>().single(world);
    place.map_or(Vec3::NAN, |place| place.translation)
}

#[test]
fn a_car_drives_on_its_side_of_the_road() {
    let mut app = new_app(1);
    let car = put_the_car(&mut app, 1.0, -60.0).unwrap();
    put_the_bike(&mut app, 3.0, 0.0);
    run(&mut app, 5);
    let at = place(&app, car);
    assert!((at.x + LINE).abs() < 0.05, "{at}");
    assert!((-45.0..-30.0).contains(&at.z), "{at}");
}

#[test]
fn a_car_stops_for_the_player_and_does_not_push() {
    let mut app = new_app(1);
    let car = put_the_car(&mut app, 1.0, -30.0).unwrap();
    put_the_bike(&mut app, -LINE, 0.0);
    run(&mut app, 1);
    let before = bike(&mut app);
    run(&mut app, 15);
    let (at, after) = (place(&app, car), bike(&mut app));
    assert!(before.distance(after) < 0.1, "the bike went from {before} to {after}");
    let gap = after.z - at.z;
    assert!((3.5..7.5).contains(&gap), "{gap} m between them");
    assert!(app.world().get::<Car>(car).unwrap().speed() < 0.1);
    // Once the way is free, it goes on.
    put_the_bike(&mut app, 3.0, 0.0);
    run(&mut app, 8);
    assert!(place(&app, car).z > 5.0, "{}", place(&app, car));
}

#[test]
fn a_bike_that_hits_a_car_stops_like_at_a_wall() {
    let mut app = new_app(1);
    let car = put_the_car(&mut app, 1.0, -60.0).unwrap();
    put_the_bike(&mut app, -LINE, 0.0);
    app.world_mut().resource_mut::<Controls>().throttle = 1.0;
    run(&mut app, 8);
    let (at, bike) = (place(&app, car), bike(&mut app));
    assert!(bike.z > at.z || (bike.x - at.x).abs() > 1.0, "{bike} went through {at}");
}

#[test]
fn nobody_who_crosses_is_ever_under_a_car() {
    for kind in Kind::ALL {
        for seed in 0..3 {
            let mut app = new_app(1);
            let shape = app.world().resource::<Shape>().clone();
            add_party(&mut app.world_mut().commands(), &shape, kind, seed, -45.0);
            app.world_mut().flush();
            let car = put_the_car(&mut app, 1.0, -85.0).unwrap();
            put_the_bike(&mut app, 6.0, -20.0);
            for step in 0..60 * STEPS_PER_SECOND {
                app.update();
                let world = app.world_mut();
                let at = world.get::<Transform>(car).unwrap().translation;
                if at.z > -38.0 {
                    break;
                }
                let mut people = world.query::<(&Crosser, &Transform)>();
                for (crosser, person) in people.iter(world) {
                    let away = (person.translation - at).abs();
                    // Half a car, and nothing of the person.
                    let is_under = away.x < 0.87 && away.z < 2.2;
                    assert!(
                        !is_under,
                        "{:?} of {kind:?} {seed} at {} under the car at {at}, step {step}",
                        crosser.who, person.translation
                    );
                }
            }
            let at = place(&app, car);
            assert!(at.z > -40.0, "{kind:?} {seed} holds the car up at {at} for a minute");
        }
    }
}

#[test]
fn another_rider_passes_a_car() {
    for seed in 0..6 {
        let mut app = new_app(1);
        put_the_bike(&mut app, 6.0, -20.0);
        let car = put_the_car(&mut app, -1.0, 0.0).unwrap();
        let shape = app.world().resource::<Shape>().clone();
        app.world_mut().spawn(from_the_front(&shape, seed, 0, -70.0));
        run(&mut app, 20);
        let world = app.world_mut();
        let rider = world.query_filtered::<&Transform, With<OtherRider>>().single(world).unwrap();
        let rider = rider.translation;
        assert!(rider.z > place(&app, car).z + 10.0, "seed {seed}: the rider is at {rider}");
    }
}

#[test]
fn cars_come_and_go_around_the_player_and_never_drive_off() {
    let mut app = new_app(3);
    let town = app.world().resource::<Town>().0.clone();
    let mut most = 0;
    for (x, z) in [(3.0, 0.0), (3.0, -140.0), (100.0, -145.0), (3.0, -500.0)] {
        put_the_bike(&mut app, x, z);
        let mut seen = 0;
        for _ in 0..60 * STEPS_PER_SECOND {
            app.update();
            let world = app.world_mut();
            let mut cars = world.query::<(&Car, &Transform, Has<ColliderDisabled>)>();
            let here: Vec<_> = cars.iter(world).filter(|(car, ..)| car.is_here()).collect();
            seen = seen.max(here.len());
            for (_, place, is_ghost) in here {
                let at = place.translation;
                assert!(!is_ghost && town.has_ground(at.x, at.z), "{at}");
                assert!(at.xz().distance(Vec2::new(x, z)) < LOST + 1.0, "{at}");
            }
        }
        assert!(seen >= 2, "{seen} cars around {x}, {z}");
        most = most.max(seen);
    }
    assert_eq!(most, 3);
}

#[test]
fn a_car_moves_in_every_frame_of_a_fast_screen() {
    let mut app = start(1, |app| {
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
        app.add_plugins(CarsViewPlugin);
        let frame = Duration::from_secs(1) / 120;
        app.insert_resource(TimeUpdateStrategy::ManualDuration(frame));
    });
    let car = put_the_car(&mut app, 1.0, -60.0).unwrap();
    put_the_bike(&mut app, 3.0, 0.0);
    (0..120).for_each(|_| app.update());
    for _ in 0..60 {
        let before = place(&app, car);
        app.update();
        assert!(before.distance(place(&app, car)) > 0.001, "it stands still in a frame");
    }
}

#[test]
fn cars_drive_with_light_in_the_rain_and_in_the_dark_only() {
    let mut app = new_app(3);
    for (weather, hour, expected) in
        [(Weather::Rain, 12.0, true), (Weather::Dry, 12.0, false), (Weather::Dry, 20.0, true)]
    {
        app.insert_resource(Day::under(Sky::always(weather)).at_hour(hour));
        app.update();
        let world = app.world_mut();
        let mut cars = world.query_filtered::<&HeadlampSwitch, With<Car>>();
        assert_eq!(cars.iter(world).count(), 3);
        assert!(cars.iter(world).all(|switch| switch.0 == expected), "{weather:?} at {hour}");
    }
}

#[test]
fn another_level_brings_more_cars_or_takes_some_away() {
    let mut app = new_app(3);
    for count in [12, 4, 0, 5] {
        app.world_mut().resource_mut::<Cars>().count = count;
        run(&mut app, 1);
        let world = app.world_mut();
        let known = world.query_filtered::<(), With<Car>>().iter(world).count();
        assert_eq!(known, usize::from(count));
    }
}

#[test]
fn the_street_is_full_of_cars_soon_after_the_start_and_after_a_jump() {
    let mut app = new_app(8);
    let near = |app: &mut App| {
        let here = bike(app);
        let world = app.world_mut();
        let mut cars = world.query_filtered::<&Transform, With<Car>>();
        cars.iter(world).filter(|it| it.translation.distance(here) < LOST).count()
    };
    run(&mut app, 3);
    assert!(near(&mut app) >= 6, "{} cars at the start", near(&mut app));
    put_the_bike(&mut app, 3.0, -300.0);
    run(&mut app, 3);
    assert!(near(&mut app) >= 6, "{} cars after the jump", near(&mut app));
}

/// What hides nothing for long: the cars, and the bike of the player.
type Moves = Or<(With<Car>, With<Bike>)>;

/// Whether something that stands still is between the eye of the player and this place.
fn is_hidden(app: &mut App, eye: Vec3, at: Vec3) -> bool {
    let look = move |space: SpatialQuery, moving: Query<(), Moves>| {
        let way = at + Vec3::Y - eye;
        let stands = |it: Entity| !moving.contains(it);
        let Ok(to) = Dir3::new(way) else { return false };
        let filter = SpatialQueryFilter::default();
        space.cast_ray_predicate(eye, to, way.length(), true, &filter, &stands).is_some()
    };
    app.world_mut().run_system_once(look).unwrap_or(false)
}

/// Nope saw a taxi vanish in the middle of the street, on a ride along the main street.
#[test]
fn no_car_comes_or_goes_while_the_player_can_see_it() {
    let mut app = new_app(8);
    put_the_bike(&mut app, 3.0, 0.0);
    // The street fills at the start, before the picture opens.
    run(&mut app, 5);
    let mut before: Vec<(Entity, Option<Vec3>)> = Vec::new();
    let mut changes = 0;
    for step in 0..100 * STEPS_PER_SECOND {
        // There and back, at the speed of a quick rider.
        let along = step as f32 * 10.0 / STEPS_PER_SECOND as f32;
        let along = if along > 500.0 { 1_000.0 - along } else { along };
        put_the_bike(&mut app, 3.0, -along);
        app.update();
        let world = app.world_mut();
        let mut cars = world.query::<(Entity, &Car, &Transform)>();
        let now: Vec<_> = cars
            .iter(world)
            .map(|(car, it, place)| (car, it.is_here().then_some(place.translation)))
            .collect();
        for &(car, was) in &before {
            let is = now.iter().find(|it| it.0 == car).and_then(|it| it.1);
            let ((Some(at), None) | (None, Some(at))) = (was, is) else { continue };
            changes += 1;
            let eye = Vec3::new(3.0, 4.0, -along);
            let far = at.distance(eye);
            assert!(far > SHOWS || is_hidden(&mut app, eye, at), "{far} m away, at {at}");
        }
        before = now;
    }
    assert!(changes > 4, "only {changes} cars came or went");
}

#[test]
fn someone_sits_on_every_tricycle_that_drives() {
    let mut app = start(DRIVES.len() as u8, |app| _ = app.add_plugins(TricycleDriversPlugin));
    app.update();
    let world = app.world_mut();
    let mut people = world.query::<(&Model, &ChildOf)>();
    let mut cars = world.query::<(Entity, &Car)>();
    let mut count = |car, wanted: fn(&Model) -> bool| {
        people.iter(world).filter(|(who, on)| on.parent() == car && wanted(who)).count()
    };
    let mut open = 0;
    for (car, kind) in cars.iter(world).map(|(it, car)| (it, car.kind())) {
        use VehicleKind::{GoodsTricycle, Keke, SandTricycle, Tricycle};
        let expected = match kind {
            Keke => [1, 2],
            Tricycle | SandTricycle | GoodsTricycle => [1, 0],
            _ => [0, 0],
        };
        let drivers = count(car, |it| matches!(it, Model::Rider(_)));
        let passengers = count(car, |it| matches!(it, Model::Passenger(_)));
        assert_eq!([drivers, passengers], expected, "{kind:?}");
        open += drivers;
    }
    assert!(open >= 4, "{open}");
}

#[test]
fn the_bench_of_a_tricycle_is_empty_where_the_picture_has_few_triangles() {
    let mut app = start(DRIVES.len() as u8, |app| {
        app.add_plugins(TricycleDriversPlugin)
            .insert_resource(QualityChoice { tier: Quality::Low, platform: Platform::Computer });
    });
    app.update();
    let world = app.world_mut();
    let mut people = world.query::<&Model>();
    let count = |wanted: fn(&Model) -> bool, people: &mut QueryState<&Model>, world: &World| {
        people.iter(world).filter(|who| wanted(who)).count()
    };
    assert!(count(|who| matches!(who, Model::Rider(_)), &mut people, world) >= 4);
    assert_eq!(count(|who| matches!(who, Model::Passenger(_)), &mut people, world), 0);
}

#[test]
fn the_benches_follow_the_quality_that_the_player_picks_while_tricycles_drive() {
    let mut app = start(DRIVES.len() as u8, |app| {
        app.add_plugins(TricycleDriversPlugin)
            .insert_resource(QualityChoice { tier: Quality::High, platform: Platform::Computer });
    });
    app.update();
    let mut people = app.world_mut().query::<&Model>();
    let mut on_benches = |app: &App| {
        people.iter(app.world()).filter(|who| matches!(who, Model::Passenger(_))).count()
    };
    let all = on_benches(&app);
    assert!(all >= 2, "{all}");
    for (tier, expected) in [(Quality::Low, 0), (Quality::High, all)] {
        app.world_mut().resource_mut::<QualityChoice>().tier = tier;
        app.update();
        assert_eq!(on_benches(&app), expected, "{tier:?}");
    }
}
