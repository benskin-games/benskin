//! Rides over the bridges, through the brook and into deep water, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Controls},
    bike_motion::OnStand,
    deep_water::{LastSafe, Sinks},
    ground::{Shape, Town},
    on_foot::{ChangeSeat, OnFoot},
    street, travel,
    weather::Day,
};
use benskin_sim::{
    grove::{Groves, Plant},
    map::Area,
    region::Region,
    water::{Bridge, BridgeKind, LEVEL, Quay, Waters},
    weather::Sky,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

fn waters() -> Waters {
    street::map().waters
}

/// The street with the bike at this place, which looks this way and rides at full throttle.
fn riding(from: Vec2, ahead: Vec2) -> App {
    riding_on(Region::LargeTown, from, ahead)
}

fn riding_on(region: Region, from: Vec2, ahead: Vec2) -> App {
    let mut app = App::new();
    travel::start_on(&mut app, region);
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    app.update();
    let height = app.world().resource::<Shape>().0.height(from.x, from.y);
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    let Ok(mut bike) = bikes.single_mut(world) else { unreachable!("there is one bike") };
    *bike = Transform::from_xyz(from.x, height + bike::SIZE.y / 2.0 + 0.05, from.y)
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

#[test]
fn a_bike_rides_over_each_kind_of_bridge() {
    let waters = waters();
    for kind in BridgeKind::ALL {
        let bridge = waters.bridges.iter().find(|bridge| bridge.kind == kind).unwrap();
        let start = Vec2::from(bridge.point(-bridge.half_length - 6.0, 0.0));
        let mut app = riding(start, bridge.ahead.into());
        let places = ride(&mut app, 400);
        let along = |at: Vec3| (at.xz() - Vec2::from(bridge.at)).dot(bridge.ahead.into());
        let over: Vec<_> = places.iter().filter(|it| along(it.0).abs() < 1.0).collect();
        assert!(!over.is_empty(), "the bike never reaches the middle of {bridge:?}");
        for (at, ..) in over {
            let above = at.y - bike::SIZE.y / 2.0 - Bridge::HEIGHT;
            assert!(above.abs() < 0.2, "{above} m above {bridge:?}");
        }
        assert!(places.iter().any(|it| along(it.0) > bridge.half_length + 1.0), "{bridge:?}");
        assert!(!places.iter().any(|it| it.2), "the bike sinks on {bridge:?}");
    }
}

/// The middle of a river far from its bridges and from its ends, and the way across.
fn a_place_on(waters: &Waters, river: usize) -> (Vec2, Vec2) {
    let points = waters.rivers[river].points();
    // The bike starts beyond the bank.
    let far = waters.rivers[river].reach().max(8.0) + 4.0;
    let map = street::map();
    // Trees stand on the banks too.
    let groves = Groves::of(&map);
    let is_free = |at: Vec2, across: Vec2| {
        let trees = groves.trees(&Area::around(at.into(), (far + 2.0, far + 2.0)));
        let on_the_way = |tree: &Plant| {
            let tree = Vec2::from(tree.at) - at;
            tree.perp_dot(across).abs() < 1.5 && tree.dot(across) < 12.0
        };
        !trees.iter().any(on_the_way)
            && (-far as i8..=12).all(|step| {
                let at = at + across * f32::from(step);
                map.has_ground(at.x, at.y)
                    && map.buildings().iter().all(|it| it.area.distance(at.x, at.y) > 2.0)
                    && map.objects().iter().all(|it| at.distance(it.at.into()) > 2.0)
                    && map.vehicles().iter().all(|it| it.area.distance(at.x, at.y) > 2.0)
            })
    };
    let mut places = points.windows(2).flat_map(|ends| {
        let (from, to) = (Vec2::from(ends[0]), Vec2::from(ends[1]));
        let across = (to - from).normalize().perp();
        [across, -across].map(|across| (from.midpoint(to), across))
    });
    let far_from_bridges =
        |at: Vec2| waters.bridges.iter().all(|it| at.distance(it.at.into()) > 40.0);
    // The sea holds a river back where it ends.
    let far_from_the_sea = |at: Vec2| waters.out_at_sea(at.x, at.y) < -60.0;
    let place = places
        .find(|&(at, across)| far_from_bridges(at) && far_from_the_sea(at) && is_free(at, across));
    let Some(place) = place else { unreachable!("something stands all along river {river}") };
    place
}

#[test]
fn deep_water_takes_the_bike_and_gives_it_back_on_the_bank() {
    let waters = waters();
    for river in waters.rivers.iter().enumerate().filter(|(_, it)| !it.is_shallow()) {
        let (at, across) = a_place_on(&waters, river.0);
        let mut app = riding(at - across * (river.1.reach() + 3.0), across);
        let places = ride(&mut app, 800);
        let sinks = places.iter().position(|it| it.2);
        let sinks = sinks.unwrap_or_else(|| panic!("river {} does not take the bike", river.0));
        let back = places[sinks..].iter().find(|it| !it.2).expect("it never comes back").0;
        assert!(waters.depth(back.x, back.z) == 0.0, "it comes back into the water at {back}");
        assert!((back.xz() - at).dot(across) < 0.0, "it comes back on the other bank");
        assert!(back.y > LEVEL, "under the water at {back}");
    }
}

#[test]
fn a_bike_rides_slowly_through_the_brook() {
    let waters = waters();
    let brook = waters.rivers.iter().position(benskin_sim::water::River::is_shallow).unwrap();
    let (at, across) = a_place_on(&waters, brook);
    let mut app = riding(at - across * 8.0, across);
    let places = ride(&mut app, 500);
    assert!(!places.iter().any(|it| it.2), "the brook is no deep water");
    let far = places.iter().map(|it| (it.0.xz() - at).dot(across)).fold(f32::MIN, f32::max);
    assert!(far > 5.0, "the bike only comes {far} m past the middle");
}

#[test]
fn after_a_torrential_rain_the_brook_takes_the_bike() {
    let waters = waters();
    let brook = waters.rivers.iter().position(benskin_sim::water::River::is_shallow).unwrap();
    let (at, across) = a_place_on(&waters, brook);
    let mut app = riding(at - across * 8.0, across);
    app.insert_resource(Day::under(Sky::just_after_rain(1.0)));
    let places = ride(&mut app, 500);
    let sinks = places.iter().position(|it| it.2).expect("the brook does not take the bike");
    let back = places[sinks..].iter().find(|it| !it.2).expect("it never comes back").0;
    assert!((back.xz() - at).dot(across) < 0.0, "it comes back on the other bank");
}

#[test]
fn the_current_carries_the_bike_down_the_large_river() {
    let waters = waters();
    let (at, across) = a_place_on(&waters, 0);
    let mut app = riding(at - across * (waters.rivers[0].reach() + 3.0), across);
    app.insert_resource(Day::under(Sky::just_after_rain(1.0)));
    let places = ride(&mut app, 500);
    let sinks: Vec<_> = places.iter().skip_while(|it| !it.2).take_while(|it| it.2).collect();
    let (first, last) = (sinks.first().expect("it never sinks").0, sinks[sinks.len() - 1].0);
    let down: Vec2 = waters.flow(at.x, at.y).into();
    let drifts = (last.xz() - first.xz()).dot(down);
    assert!((0.5..5.0).contains(&drifts), "{drifts} m");
}

#[test]
fn a_bike_rides_onto_the_quay_and_its_edge_stops_it() {
    let quay = waters().quays[0];
    // Between a truck and the crane.
    let x = quay.area.low.0 + 37.0;
    let mut app = riding(Vec2::new(x, quay.area.low.1 - 12.0), Vec2::Y);
    let places = ride(&mut app, 600);
    assert!(!places.iter().any(|it| it.2), "the bike falls into the sea");
    let far = places.iter().map(|it| it.0.z).fold(f32::MIN, f32::max);
    assert!(far > quay.deck().high.1 - 2.0, "the bike only comes to {far}");
    for (at, ..) in places.iter().filter(|it| it.0.z > quay.area.low.1 + 2.0) {
        let above = at.y - bike::SIZE.y / 2.0 - Quay::HEIGHT;
        assert!(above.abs() < 0.3, "{above} m above the quay at {at}");
    }
}

/// Puts the bike on the bed of a river, as someone who was nowhere safe on this map yet.
fn sink_at(app: &mut App, at: Vec2) {
    let bed = app.world().resource::<Shape>().0.ground(at.x, at.y);
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LastSafe), With<Bike>>();
    let Ok((mut bike, mut safe)) = bikes.single_mut(world) else { unreachable!("one bike") };
    bike.translation = Vec3::new(at.x, bed + bike::SIZE.y / 2.0 + 0.05, at.y);
    *safe = LastSafe::default();
}

/// Everyone gets out of each deep river of this map, wherever they come into it.
fn nobody_stays_in_the_rivers_of(region: Region) {
    let mut app = riding_on(region, Vec2::ZERO, Vec2::Y);
    app.insert_resource(Controls::default());
    let map = app.world().resource::<Town>().0.shown().clone();
    let waters = &map.waters;
    for river in waters.rivers.iter().filter(|it| !it.is_shallow()) {
        let points = river.points();
        // Behind a gate, the next map would take over.
        let is_deep = |at: &&(f32, f32)| {
            map.alone().has_ground(at.0, at.1)
                && waters.depth(at.0, at.1) > 1.0
                && waters.bridges.iter().all(|it| Vec2::from(it.at).distance((**at).into()) > 20.0)
        };
        let deep: Vec<_> = points.iter().filter(is_deep).collect();
        for &&at in deep.iter().step_by((deep.len() / 3).max(1)) {
            sink_at(&mut app, at.into());
            let places = ride(&mut app, 200);
            assert!(places.iter().any(|it| it.2), "the river does not take the bike at {at:?}");
            let (here, _, sinks) = places[places.len() - 1];
            let is_dry = !waters.is_near(here.x, here.z, 1.0);
            assert!(is_dry && !sinks, "{region:?}: from {at:?}, the bike is still at {here}");
            assert!(map.has_ground(here.x, here.z), "{region:?}: off the map at {here}");
        }
    }
}

#[test]
fn nobody_stays_in_a_river_of_the_towns() {
    for region in [Region::LargeTown, Region::MountainTown, Region::MarketTown] {
        nobody_stays_in_the_rivers_of(region);
    }
}

#[test]
fn nobody_stays_in_a_river_between_the_towns() {
    for region in [Region::FirstRoad, Region::SecondRoad, Region::ForestVillage] {
        nobody_stays_in_the_rivers_of(region);
    }
}

#[test]
fn nobody_leaves_the_bike_on_the_bed_of_a_river() {
    let (at, across) = a_place_on(&waters(), 0);
    let mut app = riding(at - across * 20.0, across);
    app.insert_resource(Controls::default());
    sink_at(&mut app, at);
    ride(&mut app, 60);
    app.world_mut().write_message(ChangeSeat);
    let places = ride(&mut app, 5);
    assert!(places.iter().all(|it| it.2), "it does not sink");
    let world = app.world_mut();
    assert_eq!(world.query::<&OnFoot>().iter(world).count(), 0, "the driver got off in the water");
    assert_eq!(world.query::<&OnStand>().iter(world).count(), 0, "the bike stays in the water");
}
