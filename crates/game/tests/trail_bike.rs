//! Swaps the bike of the player for his other bikes and back, without a window.

use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

use benskin::{
    SimulationPlugin,
    bike::{self, Bike, Fitted},
    bike_motion::BikeMotionPlugin,
    bike_view::{BikeFile, BikeModel, BikeViewPlugin},
    ground::Shape,
    kit_view::{Extra, KitViewPlugin},
    parts::Damage,
    parts_view::{PartsViewPlugin, Smashed},
    view::ViewPlugin,
};
use benskin_sim::{
    bike_kind::BikeKind,
    parts::{Broken, Part},
    relief::Relief,
    shop::{Item, Kit},
};
use bevy::{
    camera::primitives::Aabb,
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(60);

/// The game on flat ground, with its bike.
fn game() -> App {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(RenderPlugin {
                render_creation: WgpuSettings { backends: None, ..default() }.into(),
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
        SimulationPlugin,
        ViewPlugin,
        BikeViewPlugin,
        BikeMotionPlugin,
        KitViewPlugin,
        PartsViewPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
    .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// Gives the player this kit, and waits until only the model of its bike shows.
fn ride(app: &mut App, kit: Kit) -> BTreeSet<String> {
    let world = app.world_mut();
    world.query::<&mut Fitted>().iter_mut(world).for_each(|mut fitted| fitted.0 = kit);
    let start = Instant::now();
    while start.elapsed() < LONGEST_LOAD {
        app.update();
        let world = app.world_mut();
        let models: Vec<_> = world.query::<(Entity, &BikeFile, &BikeModel)>().iter(world).collect();
        if let [(model, file, _)] = models[..]
            && file.kind == kit.rides()
        {
            let mut children = world.query::<&Children>();
            let mut names = world.query::<&Name>();
            let (children, names) = (children.query(world), names.query(world));
            let parts: BTreeSet<_> = children
                .iter_descendants(model)
                .filter_map(|part| names.get(part).ok().map(ToString::to_string))
                .collect();
            if parts.contains("wheel_front") {
                // The springs settle.
                (0..60).for_each(|_| app.update());
                return parts;
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    unreachable!("the model of {:?} never came", kit.rides());
}

fn place_of_the_bike(world: &mut World) -> GlobalTransform {
    let mut bikes = world.query_filtered::<&GlobalTransform, With<Bike>>();
    bikes.iter(world).next().copied().unwrap_or_default()
}

/// The lowest point of a part, above the ground under the bike, in metres.
fn lowest(app: &mut App, name: &str) -> f32 {
    let world = app.world_mut();
    let bike = place_of_the_bike(world);
    let ground = bike.translation().y - bike::SIZE.y / 2.0;
    let mut parts = world.query::<(&Name, &Children)>();
    let mut boxes = world.query::<(&Aabb, &GlobalTransform)>();
    let mut low = f32::MAX;
    for (_, children) in parts.iter(world).filter(|(found, _)| found.as_str() == name) {
        for (inside, place) in children.iter().filter_map(|it| boxes.get(world, it).ok()) {
            // A wheel is round: its lowest point is its half height under its middle. Both wheels at the
            // back of a tricycle are one part, which is wider than it is high.
            let middle = place.transform_point(inside.center.into());
            low = low.min(middle.y - inside.half_extents.xy().max_element() - ground);
        }
    }
    low
}

#[test]
fn the_player_swaps_the_bike_and_swaps_it_back() {
    let mut app = game();
    let umbrella = Kit::default().with(Item::Umbrella);
    let taxi = ride(&mut app, umbrella);
    let trail = ride(&mut app, umbrella.on(BikeKind::Trail));
    let parts = |all: &BTreeSet<String>| {
        ["handlebar", "swingarm", "shock_left", "shock_right", "wheel_rear", "stand", "fork_lower"]
            .map(|name| all.contains(name))
    };
    assert_eq!((parts(&taxi), parts(&trail)), ([true; 7], [true; 7]));
    let world = app.world_mut();
    let extras = world.query::<&Extra>().iter(world).count();
    assert_eq!(extras, 1, "the umbrella comes along");
    ride(&mut app, umbrella);
}

#[test]
fn both_wheels_of_each_bike_stand_on_the_ground() {
    let mut app = game();
    for kind in BikeKind::ALL {
        ride(&mut app, Kit::default().on(kind));
        for wheel in ["tyre_front", "tyre_rear"] {
            let low = lowest(&mut app, wheel);
            assert!(low.abs() < 0.03, "{kind:?}: {wheel} is {low} m above the ground");
        }
    }
}

/// Which broken shapes show, and where the middle of each one is, seen from the bike.
fn smashed(app: &mut App) -> Vec<(Part, Vec3)> {
    let world = app.world_mut();
    let bike = place_of_the_bike(world);
    let mut shapes = world.query::<(&Smashed, &Aabb, &GlobalTransform)>();
    let seen = |(smashed, inside, place): (&Smashed, &Aabb, &GlobalTransform)| {
        (smashed.0, place.reparented_to(&bike).transform_point(inside.center.into()))
    };
    shapes.iter(world).map(seen).collect()
}

#[test]
fn a_broken_trail_bike_keeps_its_own_high_mudguard() {
    let mut app = game();
    let world = app.world_mut();
    world.query::<&mut Damage>().iter_mut(world).for_each(|mut damage| damage.0 = Broken::ALL);
    ride(&mut app, Kit::default().on(BikeKind::Trail));
    let shapes = smashed(&mut app);
    let has = |part| shapes.iter().any(|shape| shape.0 == part);
    assert!(has(Part::Headlamp) && has(Part::Seat) && has(Part::Mirror), "{shapes:?}");
    assert!(!has(Part::Mudguard), "the low one of the taxi would cut the wheel");
    // The bike looks towards `-z`. Its lamp is at the front, and hangs a little to one side.
    let glass = shapes.iter().find(|shape| shape.0 == Part::Headlamp).unwrap().1;
    assert!(glass.z < -0.5 && glass.x.abs() < 0.12, "{glass}");
}

#[test]
fn the_lamp_of_a_broken_scooter_hangs_high_in_its_handlebar() {
    let mut app = game();
    let world = app.world_mut();
    world.query::<&mut Damage>().iter_mut(world).for_each(|mut damage| damage.0 = Broken::ALL);
    ride(&mut app, Kit::default().on(BikeKind::Scooter));
    let shapes = smashed(&mut app);
    assert!(shapes.iter().all(|shape| shape.0 != Part::Mudguard), "{shapes:?}");
    let glass = shapes.iter().find(|shape| shape.0 == Part::Headlamp).unwrap().1;
    let high = glass.y + bike::SIZE.y / 2.0;
    assert!(glass.z < -0.4 && glass.x.abs() < 0.12 && high > 0.9 && high < 1.1, "{glass}");
}
