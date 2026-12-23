//! Loads the models of the clouds without a window.

use std::time::{Duration, Instant};

use benskin::{
    SimulationPlugin,
    clouds::{Clouds, CloudsViewPlugin},
    view::ViewPlugin,
};
use bevy::{
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    winit::WinitPlugin,
};

/// What the clouds of one weather may cost: as much as the plain balls that they replaced.
const MOST_TRIANGLES: usize = 4_920;

fn meshes_of_the_clouds() -> Vec<Mesh> {
    let mut app = App::new();
    let no_graphics = WgpuSettings { backends: None, ..default() };
    app.add_plugins((
        DefaultPlugins
            .set(RenderPlugin { render_creation: no_graphics.into(), ..default() })
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
        SimulationPlugin,
        ViewPlugin,
        CloudsViewPlugin,
    ));
    app.finish();
    app.cleanup();

    let start = Instant::now();
    loop {
        app.update();
        let world = app.world_mut();
        let mut rings = world.query_filtered::<&Mesh3d, With<Clouds>>();
        let rings: Vec<_> = rings.iter(world).map(|mesh| mesh.id()).collect();
        if !rings.is_empty() {
            let meshes = world.resource::<Assets<Mesh>>();
            return rings.into_iter().filter_map(|ring| meshes.get(ring).cloned()).collect();
        }
        assert!(start.elapsed() < Duration::from_secs(20), "the models never load");
    }
}

#[test]
fn the_models_give_both_weathers_their_clouds_for_no_more_triangles_than_before() {
    let meshes = meshes_of_the_clouds();
    assert_eq!(meshes.len(), 2, "clouds of an ordinary day and dark clouds");
    for mesh in meshes {
        let corners: Vec<Vec3> =
            mesh.triangles().unwrap().flat_map(|triangle| triangle.vertices).collect();
        let triangles = corners.len() / 3;
        assert!((1..=MOST_TRIANGLES).contains(&triangles), "{triangles} triangles");
        for corner in corners {
            let away = corner.xz().length();
            assert!(away > 300.0 && corner.y / away > 0.035, "a cloud too near at {corner}");
        }
    }
}
