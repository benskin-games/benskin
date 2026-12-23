//! Looks at the model of the driver on the bike, without a window.

use std::time::{Duration, Instant};

use benskin::{
    SimulationPlugin,
    bike::Controls,
    bike_motion::{BikeMotionPlugin, Moving},
    bike_view::{BikeBoxes, BikeViewPlugin, Driver},
    driver_view::{Astride, DriverViewPlugin},
    ground::Shape,
    view::ViewPlugin,
};
use benskin_sim::relief::Relief;
use bevy::{
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(60);
/// The middle of the left grip, seen from the part `handlebar` of the model of the bike.
const LEFT_GRIP: Vec3 = Vec3::new(0.0385, 0.2747, 0.325);
/// His wrists stay this near to the grips, in metres: half a hand, and straight arms at the ends.
const HALF_A_HAND: f32 = 0.14;

/// The game on flat ground, but no window and no graphics card.
fn game(asset_folder: &str) -> App {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(AssetPlugin { file_path: asset_folder.into(), ..default() })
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
        DriverViewPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
    .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app
}

fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
    app.world_mut().query_filtered::<(), F>().iter(app.world()).count()
}

/// The game once he and the bike are there.
fn loaded() -> App {
    let mut app = game("assets");
    let start = Instant::now();
    while count::<With<Astride>>(&mut app) == 0 || count::<With<BikeBoxes>>(&mut app) > 0 {
        assert!(start.elapsed() < LONGEST_LOAD, "a model never came");
        app.update();
    }
    hold(&mut app, Controls::default(), 30);
    app
}

fn hold(app: &mut App, controls: Controls, frames: u32) {
    #[derive(Resource)]
    struct Held(Controls);
    if !app.world().contains_resource::<Held>() {
        app.add_systems(FixedPreUpdate, |held: Res<Held>, mut asked: ResMut<Controls>| {
            *asked = held.0;
        });
    }
    app.insert_resource(Held(controls));
    for _ in 0..frames {
        app.update();
    }
}

fn place(app: &mut App, name: &str) -> Option<GlobalTransform> {
    let world = app.world_mut();
    let mut parts = world.query::<(&Name, &GlobalTransform)>();
    parts.iter(world).find(|(it, _)| it.as_str() == name).map(|(_, place)| *place)
}

/// His wrists are where hands on the grips have them.
fn holds_the_handlebar(app: &mut App) -> bool {
    let Some(handlebar) = place(app, "handlebar") else { return false };
    [("mixamorig:LeftHand", 1.0), ("mixamorig:RightHand", -1.0)].into_iter().all(|(hand, side)| {
        let grip = handlebar.transform_point(LEFT_GRIP * Vec3::new(1.0, 1.0, side));
        place(app, hand).is_some_and(|hand| hand.translation().distance(grip) < HALF_A_HAND)
    })
}

/// The angle of the handlebar. Left is positive.
fn handlebar(app: &mut App) -> f32 {
    let world = app.world_mut();
    world.query::<&Moving>().single(world).map_or(0.0, |moving| moving.shown(1.0).handlebar)
}

#[test]
fn the_model_takes_the_place_of_the_box() {
    let mut app = loaded();
    assert_eq!(count::<(With<Driver>, With<Mesh3d>)>(&mut app), 0);
    // The model of the bike came before or after his: he sits as well.
    assert!(holds_the_handlebar(&mut app));
}

#[test]
fn he_holds_the_handlebar_in_a_turn_to_each_side() {
    for steer in [1.0, -1.0] {
        let mut app = loaded();
        let mut most: f32 = 0.0;
        for _ in 0..24 {
            hold(&mut app, Controls { throttle: 0.6, steer }, 5);
            assert!(holds_the_handlebar(&mut app), "steer {steer}");
            most = most.max(handlebar(&mut app) * steer);
        }
        assert!(most > 0.25, "the handlebar only turned by {most}");
    }
}

#[test]
fn he_bends_forward_under_the_brakes_and_does_not_let_go() {
    let mut app = loaded();
    hold(&mut app, Controls { throttle: 1.0, steer: 0.0 }, 200);
    let ahead = |app: &mut App| {
        let bike = place(app, "handlebar").unwrap().translation();
        place(app, "mixamorig:Head").unwrap().translation().distance(bike)
    };
    let before = ahead(&mut app);
    let mut nearest = before;
    for _ in 0..30 {
        hold(&mut app, Controls { throttle: -1.0, steer: 0.0 }, 2);
        nearest = nearest.min(ahead(&mut app));
        assert!(holds_the_handlebar(&mut app));
    }
    assert!(nearest < before - 0.05, "his head went from {before} to {nearest}");
}

#[test]
fn without_his_file_the_box_stays() {
    let mut app = game("no-such-folder");
    hold(&mut app, Controls::default(), 120);
    assert_eq!(count::<(With<Driver>, With<Mesh3d>)>(&mut app), 1);
    assert_eq!(count::<With<Astride>>(&mut app), 0);
}
