//! Looks at the bike with an umbrella and with the luxurious finish, without a window.

use std::time::{Duration, Instant};

use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Fitted},
    bike_motion::BikeMotionPlugin,
    bike_view::{BikeBoxes, BikeViewPlugin},
    camera::CameraMode,
    ground::Shape,
    kit_view::{Extra, KitViewPlugin},
    parts::Damage,
    parts_view::{PartsViewPlugin, Smashed},
    view::ViewPlugin,
    weather::Day,
};
use benskin_sim::{
    parts::{Broken, Part},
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
        PartsViewPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
    .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    fit(&mut app, kit);
    app
}

/// Gives the bike this kit, and waits for the models.
fn fit(app: &mut App, kit: Kit) {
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

/// Whether the player sees the pole of the umbrella. The bike has a part named `frame` too.
fn pole_is_seen(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut extras = world.query::<(Entity, &Extra)>();
    let mut umbrellas = extras.iter(world).filter(|(_, extra)| extra.0 == Item::Umbrella);
    let Some((umbrella, _)) = umbrellas.next() else { return false };
    let mut frames = world.query::<(Entity, &Name, &InheritedVisibility)>();
    let holders =
        |at| std::iter::successors(Some(at), |&at| world.get::<ChildOf>(at).map(ChildOf::parent));
    frames.iter(world).any(|(part, name, seen)| {
        name.as_str() == "frame" && seen.get() && holders(part).any(|at| at == umbrella)
    })
}

#[test]
fn a_bare_bike_loads_nothing_more_and_keeps_its_black_seat() {
    let mut app = game(Kit::default().with(Item::Padlock));
    let world = app.world_mut();
    assert_eq!(world.query::<&Extra>().iter(world).count(), 0);
    assert!(is_seen(&mut app, "seat"));
}

#[test]
fn the_umbrella_opens_in_the_rain_and_in_no_other_weather() {
    let mut app = game(Kit::default().with(Item::Umbrella));
    for (weather, open) in
        [(Weather::Rain, true), (Weather::Dry, false), (Weather::StrongSun, false)]
    {
        app.insert_resource(Day::under(Sky::always(weather)));
        app.update();
        app.update();
        assert_eq!(is_seen(&mut app, "umbrella_open"), open, "{weather:?}");
        assert_eq!(is_seen(&mut app, "umbrella_closed"), !open, "{weather:?}");
    }
}

#[test]
fn the_pole_of_the_umbrella_never_stands_before_the_eyes_of_the_driver() {
    let mut app = game(Kit::default().with(Item::Umbrella));
    // At full speed too, where the eye and the pole are elsewhere in each picture.
    app.add_systems(FixedPreUpdate, |mut controls: ResMut<Controls>| {
        *controls = Controls { throttle: 1.0, steer: 0.0 };
    });
    for weather in [Weather::Rain, Weather::Dry] {
        app.insert_resource(Day::under(Sky::always(weather)));
        for mode in CameraMode::ALL {
            app.insert_resource(mode);
            // The camera takes its new place in the first picture, and the pole follows in the second.
            (0..3).for_each(|_| app.update());
            for picture in 0..60 {
                app.update();
                let is_his = mode == CameraMode::Driver;
                let is_open = weather == Weather::Rain;
                let at = format!("{mode:?}, {weather:?}, picture {picture}");
                assert_eq!(pole_is_seen(&mut app), !is_his, "{at}");
                assert_eq!(is_seen(&mut app, "umbrella_open"), is_open, "{at}");
                assert_eq!(is_seen(&mut app, "umbrella_closed"), !is_open && !is_his, "{at}");
            }
        }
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

/// How many of these seats the player sees: the black one, the red one and the torn one.
fn seats(app: &mut App) -> [usize; 3] {
    let world = app.world_mut();
    let mut meshes = world.query::<(&InheritedVisibility, &ChildOf, Option<&Smashed>, &Mesh3d)>();
    let mut names = world.query::<(&Name, &ChildOf)>();
    let mut extras = world.query_filtered::<(), With<Extra>>();
    let mut seen = [0; 3];
    for (_, holder, smashed, _) in meshes.iter(world).filter(|it| it.0.get()) {
        let mut holders = std::iter::successors(Some(holder.parent()), |&at| {
            names.get(world, at).ok().map(|(_, above)| above.parent())
        });
        let is_extra = holders.any(|at| extras.get(world, at).is_ok());
        let name = names.get(world, holder.parent()).map_or("", |(name, _)| name.as_str());
        match (name, smashed.is_some(), is_extra) {
            ("seat", true, _) => seen[2] += 1,
            ("seat", false, _) => seen[0] += 1,
            ("frame", _, true) => seen[1] += 1,
            _ => {}
        }
    }
    seen
}

fn set(app: &mut App, broken: Broken) {
    let world = app.world_mut();
    world.query::<&mut Damage>().iter_mut(world).for_each(|mut damage| damage.0 = broken);
    app.update();
}

#[test]
fn the_bike_shows_one_seat_whatever_breaks_first() {
    let torn = Broken::default().with(Part::Seat);
    let finish = Kit::default().with(Item::Finish);

    let mut app = game(finish);
    assert_eq!(seats(&mut app), [0, 1, 0], "the finish");
    set(&mut app, torn);
    assert_eq!(seats(&mut app), [0, 0, 1], "the finish, then torn");
    set(&mut app, Broken::default());
    assert_eq!(seats(&mut app), [0, 1, 0], "the finish, repaired");

    let mut app = game(Kit::default());
    assert_eq!(seats(&mut app), [1, 0, 0], "bare");
    set(&mut app, torn);
    fit(&mut app, finish);
    assert_eq!(seats(&mut app), [0, 0, 1], "torn, then the finish");
    set(&mut app, Broken::default());
    assert_eq!(seats(&mut app), [0, 1, 0], "torn, then the finish, repaired");
}
