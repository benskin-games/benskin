//! Rides into every kind of vehicle, from each side, slowly and with the turbo: none lets the bike through.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    cars::{Car, Cars, CarsPlugin, put},
    ground::{Ground, Shape, Town},
    knock::Knocked,
    parts::Damage,
    police::{Check, PolicePlugin, ServiceCar},
    town::Parked,
};
use benskin_sim::{
    cars::{DRIVES, Lane, lanes},
    checkpoint::Officer,
    map::VehicleKind,
    relief::Relief,
    riding::TOP_SPEED,
    turbo::TOP_SPEED as WITH_THE_TURBO,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

/// Slow, fast and with the turbo, in metres per second.
const SPEEDS: [f32; 3] = [4.0, TOP_SPEED, WITH_THE_TURBO];
/// A bike whose middle never came this close to the vehicle did not reach it, in metres.
const TOUCHES: f32 = 2.0;
/// Where the bike comes from, seen from the vehicle: its front looks towards `+z`.
const SIDES: [Vec3; 4] = [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X];
/// Everything else that stands this near a vehicle goes away before the test, in metres.
const CLEARED: f32 = 25.0;
/// The line of the police check.
const LINE: f32 = -60.0;
/// Free way between the two at the start, in metres.
const GAP: f32 = 4.0;
/// The middle of a bike stays outside. The physics lets a fast one in for a moment, by less than
/// this, in metres.
const OUTSIDE: f32 = -0.2;

/// The town with this many frames in a second.
fn town(frames: u32) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, CarsPlugin, PolicePlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1) / frames));
    // The game shows the cars between two steps.
    app.register_required_components::<Car, TransformInterpolation>();
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn run(app: &mut App, frames: u32, seconds: f32) {
    (0..(seconds * frames as f32) as u32).for_each(|_| app.update());
}

fn put_the_bike(app: &mut App, at: Vec3, ahead: Vec3, speed: f32) {
    let world = app.world_mut();
    let height = world.resource::<Shape>().0.height(at.x, at.z) + 0.55;
    let turned = Quat::from_rotation_y((-ahead.x).atan2(-ahead.z));
    let place = Transform::from_translation(at.with_y(height)).with_rotation(turned);
    let Ok(bike) = world.query_filtered::<Entity, With<Bike>>().single(world) else { return };
    world
        .entity_mut(bike)
        .insert((place, LinearVelocity(ahead * speed), AngularVelocity::ZERO, Damage::default()))
        .remove::<Knocked>();
    world.resource_mut::<Controls>().throttle = if speed > 0.0 { 1.0 } else { 0.0 };
}

/// Where a vehicle is now, also when it stands with a police check.
fn world_place(app: &App, vehicle: Entity) -> Transform {
    let place = |it: Entity| app.world().get::<Transform>(it).copied().unwrap_or_default();
    match app.world().get::<ChildOf>(vehicle) {
        Some(check) => place(check.parent()) * place(vehicle),
        None => place(vehicle),
    }
}

/// How close the middle of the bike comes to the outside of a vehicle. Below 0 it is in it. A bike
/// that never reached it proves nothing, so it counts as the worst.
fn closest(app: &mut App, frames: u32, vehicle: Entity, kind: VehicleKind) -> f32 {
    let (length, width, height) = kind.size();
    let mut closest = f32::MAX;
    for _ in 0..3 * frames {
        app.update();
        let place = world_place(app, vehicle);
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
        let Ok(bike) = bikes.single(world) else { continue };
        let there = place.rotation.inverse() * (bike.translation - place.translation);
        if there.y < height {
            let out = (there.x.abs() - width / 2.0).max(there.z.abs() - length / 2.0);
            closest = closest.min(out);
        }
    }
    if closest < TOUCHES { closest } else { f32::MIN }
}

/// Rides into a vehicle that stands or drives here from this side.
fn ride_into(app: &mut App, frames: u32, it: (Entity, VehicleKind), side: Vec3, speed: f32) -> f32 {
    let place = world_place(app, it.0);
    let (length, width, _) = it.1.size();
    let from = side * (Vec3::new(width, 0.0, length) / 2.0 + GAP);
    let away = (place.rotation * side).with_y(0.0).normalize();
    let start = place.transform_point(from * side.abs());
    // The game first forgets the last crash.
    put_the_bike(app, start, -away, 0.0);
    run(app, frames, 0.1);
    put_the_bike(app, start, -away, speed);
    closest(app, frames, it.0, it.1)
}

/// Takes away the houses, stalls and other vehicles around this one, so that the bike reaches it.
fn clear_around(app: &mut App, vehicle: Entity) {
    let middle = world_place(app, vehicle).translation;
    let world = app.world_mut();
    let mut solids = world.query_filtered::<(Entity, &Transform, &RigidBody), Without<Ground>>();
    let is_in_the_way = |it: &(Entity, &Transform, &RigidBody)| {
        *it.2 == RigidBody::Static && it.0 != vehicle && it.1.translation.distance(middle) < CLEARED
    };
    let gone: Vec<_> = solids.iter(world).filter(is_in_the_way).map(|it| it.0).collect();
    gone.into_iter().for_each(|it| {
        world.despawn(it);
    });
}

/// A car that comes onto a lane in the next step of the game.
#[derive(Resource, Default)]
struct Comes(Option<(Entity, Lane, f32)>);

/// As the game does it, for only a step of the game can move what is shown between two steps. The
/// other cars go far away, so that none is in the way.
fn come(mut commands: Commands, mut comes: ResMut<Comes>, all: Query<Entity, With<Car>>) {
    if let Some((car, lane, along)) = comes.0.take() {
        for other in all.iter().filter(|other| *other != car) {
            let lane = lane.clone();
            commands.entity(other).queue(move |mut car: EntityWorldMut| put(&mut car, lane, 2e3));
        }
        commands.entity(car).queue(move |mut car: EntityWorldMut| put(&mut car, lane, along));
    }
}

/// Every kind of car that drives, from each side and at each speed.
fn ride_into_cars(frames: u32) {
    let mut app = town(frames);
    app.init_resource::<Comes>().add_systems(FixedFirst, come);
    // One of each that drives.
    app.insert_resource(Cars { count: DRIVES.len() as u8, ..default() });
    run(&mut app, frames, 0.1);
    let lane = lanes(&app.world().resource::<Town>().0)[0].clone();
    let along = -60.0 * lane.towards;
    let (x, z) = lane.at(along);
    let world = app.world_mut();
    let mut cars: Vec<(Entity, VehicleKind)> = Vec::new();
    for (it, car) in world.query::<(Entity, &Car)>().iter(world) {
        if cars.iter().all(|known| known.1 != car.kind()) {
            cars.push((it, car.kind()));
        }
    }
    let first = |number: usize| &DRIVES[..number];
    let repeats = |number: &usize| first(*number).contains(&DRIVES[*number]);
    assert_eq!(cars.len(), (0..DRIVES.len()).filter(|it| !repeats(it)).count());
    let mut through = Vec::new();
    for (car, side) in cars.into_iter().flat_map(|car| SIDES.map(|side| (car, side))) {
        for speed in SPEEDS {
            put_the_bike(&mut app, Vec3::new(x + 15.0, 0.0, z), Vec3::NEG_Z, 0.0);
            app.insert_resource(Comes(Some((car.0, lane.clone(), along))));
            run(&mut app, frames, 0.1);
            clear_around(&mut app, car.0);
            let out = ride_into(&mut app, frames, car, side, speed);
            // A slow bike does not catch up with a car.
            let is_left_behind = speed < TOP_SPEED && out == f32::MIN;
            if out < OUTSIDE && !is_left_behind {
                through.push(format!("{:?} from {side} at {speed} m/s: {out}", car.1));
            }
        }
    }
    assert!(through.is_empty(), "{through:#?}");
}

#[test]
fn a_car_that_drives_stops_the_bike() {
    ride_into_cars(64);
}

#[test]
fn a_car_that_drives_stops_the_bike_on_a_fast_screen() {
    ride_into_cars(200);
}

/// A third of the kinds, so that the three tests run at once.
fn ride_into_parked(first: usize) {
    const FRAMES: u32 = 64;
    let mut app = town(FRAMES);
    let all = app.world().resource::<Town>().0.vehicles();
    let mut through = Vec::new();
    for it in VehicleKind::ALL
        .iter()
        .skip(first)
        .step_by(3)
        .filter_map(|kind| all.iter().find(|it| it.kind == *kind))
    {
        let (x, z) = it.area.middle();
        put_the_bike(&mut app, Vec3::new(x + 8.0, 0.0, z), Vec3::NEG_Z, 0.0);
        // The town around the bike comes little by little.
        run(&mut app, FRAMES, 4.0);
        let world = app.world_mut();
        let mut parked = world.query_filtered::<(Entity, &Transform), With<Parked>>();
        let is_here = |place: &Transform| place.translation.xz().distance(Vec2::new(x, z)) < 0.1;
        let here = parked.iter(world).find(|(_, place)| is_here(place)).map(|it| it.0);
        let Some(here) = here else {
            through.push(format!("no {:?} stands at {x}, {z}", it.kind));
            continue;
        };
        clear_around(&mut app, here);
        for (side, speed) in SIDES.into_iter().flat_map(|side| SPEEDS.map(|speed| (side, speed))) {
            let out = ride_into(&mut app, FRAMES, (here, it.kind), side, speed);
            if out < OUTSIDE {
                through.push(format!("{:?} from {side} at {speed} m/s: {out}", it.kind));
            }
        }
    }
    assert!(through.is_empty(), "{through:#?}");
}

#[test]
fn a_parked_vehicle_stops_the_bike() {
    ride_into_parked(0);
}

#[test]
fn a_second_third_of_the_parked_vehicles_stops_the_bike() {
    ride_into_parked(1);
}

#[test]
fn the_last_third_of_the_parked_vehicles_stops_the_bike() {
    ride_into_parked(2);
}

#[test]
fn the_car_of_the_police_stops_the_bike() {
    const FRAMES: u32 = 64;
    let mut app = town(FRAMES);
    // Open ground, where no house is in the way.
    app.insert_resource(Shape(Relief::flat()));
    let check = Check::new(Officer::Honest, 1.0);
    app.world_mut().spawn((check, Transform::from_xyz(0.0, 0.0, LINE)));
    app.update();
    let world = app.world_mut();
    let car = world.query_filtered::<Entity, With<ServiceCar>>().single(world).unwrap();
    let mut through = Vec::new();
    for (side, speed) in SIDES.into_iter().flat_map(|side| SPEEDS.map(|speed| (side, speed))) {
        // It is as large as an old car.
        let out = ride_into(&mut app, FRAMES, (car, VehicleKind::Car), side, speed);
        if out < OUTSIDE {
            through.push(format!("from {side} at {speed} m/s: {out}"));
        }
    }
    assert!(through.is_empty(), "{through:#?}");
}

#[test]
fn only_an_honest_officer_comes_with_a_car_and_it_leaves_with_the_check() {
    let mut app = town(64);
    for (officer, cars) in [(Officer::Honest, 1), (Officer::Corrupt, 0), (Officer::Impostor, 0)] {
        let place = Transform::from_xyz(0.0, 0.0, LINE);
        let check = app.world_mut().spawn((Check::new(officer, 1.0), place)).id();
        let world = app.world_mut();
        let mut all = world.query::<&ServiceCar>();
        assert_eq!(all.iter(world).count(), cars, "{officer:?}");
        world.despawn(check);
        assert_eq!(all.iter(world).count(), 0, "{officer:?}");
    }
}
