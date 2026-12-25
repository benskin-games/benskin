//! Rides a bike against a tree of a grove, without a window.

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    ground::Shape,
    street,
};
use benskin_sim::{
    grove::{Groves, Plant},
    map::Area,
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
