//! Rides into the low wires of the lanes without a window.

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    ground::Shape,
    power::Power,
};
use benskin_sim::power::CableKind;
use bevy::{prelude::*, time::TimeUpdateStrategy};

/// From the pole of a low wire to the side of the lane that it closes, and to the free side.
const CLOSED: f32 = 8.1;
const FREE: f32 = 4.0;

fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn place(app: &mut App) -> Vec3 {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
    bikes.single(world).map(|it| it.translation).unwrap_or_default()
}

fn put(app: &mut App, place: Transform) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    bikes.iter_mut(world).for_each(|mut bike| *bike = place);
}

/// How far the driver gets beyond the wire at this pole, this far from the pole.
fn beyond(app: &mut App, pole: usize, aside: f32) -> f32 {
    let (at, towards) = {
        let pole = &app.world().resource::<Power>().network.poles[pole];
        (Vec2::from(pole.at), Vec2::from(pole.towards))
    };
    let ahead = towards.perp();
    let start = at + towards * aside - ahead * 10.0;
    let y = app.world().resource::<Shape>().0.height(start.x, start.y) + bike::SIZE.y / 2.0 + 0.05;
    let there = Transform::from_xyz(start.x, y, start.y);
    put(app, there.looking_to(Vec3::new(ahead.x, 0.0, ahead.y), Vec3::Y));
    app.insert_resource(Controls { throttle: 0.7, ..default() });
    let mut furthest = f32::MIN;
    for _ in 0..400 {
        app.update();
        furthest = furthest.max((place(app).xz() - at).dot(ahead));
    }
    furthest
}

#[test]
fn a_low_wire_stops_the_bike_and_the_way_beside_its_pole_is_free() {
    let app = new_app();
    let network = &app.world().resource::<Power>().network;
    let lows = network.cables.iter().filter(|it| it.kind == CableKind::Low);
    let some: Vec<usize> = lows.step_by(5).map(|it| it.from).collect();
    assert!(some.len() > 2);
    for pole in some {
        let closed = beyond(&mut new_app(), pole, CLOSED);
        assert!(closed < 4.2, "the driver gets {closed} m beyond the wire of pole {pole}");
        let free = beyond(&mut new_app(), pole, FREE);
        assert!(free > 20.0, "the driver gets only {free} m beyond pole {pole}");
    }
}
