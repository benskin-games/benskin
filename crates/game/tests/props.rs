//! Looks at the bench beside the street, without a window.

use std::time::{Duration, Instant};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    ground::Ground,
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
/// Longer than a step of the physics, so every frame has at least one.
const FRAME: Duration = Duration::from_millis(16);
const MILLIMETRE: f32 = 0.001;

fn simulation() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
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
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    app.finish();
    app.cleanup();
    app
}

struct Drawn {
    corners: (Vec3, Vec3),
    /// The points under the legs, even when the bench leans.
    feet: Vec<Vec3>,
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
        let mut drawn_points = Vec::new();
        let mut textured = false;
        for part in std::iter::once(bench).chain(children.iter_descendants(bench)) {
            let Ok((mesh, material, place)) = drawn.get(world, part) else { continue };
            textured |= materials.get(material).is_some_and(|it| it.base_color_texture.is_some());
            let Some(VertexAttributeValues::Float32x3(points)) =
                meshes.get(mesh).and_then(|mesh| mesh.attribute(Mesh::ATTRIBUTE_POSITION))
            else {
                continue;
            };
            drawn_points
                .extend(points.iter().map(|&point| place.transform_point(Vec3::from(point))));
        }
        let points = || drawn_points.iter().copied();
        if let (Some(low), Some(high)) = (points().reduce(Vec3::min), points().reduce(Vec3::max)) {
            let place = world.get::<GlobalTransform>(bench)?.affine().inverse();
            let under_a_leg = |point: &Vec3| place.transform_point3(*point).y < 5.0 * MILLIMETRE;
            let feet = points().filter(under_a_leg).collect();
            return Some(Drawn { corners: (low, high), feet, textured });
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    None
}

/// The corners of the collider, without the margin that the physics adds around it.
fn collider(app: &mut App) -> Result<(Vec3, Vec3), QuerySingleError> {
    app.update();
    let world = app.world_mut();
    let mut benches = world.query_filtered::<(&Collider, &Position, &Rotation), With<Bench>>();
    let (collider, &position, &rotation) = benches.single(world)?;
    let corners = collider.aabb(position.0, rotation, 0.0);
    Ok((corners.min, corners.max))
}

/// Height of what the bike rides on, which is also what the player sees nearby.
fn ground_height(app: &mut App, Vec3 { x, z, .. }: Vec3) -> Option<f32> {
    let world = app.world_mut();
    let mut pieces = world.query_filtered::<(&Transform, &Collider), With<Ground>>();
    pieces.iter(world).find_map(|(piece, collider)| {
        let from = Vec3::new(x, 5.0, z);
        collider
            .cast_ray(piece.translation, piece.rotation, from, Vec3::NEG_Y, 10.0, true)
            .map(|(distance, _)| from.y - distance)
    })
}

fn assert_same_corners(one: (Vec3, Vec3), other: (Vec3, Vec3)) {
    let apart = (one.0 - other.0).abs().max((one.1 - other.1).abs()).max_element();
    assert!(apart < 0.01, "{one:?} and {other:?} are {apart} m apart");
}

#[test]
fn the_model_has_its_real_size() {
    let drawn = drawn_bench(&mut game("assets")).unwrap();
    assert!(drawn.textured, "the grey box replaced the model");
    let size = drawn.corners.1 - drawn.corners.0;
    let facing_the_street = Vec3::new(BENCH_SIZE.z, BENCH_SIZE.y, BENCH_SIZE.x);
    assert!((size - facing_the_street).abs().max_element() < 0.01, "the bench measures {size}");
}

#[test]
fn every_leg_of_the_bench_reaches_the_ground_of_the_real_street() {
    let mut app = game("assets");
    let feet = drawn_bench(&mut app).unwrap().feet;
    let gaps: Vec<f32> =
        feet.iter().map(|&foot| foot.y - ground_height(&mut app, foot).unwrap()).collect();
    let highest = gaps.iter().copied().fold(f32::MIN, f32::max);
    let deepest = gaps.iter().copied().fold(f32::MAX, f32::min);
    assert!(highest < 2.0 * MILLIMETRE, "a leg floats {highest} m above the ground");
    assert!(highest > -5.0 * MILLIMETRE, "no leg is nearer to the surface than {highest} m");
    // The bench is level and the ground is not, so the legs on the high side go into it.
    assert!(deepest > -50.0 * MILLIMETRE, "a leg is {} m deep in the ground", -deepest);
}

/// The high side of the ground is not always under the same leg.
#[test]
fn no_leg_floats_wherever_a_bench_stands_beside_the_road() {
    // Only the ground around the bike exists, so the bike goes along.
    for part in -2..=2i8 {
        let mut app = simulation();
        app.update();
        let middle = 120.0 * f32::from(part);
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
        bikes.single_mut(world).unwrap().translation = Vec3::new(0.0, 1.0, middle);
        for _ in 0..200 {
            app.update();
        }
        let steps = (-5..=5i8).map(|step| middle + f32::from(step) * 10.0);
        let places = steps.flat_map(|z| [(-6.5, z), (6.5, z)]);
        let benches: Vec<Entity> =
            places.map(|(x, z)| app.world_mut().spawn(bench(x, z)).id()).collect();
        app.update();
        assert_no_leg_floats(&mut app, &benches);
    }
}

fn assert_no_leg_floats(app: &mut App, benches: &[Entity]) {
    for &bench in benches {
        let place = app.world().get::<Transform>(bench).copied().unwrap_or_default();
        // The outer edges of the legs of the model.
        for (along, across) in [(-0.63, -0.17), (-0.63, 0.17), (0.63, -0.17), (0.63, 0.17)] {
            let foot = place.transform_point(Vec3::new(along, 0.0, across));
            let Some(ground) = ground_height(app, foot) else {
                unreachable!("no ground at {foot}")
            };
            let gap = foot.y - ground;
            assert!(gap < 2.0 * MILLIMETRE, "a leg floats {gap} m above the ground at {foot}");
        }
    }
}

#[test]
fn a_grey_box_as_large_as_the_collider_replaces_a_missing_model() {
    let mut app = game("no-such-folder");
    let drawn = drawn_bench(&mut app).unwrap();
    assert!(!drawn.textured);
    assert_same_corners(drawn.corners, collider(&mut app).unwrap());
}

#[test]
fn the_collider_surrounds_the_model() {
    let mut app = game("assets");
    let drawn = drawn_bench(&mut app).unwrap();
    assert_same_corners(drawn.corners, collider(&mut app).unwrap());
}

#[test]
fn the_bench_is_beside_the_road_and_out_of_reach_of_the_goats() {
    let edge = collider(&mut simulation()).unwrap().0.x;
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
