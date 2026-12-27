//! Rides over the boardwalks of the town on the lake and falls into its water, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    deep_water::Sinks,
    street, travel,
};
use benskin_sim::{
    clutter::clutter,
    map::{Lot, Map},
    region::Region,
    water::{Bridge, Deck, DeckKind},
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

fn town() -> Map {
    Map::of(Region::LakeTown, street::SEED)
}

/// The town with the bike on the planks at this place, which looks this way and rides at full throttle.
fn riding(from: Vec2, ahead: Vec2) -> App {
    let mut app = App::new();
    travel::start_on(&mut app, Region::LakeTown);
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    let Ok(mut bike) = bikes.single_mut(world) else { unreachable!("there is one bike") };
    *bike = Transform::from_xyz(from.x, Bridge::HEIGHT + bike::SIZE.y / 2.0 + 0.05, from.y)
        .with_rotation(Quat::from_rotation_y(f32::atan2(-ahead.x, -ahead.y)));
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    app
}

/// Where the bike is in each frame, how fast, and whether it sinks.
fn ride(app: &mut App, frames: u32) -> Vec<(Vec3, f32, bool)> {
    let ride = |_| {
        app.update();
        let world = app.world_mut();
        let mut bikes =
            world.query_filtered::<(&Transform, &LinearVelocity, Has<Sinks>), With<Bike>>();
        let Ok((bike, velocity, sinks)) = bikes.single(world) else {
            unreachable!("there is one bike")
        };
        (bike.translation, velocity.xz().length(), sinks)
    };
    (0..frames).map(ride).collect()
}

/// The boardwalks over deep water, the longest first.
fn walks(map: &Map) -> Vec<Deck> {
    let is_wet = |deck: &&Deck| {
        let (x, z) = deck.area.middle();
        deck.kind == DeckKind::Walk && map.waters.depth(x, z) > 1.0
    };
    let mut walks: Vec<Deck> = map.waters.decks().iter().filter(is_wet).copied().collect();
    walks.sort_by(|one, other| other.area.size().0.total_cmp(&one.area.size().0));
    walks
}

#[test]
fn a_bike_rides_along_the_boardwalks_without_a_bump() {
    let map = town();
    for walk in walks(&map).iter().take(3) {
        let (middle, ahead) = (Vec2::from(walk.area.middle()), Vec2::from(walk.area.ahead()));
        let long = walk.area.size().0;
        let mut app = riding(middle - ahead * (long / 2.0 - 2.0), ahead);
        let places = ride(&mut app, 700);
        let is_on_it = |at: Vec3| walk.area.contains(at.x, at.z);
        // The first frames set the bike down on its wheels.
        let on_it: Vec<_> = places.iter().skip(20).take_while(|it| is_on_it(it.0)).collect();
        let way = on_it.last().unwrap().0.distance(on_it[0].0);
        assert!(way > long * 0.6, "{way} m of {long} m");
        for (at, _, sinks) in &on_it {
            let above = at.y - bike::SIZE.y / 2.0 - Bridge::HEIGHT;
            assert!(above.abs() < 0.1 && !sinks, "{above} m above the planks at {at}");
        }
        let fastest = on_it.iter().map(|it| it.1).fold(0.0, f32::max);
        assert!(fastest > 5.0, "{fastest} m/s");
    }
}

#[test]
fn who_rides_over_the_edge_falls_into_the_lake_and_is_back_on_the_planks() {
    let map = town();
    let mut things: Vec<Lot> = map.buildings().iter().map(|it| it.area).collect();
    things.extend(clutter(&map).iter().map(|it| it.area));
    let start = walks(&map).into_iter().find_map(|walk| {
        let (middle, ahead) = (Vec2::from(walk.area.middle()), Vec2::from(walk.area.ahead()));
        let edge = walk.area.size().1 / 2.0;
        let mut ways = [ahead.perp(), -ahead.perp()].into_iter();
        let is_open = |out: &Vec2| {
            (1..=8_u8).all(|step| {
                let at = middle + *out * (edge + f32::from(step));
                map.waters.depth(at.x, at.y) > 1.0
                    && !map.waters.has_a_deck_at(at.x, at.y)
                    && things.iter().all(|it| it.distance(at.x, at.y) > 1.5)
            })
        };
        ways.find(is_open).map(|out| (middle, out))
    });
    let (middle, out) = start.expect("a boardwalk with open water beside it");
    let places = ride(&mut riding(middle, out), 800);
    let sinks = places.iter().position(|it| it.2).expect("the lake does not take the bike");
    let fell = places[sinks].0;
    assert!(!map.waters.has_a_deck_at(fell.x, fell.z), "it sinks on the planks at {fell}");
    let back = places[sinks..].iter().find(|it| !it.2).expect("it never comes back").0;
    assert!(map.waters.has_a_deck_at(back.x, back.z), "it comes back into the water at {back}");
    assert!(back.y > Bridge::HEIGHT, "under the planks at {back}");
}
