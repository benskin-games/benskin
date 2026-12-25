//! Breaks and repairs the model of the bike, without a window.

use std::time::{Duration, Instant};

use benskin::{
    SimulationPlugin,
    bike::Bike,
    bike_motion::BikeMotionPlugin,
    bike_view::{BikeModel, BikeViewPlugin},
    parts::{Damage, PartBroke},
    parts_view::{PartsViewPlugin, Smashed},
    pieces::Piece,
    view::ViewPlugin,
};
use benskin_sim::parts::{Broken, Part};
use bevy::{
    asset::AssetId,
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(60);
const FRAME: Duration = Duration::from_micros(16_667);
/// Two seconds of the game: the bike has landed and its suspension is still.
const FRAMES_TO_SETTLE: usize = 120;

/// The game once the model of its bike is there, but with no window and no graphics card.
fn game() -> App {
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
    ));
    app.finish();
    app.cleanup();
    let start = Instant::now();
    while looks(&mut app).is_empty() && start.elapsed() < LONGEST_LOAD {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    // From here each frame takes the same time, however busy the computer is.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    (0..FRAMES_TO_SETTLE).for_each(|_| app.update());
    app
}

/// The name of a part, its mesh, its place inside what holds it, and whether it shows.
type Look = (String, AssetId<Mesh>, Transform, bool);

/// Everything drawn for the model.
fn looks(app: &mut App) -> Vec<Look> {
    let world = app.world_mut();
    let Ok(model) = world.query_filtered::<Entity, With<BikeModel>>().single(world) else {
        return Vec::new();
    };
    let mut children = world.query::<&Children>();
    let mut drawn = world.query::<(&Mesh3d, &Visibility, &ChildOf)>();
    let mut named = world.query::<(&Name, &Transform)>();
    let (children, drawn, named) = (children.query(world), drawn.query(world), named.query(world));
    children
        .iter_descendants(model)
        .filter_map(|part| {
            let (mesh, visibility, holder) = drawn.get(part).ok()?;
            let (name, place) = named.get(holder.parent()).ok()?;
            Some((name.to_string(), mesh.id(), *place, *visibility != Visibility::Hidden))
        })
        .collect()
}

fn set(app: &mut App, broken: Broken) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Damage, With<Bike>>();
    bikes.iter_mut(world).for_each(|mut damage| damage.0 = broken);
    app.update();
}

fn smashed(app: &mut App) -> Vec<Part> {
    let world = app.world_mut();
    world.query::<&Smashed>().iter(world).map(|smashed| smashed.0).collect()
}

/// The suspension still moves the wheels a little.
fn is_same(one: &[Look], other: &[Look]) -> bool {
    let is_near = |one: &Transform, other: &Transform| {
        one.translation.distance(other.translation) < 0.08
            && one.rotation.angle_between(other.rotation) < 0.05
    };
    one.len() == other.len()
        && one.iter().zip(other).all(|(one, other)| {
            (&one.0, one.1, one.3) == (&other.0, other.1, other.3) && is_near(&one.2, &other.2)
        })
}

#[test]
fn each_broken_part_changes_the_bike_and_its_repair_makes_it_whole() {
    let mut app = game();
    let whole = looks(&mut app);
    assert!(!whole.is_empty(), "the model is missing");
    for part in Part::ALL {
        set(&mut app, Broken::default().with(part));
        assert!(!is_same(&looks(&mut app), &whole), "{part:?} looks whole");
        set(&mut app, Broken::default());
        assert!(is_same(&looks(&mut app), &whole), "{part:?} still looks broken");
    }
}

#[test]
fn a_smashed_part_takes_the_place_of_the_whole_one() {
    let mut app = game();
    set(&mut app, Broken::default().with(Part::Mirror));
    let mirrors: Vec<_> =
        looks(&mut app).into_iter().filter(|look| look.0 == "mirror_left").collect();
    assert_eq!(mirrors.len(), 2);
    assert_eq!(mirrors.iter().filter(|look| look.3).count(), 1, "one of them shows");
    assert_eq!(smashed(&mut app), [Part::Mirror]);
}

#[test]
fn one_repair_leaves_the_other_broken_part_as_it_is() {
    let mut app = game();
    set(&mut app, Broken::default().with(Part::Seat).with(Part::Mirror));
    assert_eq!(smashed(&mut app).len(), 2);
    set(&mut app, Broken::default().with(Part::Seat));
    assert_eq!(smashed(&mut app), [Part::Seat]);
}

#[test]
fn pieces_fly_off_when_a_part_breaks_and_go_away() {
    let mut app = game();
    app.world_mut().write_message(PartBroke(Part::Mirror));
    app.update();
    let count = |app: &mut App| {
        let world = app.world_mut();
        world.query::<&Piece>().iter(world).count()
    };
    assert!(count(&mut app) > 1, "fragments of the mirror");
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)));
    (0..60).for_each(|_| app.update());
    assert_eq!(count(&mut app), 0);
}
