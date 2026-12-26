//! Joins the parts of the bike on the lowest levels, without a window.

use std::time::{Duration, Instant};

use benskin::{
    SimulationPlugin,
    bike::Bike,
    bike_joined::{BikeJoinedPlugin, DrawnTogether, Joined},
    bike_motion::BikeMotionPlugin,
    bike_view::{BikeModel, BikeViewPlugin},
    mud_view::MudViewPlugin,
    parts::Damage,
    parts_view::PartsViewPlugin,
    quality::QualityChoice,
    soiled::Soiled,
    view::ViewPlugin,
};
use benskin_sim::{
    dirt::Dirt,
    parts::{Broken, Part},
    quality::{Platform, Quality},
    soil::Soil,
};
use bevy::{
    camera::visibility::RenderLayers,
    light::NotShadowCaster,
    log::LogPlugin,
    mesh::{VertexAttributeValues, skinning::SkinnedMesh},
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    winit::WinitPlugin,
};

/// The joined bike itself. Its copy in the water has no shadow.
type TheBike = (With<Joined>, Without<NotShadowCaster>);
type InTheWater = (With<Joined>, With<NotShadowCaster>);

const LONGEST_LOAD: Duration = Duration::from_secs(60);

/// The game on this platform's lowest tier once its bike is there, with no graphics card.
fn game(platform: Platform) -> App {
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
        BikeViewPlugin,
        BikeMotionPlugin,
        PartsViewPlugin,
        (MudViewPlugin, BikeJoinedPlugin),
    ))
    .insert_resource(QualityChoice { tier: Quality::Low, platform });
    app.finish();
    app.cleanup();
    let start = Instant::now();
    while shown(&mut app).is_empty() && start.elapsed() < LONGEST_LOAD {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    app.update();
    assert!(!shown(&mut app).is_empty(), "the model is missing");
    app
}

/// Every part of the model that shows, whoever draws it.
fn shown(app: &mut App) -> Vec<Entity> {
    let world = app.world_mut();
    let Ok(model) = world.query_filtered::<Entity, With<BikeModel>>().single(world) else {
        return Vec::new();
    };
    let mut children = world.query::<&Children>();
    let mut drawn = world.query_filtered::<&InheritedVisibility, With<Mesh3d>>();
    let (children, drawn) = (children.query(world), drawn.query(world));
    let is_shown = |part: &Entity| drawn.get(*part).is_ok_and(|visibility| visibility.get());
    children.iter_descendants(model).filter(is_shown).collect()
}

/// The parts that the joined meshes draw.
fn joined(app: &mut App) -> Vec<Entity> {
    let world = app.world_mut();
    let mut skins = world.query_filtered::<&SkinnedMesh, TheBike>();
    skins.iter(world).flat_map(|skin| skin.joints.clone()).collect()
}

/// How many draws the bike takes: the joined meshes, and the parts that no joined mesh holds.
fn draws(app: &mut App) -> usize {
    let alone = shown(app);
    let world = app.world_mut();
    let meshes = world.query_filtered::<(), TheBike>().iter(world).count();
    let is_alone = |part: &&Entity| world.get::<RenderLayers>(**part).is_none();
    meshes + alone.iter().filter(is_alone).count()
}

fn places(mesh: &Mesh) -> &[[f32; 3]] {
    let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION);
    places.and_then(VertexAttributeValues::as_float3).unwrap_or_default()
}

/// The corners of the bike in the world, as the graphics chip places them.
fn corners(app: &mut App) -> Vec<Vec3> {
    let world = app.world_mut();
    let mut skins = world.query_filtered::<(&SkinnedMesh, &Mesh3d), TheBike>();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut corners = Vec::new();
    for (skin, mesh) in skins.iter(world) {
        let Some(mesh) = meshes.get(mesh) else { continue };
        let joints = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX);
        let Some(VertexAttributeValues::Uint16x4(joints)) = joints else { continue };
        corners.extend(places(mesh).iter().zip(joints).filter_map(|(&place, joint)| {
            let part = *skin.joints.get(usize::from(joint[0]))?;
            Some(world.get::<GlobalTransform>(part)?.transform_point(place.into()))
        }));
    }
    corners
}

/// The corners of the same parts, as each part would draw them alone.
fn corners_one_by_one(app: &mut App) -> Vec<Vec3> {
    let parts = joined(app);
    let world = app.world();
    let meshes = world.resource::<Assets<Mesh>>();
    let of_part = |part| {
        let mesh = meshes.get(world.get::<Mesh3d>(part)?)?;
        let place = world.get::<GlobalTransform>(part)?;
        Some(places(mesh).iter().map(|&corner| place.transform_point(corner.into())))
    };
    parts.into_iter().filter_map(of_part).flatten().collect()
}

fn set(app: &mut App, broken: Broken) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Damage, With<Bike>>();
    bikes.iter_mut(world).for_each(|mut damage| damage.0 = broken);
    app.update();
}

/// Every part that shows is drawn exactly once, in its own place.
fn assert_complete(app: &mut App) {
    let (mut shown, mut joined_parts) = (shown(app), joined(app));
    shown.retain(|&part| app.world().get::<DrawnTogether>(part).is_some());
    shown.sort_unstable();
    joined_parts.sort_unstable();
    assert_eq!(shown, joined_parts);
    let corners = corners(app);
    assert!(corners.len() > 1_000, "only {} corners", corners.len());
    assert_eq!(corners, corners_one_by_one(app));
}

#[test]
fn a_weak_phone_draws_the_whole_bike_at_once() {
    let mut app = game(Platform::Phone);
    assert!(shown(&mut app).len() > 15);
    assert_eq!(draws(&mut app), 1);
    assert_complete(&mut app);
}

#[test]
fn a_computer_draws_the_whole_bike_at_once_only_on_its_lowest_tier() {
    let mut app = game(Platform::Computer);
    assert_eq!(draws(&mut app), 1);
    assert_complete(&mut app);
    app.world_mut().resource_mut::<QualityChoice>().tier = Quality::Medium;
    app.update();
    assert!(joined(&mut app).is_empty());
}

#[test]
fn a_better_tier_splits_the_bike_again() {
    let mut app = game(Platform::Phone);
    app.world_mut().resource_mut::<QualityChoice>().tier = Quality::High;
    app.update();
    let parts = shown(&mut app).len();
    assert_eq!(draws(&mut app), parts);
}

#[test]
fn broken_parts_leave_the_joined_bike_until_their_repair() {
    let mut app = game(Platform::Phone);
    let whole = joined(&mut app);
    for part in Part::ALL {
        set(&mut app, Broken::default().with(part));
        assert_complete(&mut app);
        assert!(draws(&mut app) <= 2, "{part:?} takes {} draws", draws(&mut app));
        set(&mut app, Broken::default());
        assert_eq!(joined(&mut app), whole, "{part:?} did not come back");
    }
}

#[test]
fn a_muddy_bike_takes_one_draw_on_every_tier_and_a_clean_one_splits_again() {
    let mut app = game(Platform::Computer);
    app.world_mut().resource_mut::<QualityChoice>().tier = Quality::High;
    app.update();
    let soil = |app: &mut App, dirt| {
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&mut Soiled, With<Bike>>();
        bikes.iter_mut(world).for_each(|mut soiled| soiled.0 = dirt);
        app.update();
    };
    assert!(joined(&mut app).is_empty());
    soil(&mut app, Dirt::of(Soil::RedClay, 0.5));
    assert_eq!(draws(&mut app), 1);
    assert_complete(&mut app);
    soil(&mut app, Dirt::default());
    assert!(joined(&mut app).is_empty());
}

/// The parts that the water shows, and how many triangles they take there.
fn in_the_water(app: &mut App) -> Vec<(Vec<Entity>, usize)> {
    let world = app.world_mut();
    let mut copies = world.query_filtered::<(&SkinnedMesh, &Mesh3d), InTheWater>();
    let meshes = world.resource::<Assets<Mesh>>();
    let triangles = |mesh| meshes.get(mesh).and_then(Mesh::indices).map_or(0, |it| it.len() / 3);
    copies.iter(world).map(|(skin, mesh)| (skin.joints.clone(), triangles(&mesh.0))).collect()
}

#[test]
fn the_water_shows_the_same_parts_with_few_triangles() {
    let mut app = game(Platform::Computer);
    for broken in [Broken::default(), Broken::default().with(Part::ALL[0])] {
        set(&mut app, broken);
        let start = Instant::now();
        while in_the_water(&mut app).is_empty() && start.elapsed() < LONGEST_LOAD {
            app.update();
            std::thread::sleep(Duration::from_millis(5));
        }
        let copies = in_the_water(&mut app);
        let [(parts, triangles)] = copies.as_slice() else { panic!("{} copies", copies.len()) };
        assert_eq!(*parts, joined(&mut app));
        assert!((1_000..7_000).contains(triangles), "{triangles} triangles");
    }
    // A phone mirrors no street.
    assert!(in_the_water(&mut game(Platform::Phone)).is_empty());
}
