//! Lets cars turn where a large road ends, and meet other cars, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::Bike,
    cars::{Car, Cars, CarsPlugin, put},
    ground::Town,
    travel,
};
use benskin_sim::{
    cars::{Lane, lanes},
    region::Region,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const STEPS_PER_SECOND: u32 = 64;
/// The player hangs so high over the road that no car sees the bike, in metres.
const HIGH_UP: f32 = 60.0;

/// So many cars on this map, and nobody else.
fn start(region: Region, count: u8) -> (App, Vec<Lane>) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, CarsPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Cars { count, ..default() });
    travel::start_on(&mut app, region);
    app.finish();
    app.cleanup();
    app.update();
    let lanes = lanes(&app.world().resource::<Town>().0);
    (app, lanes)
}

fn cars(app: &mut App) -> Vec<(Entity, Vec3, f32)> {
    let world = app.world_mut();
    let mut cars = world.query::<(Entity, &Car, &Transform)>();
    cars.iter(world).map(|(it, car, place)| (it, place.translation, car.kind().size().0)).collect()
}

/// One step, with the player over this place.
fn step(app: &mut App, player: Vec2) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        (place.translation, velocity.0) = (Vec3::new(player.x, HIGH_UP, player.y), Vec3::ZERO);
    }
    app.update();
}

/// The last place along a lane where cars drive.
fn end(lane: &Lane) -> Option<f32> {
    let mut places = (-4_000..4_000_i16).map(f32::from).filter(|it| lane.goes_on(*it));
    if lane.towards > 0.0 { places.next_back() } else { places.next() }
}

/// It stopped for ever for a parked car or for the rail of a bridge beside its way, and so did everybody
/// behind it.
#[test]
fn a_car_gets_through_the_bend_at_the_end_of_every_road() {
    for region in [Region::LakeTown, Region::MarketTown, Region::LargeTown] {
        let (mut app, lanes) = start(region, 1);
        for (number, lane) in lanes.iter().enumerate() {
            let last = end(lane).unwrap();
            // Behind a gate, a car is so far away that it goes before the end of its road.
            let (x, z) = lane.at(last);
            if !app.world().resource::<Town>().0.has_ground(x, z) {
                continue;
            }
            let from = last - lane.towards * 40.0;
            let player = Vec2::from(lane.at(from));
            step(&mut app, player);
            let (car, ..) = cars(&mut app)[0];
            put(&mut app.world_mut().entity_mut(car), lane.clone(), from);
            let mut stood = 0;
            for _ in 0..25 * STEPS_PER_SECOND {
                step(&mut app, player);
                let is_slow =
                    app.world().get::<Car>(car).is_some_and(|it| it.is_here() && it.speed() < 0.1);
                stood = if is_slow { stood + 1 } else { 0 };
            }
            let at = cars(&mut app)[0].1;
            assert!(stood < 5 * STEPS_PER_SECOND, "{region:?}, lane {number}: it stands at {at}");
        }
    }
}

/// Two cars that came onto a road at the same place drove on inside each other.
#[test]
fn two_cars_that_touch_come_apart() {
    let (mut app, lanes) = start(Region::LargeTown, 2);
    let (lane, player) = (&lanes[0], Vec2::from(lanes[0].at(-60.0)));
    step(&mut app, player);
    for ((car, ..), along) in cars(&mut app).into_iter().zip([-60.0, -59.0]) {
        put(&mut app.world_mut().entity_mut(car), lane.clone(), along);
    }
    (0..8 * STEPS_PER_SECOND).for_each(|_| step(&mut app, player));
    let two = cars(&mut app);
    let (apart, long) = (two[0].1.distance(two[1].1), (two[0].2 + two[1].2) / 2.0);
    assert!(apart > long, "{apart} m between the middles of two cars {long} m long");
}

/// Each stood in the way of the other one, and both waited for ever.
#[test]
fn two_cars_that_block_each_other_do_not_wait_for_ever() {
    let (mut app, lanes) = start(Region::LargeTown, 2);
    let ways = [(0, 2), (0, 3), (1, 2), (1, 3)];
    for ((first, second), before) in
        ways.into_iter().flat_map(|it| [2.0, 3.0, 4.0].map(|before| (it, before)))
    {
        // Where another road crosses the main street.
        let (one, other) = (&lanes[first], &lanes[second]);
        let far = |along: &f32| other.locate(one.at(*along)).1;
        let places = (-1_000..1_000_i16).map(|it| f32::from(it) / 4.0);
        let along = places.filter(|it| one.goes_on(*it)).min_by(|a, b| far(a).total_cmp(&far(b)));
        let along = along.unwrap();
        let there = other.locate(one.at(along)).0;
        let player = Vec2::from(one.at(along));
        step(&mut app, player);
        let both = [(one, along), (other, there)];
        for ((car, ..), (lane, along)) in cars(&mut app).into_iter().zip(both) {
            let start = along - lane.towards * before;
            put(&mut app.world_mut().entity_mut(car), lane.clone(), start);
        }
        (0..20 * STEPS_PER_SECOND).for_each(|_| step(&mut app, player));
        let left = cars(&mut app).iter().map(|it| it.1.xz().distance(player)).fold(99.0, f32::min);
        let place = format!("lanes {first} and {second}, {before} m before the crossing");
        assert!(left > 15.0, "one still stands {left} m from it: {place}");
    }
}
