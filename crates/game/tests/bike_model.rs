//! Looks at the model of the bike, without a window.

use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

use benskin::{
    SimulationPlugin,
    bike::{self, Bike},
    bike_view::{BikeBoxes, BikeModel, BikeViewPlugin, Driver},
    quality::QualityChoice,
    view::ViewPlugin,
};
use benskin_sim::quality::{Platform, Quality};
use bevy::{
    log::LogPlugin,
    mesh::VertexAttributeValues,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    winit::WinitPlugin,
};

/// Only a test that hangs gets here: ten games start at once, on a computer that may be slow.
const LONGEST_LOAD: Duration = Duration::from_secs(60);

/// The game with its bike, but no window and no graphics card.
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
    ));
    app.finish();
    app.cleanup();
    app
}

/// A part of the model: its name, and its corners as seen from the middle of the bike.
struct Part {
    name: String,
    turns_at: Vec3,
    corners: Vec<Vec3>,
    triangles: usize,
}

/// Everything drawn for the model, once it is there.
fn drawn(app: &mut App) -> Option<Vec<Part>> {
    let start = Instant::now();
    while start.elapsed() < LONGEST_LOAD {
        app.update();
        let world = app.world_mut();
        let bike = *world.query_filtered::<&GlobalTransform, With<Bike>>().single(world).ok()?;
        let model = world.query_filtered::<Entity, With<BikeModel>>().single(world).ok()?;
        let mut children = world.query::<&Children>();
        let mut places = world.query::<(&Mesh3d, &GlobalTransform, &ChildOf)>();
        let mut names = world.query::<&Name>();
        let (children, names) = (children.query(world), names.query(world));
        let meshes = world.resource::<Assets<Mesh>>();
        let places = places.query(world);
        let parts: Vec<_> = std::iter::once(model)
            .chain(children.iter_descendants(model))
            .filter_map(|entity| {
                let (mesh, place, parent) = places.get(entity).ok()?;
                let mesh = meshes.get(&mesh.0)?;
                let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION);
                let Some(VertexAttributeValues::Float32x3(points)) = points else { return None };
                let seen = place.reparented_to(&bike);
                Some(Part {
                    // Bevy puts the mesh in a child of the named part.
                    name: names.get(parent.parent()).map(ToString::to_string).unwrap_or_default(),
                    turns_at: seen.translation,
                    corners: points.iter().map(|&at| seen.transform_point(at.into())).collect(),
                    triangles: mesh.triangles().ok()?.count(),
                })
            })
            .collect();
        if !parts.is_empty() {
            return Some(parts);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    None
}

fn ends<'a>(parts: impl IntoIterator<Item = &'a Part>) -> (Vec3, Vec3) {
    let corners = parts.into_iter().flat_map(|part| part.corners.iter().copied());
    corners.fold((Vec3::MAX, Vec3::MIN), |(low, high), at| (low.min(at), high.max(at)))
}

fn part<'a>(parts: &'a [Part], name: &str) -> Option<&'a Part> {
    parts.iter().find(|part| part.name == name)
}

/// Turns a part of the model, and returns what is drawn after that.
fn turn(app: &mut App, name: &str, turn: Quat) -> Option<Vec<Part>> {
    let world = app.world_mut();
    let mut parts = world.query::<(&Name, &mut Transform)>();
    parts.iter_mut(world).find(|(found, _)| found.as_str() == name)?.1.rotation *= turn;
    drawn(app)
}

/// Picks a quality, and waits until the bike has as many triangles as that quality gives it.
fn pick(app: &mut App, tier: Quality) -> usize {
    app.insert_resource(QualityChoice { tier, platform: Platform::Phone });
    let is_there = |triangles| (triangles > 20_000) == (tier != Quality::Low);
    let start = Instant::now();
    while start.elapsed() < LONGEST_LOAD {
        let triangles = drawn(app).map_or(0, |parts| parts.iter().map(|it| it.triangles).sum());
        if triangles > 0 && is_there(triangles) {
            return triangles;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    unreachable!("the bike for {tier:?} never shows");
}

#[test]
fn the_bike_is_two_metres_long_and_its_wheels_touch_the_ground() {
    let (low, high) = ends(&drawn(&mut game("assets")).unwrap());
    assert!((high.z - low.z - 2.0).abs() < 0.01, "the bike is {} m long", high.z - low.z);
    let ground = -bike::SIZE.y / 2.0;
    assert!((low.y - ground).abs() < 0.005, "the wheels are {} m off", low.y - ground);
}

#[test]
fn the_game_finds_each_part_by_its_name() {
    let parts = drawn(&mut game("assets")).unwrap();
    let found: BTreeSet<_> = parts.iter().map(|part| part.name.as_str()).collect();
    let expected = [
        "battery",
        "brake_front",
        "brake_rear",
        "cables",
        "chain",
        "dials",
        "engine",
        "exhaust",
        "fork_lower",
        "frame",
        "guard_front",
        "guard_left",
        "guard_right",
        "handlebar",
        "headlamp",
        "headlamp_glass",
        "indicator_front_left",
        "indicator_front_right",
        "indicator_rear_left",
        "indicator_rear_right",
        "kick_starter",
        "mirror_left",
        "mirror_right",
        "mudguard_front",
        "mudguard_rear",
        "plate",
        "rack",
        "seat",
        "shock_left",
        "shock_right",
        "side_cover_left",
        "side_cover_right",
        "stand",
        "swingarm",
        "tail_lamp",
        "tank",
        "tyre_front",
        "tyre_rear",
        "wheel_front",
        "wheel_rear",
    ];
    assert_eq!(found, BTreeSet::from(expected));
}

#[test]
fn the_front_wheel_is_ahead_and_the_middle_of_the_bike_is_between_the_axles() {
    let parts = drawn(&mut game("assets")).unwrap();
    let (front, rear) = (
        part(&parts, "wheel_front").unwrap().turns_at,
        part(&parts, "wheel_rear").unwrap().turns_at,
    );
    assert!(front.z < -0.6, "the front axle is at {front}");
    assert!((front.z + rear.z).abs() < 0.01, "the axles are at {front} and {rear}");
    assert!(front.x.abs() < 0.01 && rear.x.abs() < 0.01, "the axles are at {front} and {rear}");
}

#[test]
fn left_is_on_the_left() {
    let parts = drawn(&mut game("assets")).unwrap();
    assert!(ends([part(&parts, "mirror_left").unwrap()]).1.x < 0.0);
    assert!(ends([part(&parts, "mirror_right").unwrap()]).0.x > 0.0);
}

#[test]
fn a_wheel_rolls_around_its_own_z() {
    let mut app = game("assets");
    let still = drawn(&mut app).unwrap();
    let rolled = turn(&mut app, "wheel_rear", Quat::from_rotation_z(1.0)).unwrap();
    let ends_of = |parts: &[Part]| ends([part(parts, "tyre_rear").unwrap()]);
    let (one, other) = (ends_of(&still), ends_of(&rolled));
    assert!((one.0 - other.0).abs().max_element() < 0.003, "{one:?} and {other:?}");
    assert!((one.1 - other.1).abs().max_element() < 0.003, "{one:?} and {other:?}");
    let first = |parts: &[Part]| part(parts, "tyre_rear").unwrap().corners[0];
    assert!(first(&still).distance(first(&rolled)) > 0.2, "the wheel did not roll");
}

#[test]
fn the_handlebar_steers_the_front_wheel_around_its_own_y() {
    let mut app = game("assets");
    let straight = drawn(&mut app).unwrap();
    let left = turn(&mut app, "handlebar", Quat::from_rotation_y(0.4)).unwrap();
    let nose = |parts: &[Part]| {
        let tyre = part(parts, "tyre_front").unwrap();
        tyre.corners.iter().copied().min_by(|a, b| a.z.total_cmp(&b.z)).unwrap()
    };
    // A positive angle is a turn to the left, as it is for the bike.
    assert!(nose(&left).x < nose(&straight).x - 0.08, "the nose is at {}", nose(&left));
    let seat = |parts: &[Part]| ends([part(parts, "seat").unwrap()]);
    assert!(seat(&left).0.distance(seat(&straight).0) < 0.003, "the seat turned too");
}

#[test]
fn each_quality_shows_one_bike_inside_its_triangle_limit() {
    let mut app = game("assets");
    for (tier, most) in [(Quality::Low, 6_200), (Quality::High, 42_000), (Quality::Low, 6_200)] {
        let triangles = pick(&mut app, tier);
        assert!(triangles <= most, "{triangles} triangles for {tier:?}");
        let world = app.world_mut();
        assert_eq!(world.query::<&BikeModel>().iter(world).count(), 1, "{tier:?}");
    }
}

/// The boxes of the bike and of its driver, without the model: the lowest and the highest corner.
fn box_of_the_bike(app: &mut App) -> Option<(Vec3, Vec3)> {
    let world = app.world_mut();
    let bike = *world.query_filtered::<&GlobalTransform, With<Bike>>().single(world).ok()?;
    let mut boxed = world.query_filtered::<Entity, Or<(With<BikeBoxes>, With<Driver>)>>();
    let boxed: Vec<_> = boxed.iter(world).collect();
    let mut children = world.query::<&Children>();
    let mut looks = world.query::<(&Mesh3d, &GlobalTransform)>();
    let (children, looks) = (children.query(world), looks.query(world));
    let meshes = world.resource::<Assets<Mesh>>();
    let mut corners = Vec::new();
    for entity in
        boxed.iter().flat_map(|&it| std::iter::once(it).chain(children.iter_descendants(it)))
    {
        let Ok((mesh, place)) = looks.get(entity) else { continue };
        let points = meshes.get(&mesh.0)?.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
        let seen = place.reparented_to(&bike);
        corners.extend(points.iter().map(|&at| seen.transform_point(at.into())));
    }
    let ends = |(low, high): (Vec3, Vec3), at: Vec3| (low.min(at), high.max(at));
    (!corners.is_empty()).then(|| corners.into_iter().fold((Vec3::MAX, Vec3::MIN), ends))
}

fn is_the_whole_bike((low, high): (Vec3, Vec3)) -> bool {
    (high.z - low.z - bike::SIZE.z).abs() < 0.01
}

#[test]
fn the_box_shows_until_the_model_is_loaded() {
    let mut app = game("assets");
    app.update();
    assert!(is_the_whole_bike(box_of_the_bike(&mut app).unwrap()));
    drawn(&mut app).unwrap();
    assert!(!is_the_whole_bike(box_of_the_bike(&mut app).unwrap()), "the box hides the model");
}

#[test]
fn the_driver_sits_on_the_seat() {
    let mut app = game("assets");
    let seat = ends([part(&drawn(&mut app).unwrap(), "seat").unwrap()]);
    let driver = box_of_the_bike(&mut app).unwrap();
    assert!(seat.0.z < driver.0.z && driver.1.z < seat.1.z, "{driver:?} is not over {seat:?}");
    assert!((seat.0.y..seat.1.y).contains(&driver.0.y), "{driver:?} is not on {seat:?}");
}

#[test]
fn the_box_stays_when_the_model_is_missing() {
    let mut app = game("no-such-folder");
    let model = |app: &mut App| {
        let world = app.world_mut();
        let model =
            world.query_filtered::<&WorldAssetRoot, With<BikeModel>>().single(world).ok()?;
        world.resource::<AssetServer>().get_load_state(model.id())
    };
    let start = Instant::now();
    while start.elapsed() < LONGEST_LOAD && !model(&mut app).is_some_and(|it| it.is_failed()) {
        app.update();
    }
    assert!(model(&mut app).unwrap().is_failed());
    app.update();
    assert!(is_the_whole_bike(box_of_the_bike(&mut app).unwrap()));
}
