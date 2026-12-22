//! Looks at the bench beside the street, without a window.

use std::time::{Duration, Instant};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    props::{BENCH_SIZE, Bench, PropsViewPlugin, bench},
    street,
};
use bevy::{
    ecs::query::QuerySingleError,
    log::LogPlugin,
    mesh::VertexAttributeValues,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(20);
const MILLIMETRE: f32 = 0.001;

fn simulation() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));
    app.finish();
    app.cleanup();
    app
}

/// The street and its props with the plugins of Bevy, but no window and no graphics card.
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
        PropsViewPlugin,
    ));
    app.finish();
    app.cleanup();
    app
}

struct Drawn {
    corners: (Vec3, Vec3),
    /// The model has a texture. The grey box has none.
    textured: bool,
}

/// Everything drawn for the bench, once something is drawn.
fn drawn_bench(app: &mut App) -> Option<Drawn> {
    let start = Instant::now();
    while start.elapsed() < LONGEST_LOAD {
        app.update();
        let world = app.world_mut();
        let bench = world.query_filtered::<Entity, With<Bench>>().single(world).ok()?;
        let mut children = world.query::<&Children>();
        let mut drawn =
            world.query::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &GlobalTransform)>();
        let children = children.query(world);
        let meshes = world.resource::<Assets<Mesh>>();
        let materials = world.resource::<Assets<StandardMaterial>>();
        let mut corners: Option<(Vec3, Vec3)> = None;
        let mut textured = false;
        for part in std::iter::once(bench).chain(children.iter_descendants(bench)) {
            let Ok((mesh, material, place)) = drawn.get(world, part) else { continue };
            textured |= materials.get(material).is_some_and(|it| it.base_color_texture.is_some());
            let Some(VertexAttributeValues::Float32x3(points)) =
                meshes.get(mesh).and_then(|mesh| mesh.attribute(Mesh::ATTRIBUTE_POSITION))
            else {
                continue;
            };
            for point in points {
                let point = place.transform_point(Vec3::from(*point));
                let (low, high) = corners.unwrap_or((point, point));
                corners = Some((low.min(point), high.max(point)));
            }
        }
        if let Some(corners) = corners {
            return Some(Drawn { corners, textured });
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    None
}

/// The corners of the collider, without the margin that the physics adds around it.
fn collider(app: &mut App) -> Result<ColliderAabb, QuerySingleError> {
    app.update();
    let world = app.world_mut();
    let mut benches = world.query_filtered::<(&Collider, &Transform), With<Bench>>();
    let (collider, place) = benches.single(world)?;
    Ok(collider.aabb(place.translation, place.rotation, 0.0))
}

fn assert_is_the_bench((low, high): (Vec3, Vec3)) {
    let size = high - low;
    let facing_the_street = Vec3::new(BENCH_SIZE.z, BENCH_SIZE.y, BENCH_SIZE.x);
    assert!((size - facing_the_street).abs().max_element() < 0.01, "the bench measures {size}");
    assert!(low.y.abs() < 5.0 * MILLIMETRE, "the bench starts {} m above the ground", low.y);
}

#[test]
fn the_model_has_its_real_size_and_stands_on_the_ground() {
    let drawn = drawn_bench(&mut game("assets")).unwrap();
    assert!(drawn.textured, "the grey box replaced the model");
    assert_is_the_bench(drawn.corners);
}

#[test]
fn a_grey_box_of_the_same_size_replaces_a_missing_model() {
    let drawn = drawn_bench(&mut game("no-such-folder")).unwrap();
    assert!(!drawn.textured);
    assert_is_the_bench(drawn.corners);
}

#[test]
fn the_collider_has_the_size_of_the_bench_and_stands_on_the_ground() {
    let collider = collider(&mut simulation()).unwrap();
    assert_is_the_bench((collider.min, collider.max));
}

#[test]
fn the_bench_is_beside_the_road_and_out_of_reach_of_the_goats() {
    let edge = collider(&mut simulation()).unwrap().min.x;
    assert!(edge > street::BUMP_LENGTH / 2.0 + 2.0, "the bench starts {edge} m from the middle");
}

#[test]
fn the_bike_does_not_pass_through_a_bench() {
    let mut app = simulation();
    app.world_mut().spawn(bench(0.0, -15.0));
    app.update();
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    for _ in 0..300 {
        app.update();
    }
    let world = app.world_mut();
    let bike = world.query_filtered::<&Transform, With<Bike>>().single(world).unwrap();
    assert!(bike.translation.z > -15.0, "the bike is at {}", bike.translation);
}
