//! What follows the player when he swaps to the trail bike: its springs, its copy in the water, and
//! the bike that a thief rides away on. Without a window.

use std::time::{Duration, Instant};

use avian3d::prelude::Position;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Fitted},
    bike_joined::{BikeJoinedPlugin, Joined},
    bike_motion::BikeMotionPlugin,
    bike_view::BikeViewPlugin,
    client::Client,
    ground::Shape,
    mud_view::MudViewPlugin,
    on_foot::{ChangeSeat, HEIGHT, OnFoot},
    parts_view::PartsViewPlugin,
    quality::QualityChoice,
    rider_models::RiderModelsPlugin,
    riders::{RidersPlugin, Traffic},
    springs::Sprung,
    theft::{StolenBike, TheftPlugin, Waits},
    theft_view::TheftViewPlugin,
    view::ViewPlugin,
    walking::WalkingPlugin,
};
use benskin_sim::{
    bike_kind::BikeKind,
    quality::{Platform, Quality},
    relief::Relief,
    shop::Kit,
    theft::{CLUE, NOISE},
};
use bevy::{
    light::NotShadowCaster,
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const FRAMES_PER_SECOND: f32 = 64.0;
const LONGEST_LOAD: Duration = Duration::from_secs(60);

/// The game on flat ground, on the lowest tier of a computer, on this kind of bike.
fn game(plugins: impl FnOnce(&mut App), kind: BikeKind) -> App {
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
        PartsViewPlugin,
    ));
    plugins(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(QualityChoice { tier: Quality::Low, platform: Platform::Computer })
        .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    swap(&mut app, kind);
    app
}

fn swap(app: &mut App, kind: BikeKind) {
    let world = app.world_mut();
    let mut bikes = world.query::<&mut Fitted>();
    bikes.iter_mut(world).for_each(|mut fitted| fitted.0 = Kit::default().on(kind));
    app.update();
}

fn wait(app: &mut App, seconds: f32) {
    (0..(seconds * FRAMES_PER_SECOND) as u32).for_each(|_| app.update());
}

/// Runs the game until something is loaded.
fn until<Found>(app: &mut App, mut find: impl FnMut(&mut World) -> Option<Found>) -> Found {
    let start = Instant::now();
    while start.elapsed() < LONGEST_LOAD {
        if let Some(found) = find(app.world_mut()) {
            return found;
        }
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    unreachable!("it never came")
}

fn triangles(world: &World, mesh: &Mesh3d) -> usize {
    let mesh = world.resource::<Assets<Mesh>>().get(mesh);
    mesh.and_then(Mesh::indices).map_or(0, |indices| indices.len() / 3)
}

#[test]
fn each_bike_brings_its_own_springs() {
    let mut app = game(|_| (), BikeKind::Taxi);
    let springs = |app: &mut App| {
        let world = app.world_mut();
        world.query_filtered::<&Sprung, With<Bike>>().iter(world).next().copied()
    };
    assert_ne!(BikeKind::Trail.springs(), BikeKind::Taxi.springs());
    for kind in [BikeKind::Trail, BikeKind::Taxi] {
        swap(&mut app, kind);
        assert_eq!(springs(&mut app), Some(Sprung(kind.springs())));
    }
}

/// How many triangles the water shows of the player's bike.
fn in_the_water(world: &mut World) -> Option<usize> {
    let mut copies = world.query_filtered::<&Mesh3d, (With<Joined>, With<NotShadowCaster>)>();
    copies.iter(world).next().map(|mesh| triangles(world, mesh))
}

#[test]
fn the_water_shows_the_bike_that_the_player_rides() {
    let copies = BikeKind::ALL.map(|kind| {
        let mut app = game(|app| _ = app.add_plugins((MudViewPlugin, BikeJoinedPlugin)), kind);
        until(&mut app, in_the_water)
    });
    assert!(copies.iter().all(|copy| (1_000..7_000).contains(copy)), "{copies:?}");
    assert_ne!(copies[0], copies[1], "both kinds show the same bike");
}

/// The triangles of the largest mesh on the stolen bike, once it is more than a stand-in.
fn stolen(world: &mut World) -> Option<usize> {
    let bike = world.query_filtered::<Entity, With<StolenBike>>().single(world).ok()?;
    let mut children = world.query::<&Children>();
    let mut meshes = world.query::<&Mesh3d>();
    let largest = children
        .query(world)
        .iter_descendants(bike)
        .filter_map(|part| meshes.get(world, part).ok())
        .map(|mesh| triangles(world, mesh))
        .max();
    largest.filter(|&most| most > 3_000)
}

#[test]
fn a_thief_rides_away_on_the_trail_bike() {
    let theft = |app: &mut App| {
        app.add_plugins((RidersPlugin, TheftPlugin, RiderModelsPlugin, WalkingPlugin))
            .add_plugins(TheftViewPlugin)
            .insert_resource(Traffic::EMPTY);
    };
    let mut app = game(theft, BikeKind::Trail);
    wait(&mut app, 0.5);
    app.world_mut().write_message(ChangeSeat);
    wait(&mut app, 1.5);
    let world = app.world_mut();
    let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    clients.into_iter().for_each(|client| world.entity_mut(client).despawn());
    let away = Vec3::new(4.0, HEIGHT / 2.0, 30.0);
    let mut drivers = world.query_filtered::<&mut Position, With<OnFoot>>();
    drivers.iter_mut(world).for_each(|mut place| place.0 = away);
    let bikes: Vec<_> = world.query_filtered::<Entity, With<Bike>>().iter(world).collect();
    // A thief comes at once, and a colleague lends his bike for the chase.
    bikes
        .into_iter()
        .for_each(|bike| _ = world.entity_mut(bike).insert(Waits::new(false, 0.0, 0.0)));
    wait(&mut app, CLUE + NOISE + 0.5);
    let whole = until(&mut app, stolen);
    // The light copy without its stand.
    assert!((5_000..6_200).contains(&whole), "{whole} triangles");
}
