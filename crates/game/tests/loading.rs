//! Looks at when the models of the animals and the people load, without a window.

use std::time::{Duration, Instant};

use benskin::{
    SimulationPlugin,
    crossing::{CrossingPlugin, Crossings, add_party},
    crossing_view::CrossingViewPlugin,
    ground::Shape,
    view::ViewPlugin,
    walking::{Model, Shown, WalkingPlugin},
};
use benskin_sim::crossing::Kind;
use bevy::{
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(60);

/// A street where only the goats stand.
fn quiet_street() -> App {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(AssetPlugin { file_path: "assets".into(), ..default() })
            .set(RenderPlugin {
                render_creation: WgpuSettings { backends: None, ..default() }.into(),
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
        SimulationPlugin,
        ViewPlugin,
        CrossingPlugin,
        CrossingViewPlugin,
        WalkingPlugin,
    ))
    .insert_resource(Crossings::EMPTY);
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// How many files of models are there, once everyone in the street shows.
fn files(app: &mut App) -> usize {
    let start = Instant::now();
    loop {
        app.update();
        let world = app.world_mut();
        let someone = world.query::<&Model>().iter(world).next().is_some();
        let waits = world.query_filtered::<(), (With<Model>, Without<Shown>)>().iter(world).count();
        if someone && waits == 0 {
            return world.resource::<Assets<Gltf>>().len();
        }
        assert!(start.elapsed() < LONGEST_LOAD, "a model never came");
    }
}

/// A browser must not download someone whom the player never meets.
#[test]
fn a_model_loads_when_someone_who_needs_it_first_appears() {
    let mut app = quiet_street();
    assert_eq!(files(&mut app), 1, "only the goat");
    let shape = app.world().resource::<Shape>().clone();
    add_party(&mut app.world_mut().commands(), &shape, Kind::Herd, 2, -20.0);
    app.world_mut().flush();
    assert_eq!(files(&mut app), 3, "the goat, the zebu and its herder");
}
