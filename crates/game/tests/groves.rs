//! Rides a bike against a tree of a grove, and through its high grass, without a window.

use std::time::Duration;

use avian3d::prelude::LinearVelocity;
use benskin::{
    SimulationPlugin,
    bike::{self, Asked, Bike, Controls},
    ground::Shape,
    street,
    weather::Day,
};
use benskin_sim::{
    grass::Grass,
    grove::{Groves, Plant},
    map::Area,
    riding::TOP_SPEED,
    weather::{Sky, Weather},
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

/// How far in front of the tree the bike starts, in metres.
const RUN_UP: f32 = 12.0;

/// A tree of a grove with free ground on the way to it from the south, along `z`.
fn tree() -> Option<Plant> {
    let map = street::map();
    let groves = Groves::of(&map);
    let area = Area::around((0.0, -450.0), (28.0, 150.0));
    let trees = groves.trees(&area);
    let taken: Vec<_> = map.buildings().into_iter().map(|it| it.area).collect();
    let is_free = |tree: &&Plant| {
        (0..=14u8).all(|step| {
            let at = (tree.at.0, tree.at.1 + 1.0 + f32::from(step));
            let far = |other: &Plant| (other.at.0 - at.0).hypot(other.at.1 - at.1) > 1.2;
            taken.iter().all(|it| it.distance(at.0, at.1) > 1.5)
                && map.objects().iter().all(|it| (it.at.0 - at.0).hypot(it.at.1 - at.1) > 1.5)
                && trees.iter().filter(|it| it != tree).all(far)
        })
    };
    trees.iter().filter(|it| it.trunk().is_some()).find(is_free).copied()
}

#[test]
fn a_trunk_stops_a_bike() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    app.update();
    let tree = tree().expect("a tree with a free way");
    let (x, z) = (tree.at.0, tree.at.1 + RUN_UP);
    let height = app.world().resource::<Shape>().0.height(x, z) + bike::SIZE.y / 2.0 + 0.05;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    let mut bike = bikes.single_mut(world).expect("one bike");
    // A bike without a turn looks towards the lowest `z`.
    *bike = Transform::from_xyz(x, height, z);
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    let mut closest = f32::MAX;
    for _ in 0..64 * 6 {
        app.update();
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
        let at = bikes.single(world).expect("one bike").translation;
        closest = closest.min(Vec2::new(at.x, at.z).distance(tree.at.into()));
        assert!(at.z > tree.at.1 || (at.x - tree.at.0).abs() > 0.3, "it went through {tree:?}");
    }
    assert!(closest < 2.0, "it stopped {closest} m before {tree:?}");
}

/// A place in high grass where a bike can ride 40 metres towards the lowest `z`.
fn meadow() -> Option<(f32, f32)> {
    let map = street::map();
    let grass = Grass::of(&map).within(&Area::around((0.0, -450.0), (60.0, 200.0)));
    let trees = grass.groves().trees(&Area::around((0.0, -450.0), (60.0, 200.0)));
    let is_free = |&(x, z): &(f32, f32)| {
        (0..=40u8).map(|step| z - f32::from(step)).all(|z| {
            grass.thickness(x, z) > 0.6
                && trees.iter().all(|it| (it.at.0 - x).hypot(it.at.1 - z) > 1.5)
        })
    };
    let places = (0..120u8).flat_map(|column| {
        (0..90u8).map(move |row| (f32::from(column) - 60.0, f32::from(row) * 4.0 - 610.0))
    });
    places.into_iter().find(is_free)
}

/// The fastest a bike goes in seven seconds from this place, towards the lowest `z`. The player holds
/// the throttle, or another rider asks for the top speed.
fn fastest((x, z): (f32, f32), asked: Option<Asked>) -> f32 {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Day::under(Sky::always(Weather::Dry)));
    app.finish();
    app.cleanup();
    app.update();
    let height = app.world().resource::<Shape>().0.height(x, z) + bike::SIZE.y / 2.0 + 0.05;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(Entity, &mut Transform), With<Bike>>();
    let Ok((bike, mut place)) = bikes.single_mut(world) else { unreachable!("not one bike") };
    *place = Transform::from_xyz(x, height, z);
    // Any bike that is asked for a speed rides like the others.
    if let Some(asked) = asked {
        world.entity_mut(bike).insert(asked);
    }
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    let speeds = (0..64 * 7).map(|_| {
        app.update();
        app.world().get::<LinearVelocity>(bike).map_or(0.0, |velocity| velocity.xz().length())
    });
    speeds.fold(0.0, f32::max)
}

#[test]
fn every_bike_is_much_slower_in_high_grass_than_on_the_road() {
    let meadow = meadow().expect("40 metres of high grass without a tree");
    let other = Asked { speed: TOP_SPEED, brakes: false, steer: 0.0 };
    // The bike of another rider pulls harder, so it is a little faster where the grass is thinner.
    for (asked, most) in [(None, 0.6), (Some(other), 0.7)] {
        let (road, grass) = (fastest((1.0, 0.0), asked), fastest(meadow, asked));
        println!("{road} m/s on the road, {grass} m/s in the grass, for {asked:?}");
        assert!(grass > 5.0 && grass < most * road, "{grass} m/s, {road} m/s on the road");
    }
}
