//! Looks at the bike with an umbrella and with the luxurious finish, without a window.

use std::time::{Duration, Instant};

use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Fitted},
    bike_motion::BikeMotionPlugin,
    bike_view::{BikeBoxes, BikeViewPlugin},
    ground::Shape,
    kit_view::{Extra, KitViewPlugin},
    view::ViewPlugin,
    weather::Day,
};
use benskin_sim::{
    relief::Relief,
    shop::{Item, Kit},
    weather::{Sky, Weather},
};
use bevy::{
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(60);

/// The game on flat ground, once a bike with this kit is there.
fn game(kit: Kit) -> App {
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
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
    .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    world.query::<&mut Fitted>().iter_mut(world).for_each(|mut fitted| fitted.0 = kit);

    let start = Instant::now();
    let wanted = [Item::Umbrella, Item::Finish].into_iter().filter(|&item| kit.has(item)).count();
    loop {
        app.update();
        let world = app.world_mut();
        let boxes = world.query::<&BikeBoxes>().iter(world).count();
        let mut extras = world.query_filtered::<&Children, With<Extra>>();
        if boxes == 0 && extras.iter(world).count() == wanted {
            break;
        }
        assert!(start.elapsed() < LONGEST_LOAD, "a model never came");
        std::thread::sleep(Duration::from_millis(5));
    }
    (0..5).for_each(|_| app.update());
    app
}

/// The parts with this name: where they are, and whether the player sees any of their meshes.
fn parts(app: &mut App, name: &str) -> Vec<(Vec3, bool)> {
    let world = app.world_mut();
    let mut named = world.query::<(&Name, &GlobalTransform, &Children)>();
    let mut meshes = world.query_filtered::<&InheritedVisibility, With<Mesh3d>>();
    named
        .iter(world)
        .filter(|(found, ..)| found.as_str() == name)
        .map(|(_, place, children)| {
            let seen = children.iter().any(|it| meshes.get(world, it).is_ok_and(|it| it.get()));
            (place.translation(), seen)
        })
        .collect()
}

fn is_seen(app: &mut App, name: &str) -> bool {
    parts(app, name).iter().any(|(_, seen)| *seen)
}

#[test]
fn a_bare_bike_loads_nothing_more_and_keeps_its_black_seat() {
    let mut app = game(Kit::default().with(Item::Padlock));
    let world = app.world_mut();
    assert_eq!(world.query::<&Extra>().iter(world).count(), 0);
    assert!(is_seen(&mut app, "seat"));
}

#[test]
fn the_umbrella_opens_in_the_rain_and_closes_after_it() {
    let mut app = game(Kit::default().with(Item::Umbrella));
    for (weather, open) in
        [(Weather::Rain, true), (Weather::Dry, false), (Weather::StrongSun, true)]
    {
        app.insert_resource(Day::under(Sky::always(weather)));
        app.update();
        app.update();
        assert_eq!(is_seen(&mut app, "umbrella_open"), open, "{weather:?}");
        assert_eq!(is_seen(&mut app, "umbrella_closed"), !open, "{weather:?}");
    }
}

#[test]
fn the_finish_brings_its_own_seat_and_its_caps_ride_on_the_wheels() {
    let mut app = game(Kit::default().with(Item::Finish).with(Item::Umbrella));
    assert!(!is_seen(&mut app, "seat"));
    for name in ["lamps", "light_row"] {
        assert!(is_seen(&mut app, name), "{name}");
    }
    // Just before the bike reads them: the keyboard writes them too.
    app.add_systems(FixedPreUpdate, |mut controls: ResMut<Controls>| {
        *controls = Controls { throttle: 1.0, steer: 1.0 };
    });
    (0..60).for_each(|_| app.update());
    let world = app.world_mut();
    let bike = world.query_filtered::<&Transform, With<Bike>>().single(world).unwrap();
    assert!(bike.translation.length() > 1.0, "the bike never left");
    for (cap, wheel) in [("cap_front", "wheel_front"), ("cap_rear", "wheel_rear")] {
        let [(cap_at, _), (wheel_at, _)] = [parts(&mut app, cap)[0], parts(&mut app, wheel)[0]];
        assert!(cap_at.distance(wheel_at) < 0.05, "{cap} is {} m off", cap_at.distance(wheel_at));
    }
}
