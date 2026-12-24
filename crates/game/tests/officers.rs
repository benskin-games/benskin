//! Looks at the officers of a police check and at the thief's accomplice, without a window.

use std::time::{Duration, Instant};

use avian3d::prelude::LinearVelocity;
use benskin::{
    SimulationPlugin,
    bike::Bike,
    ground::Shape,
    police::{Check, PolicePlugin},
    police_view::PoliceViewPlugin,
    view::ViewPlugin,
    walking::{Model, Shown, StandIn, WalkingPlugin},
};
use benskin_sim::checkpoint::Officer;
use bevy::{
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(60);
const LINE: f32 = -60.0;
/// On the main street, before anyone watches.
const FAR: f32 = LINE + 55.0;
/// Near enough to be watched, and too far for a stop to be an answer.
const WATCHED: f32 = LINE + 25.0;
/// A stop here is an answer.
const NEAR: f32 = LINE + 8.0;

/// The game with one check by each of these officers in turn, but no window and no graphics card.
fn game(officers: &[Officer]) -> App {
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
        PolicePlugin,
        PoliceViewPlugin,
        WalkingPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    app.update();
    for &officer in officers {
        let height = app.world().resource::<Shape>().0.height(0.0, LINE);
        let line = Transform::from_xyz(0.0, height, LINE);
        app.world_mut().spawn((Check::new(officer, 1.0), line, Visibility::default()));
        wait_at(&mut app, FAR, 1);
    }
    let start = Instant::now();
    while people(&mut app).is_empty() || !all_there(&mut app) {
        assert!(start.elapsed() < LONGEST_LOAD, "a model never came");
        app.update();
    }
    wait_at(&mut app, FAR, 30);
    app
}

/// The people of the checks and their cars, officers first. The goats of the street are not among them.
fn people(app: &mut App) -> Vec<Model> {
    let world = app.world_mut();
    let mut models = world.query::<&Model>();
    let mut people: Vec<_> = models.iter(world).copied().filter(is_from_a_check).collect();
    people.sort_by_key(|model| !matches!(model, Model::Officer(_)));
    people
}

fn is_from_a_check(model: &Model) -> bool {
    matches!(model, Model::Officer(_) | Model::Accomplice | Model::Bandit | Model::PoliceCar)
}

fn all_there(app: &mut App) -> bool {
    let world = app.world_mut();
    world.query_filtered::<(), (With<Model>, Without<Shown>)>().iter(world).next().is_none()
}

/// Keeps the bike at rest here for some frames.
fn wait_at(app: &mut App, z: f32, frames: u32) {
    for _ in 0..frames {
        let world = app.world_mut();
        let height = world.resource::<Shape>().0.height(0.0, z) + 0.55;
        let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
        for (mut place, mut velocity) in bikes.iter_mut(world) {
            place.translation = Vec3::new(0.0, height, z);
            velocity.0 = Vec3::ZERO;
        }
        app.update();
    }
}

/// How high the highest hand of anyone is, above the head of the same person.
fn hand_above_head(app: &mut App) -> f32 {
    let world = app.world_mut();
    let mut bones = world.query::<(&Name, &GlobalTransform)>();
    let highest = |part: &str| {
        let bones = bones.iter(world).filter(|(name, _)| name.ends_with(part));
        bones.map(|(_, place)| place.translation().y).fold(f32::MIN, f32::max)
    };
    let [left, right, head] =
        ["mixamorig:LeftHand", "mixamorig:RightHand", "mixamorig:Head"].map(highest);
    left.max(right) - head
}

#[test]
fn each_officer_is_a_model_who_holds_a_hand_up_while_the_player_comes() {
    for officer in [Officer::Honest, Officer::Corrupt] {
        let mut app = game(&[officer]);
        let car = (officer == Officer::Honest).then_some(Model::PoliceCar);
        let expected: Vec<_> = [Model::Officer(officer)].into_iter().chain(car).collect();
        assert_eq!(people(&mut app), expected);
        let world = app.world_mut();
        let mut boxes = world.query_filtered::<&Visibility, With<StandIn>>();
        assert!(boxes.iter(world).all(|look| *look == Visibility::Hidden), "{officer:?} in boxes");

        let before = hand_above_head(&mut app);
        assert!(before < -0.2, "{officer:?} has a hand up for nobody: {before}");
        wait_at(&mut app, WATCHED, 64);
        let now = hand_above_head(&mut app);
        assert!(now > before + 0.3, "{officer:?} does not ask to stop: {before}, then {now}");
        // The answer.
        wait_at(&mut app, NEAR, 64 * 3);
        let after = hand_above_head(&mut app);
        assert!((after - before).abs() < 0.1, "{officer:?} still has a hand up: {after}");
    }
}

#[test]
fn the_accomplice_covers_his_face_only_after_the_player_stopped() {
    let mut app = game(&[Officer::Impostor]);
    let thief = Model::Officer(Officer::Impostor);
    wait_at(&mut app, WATCHED, 64);
    assert_eq!(people(&mut app), [thief, Model::Accomplice]);
    wait_at(&mut app, NEAR, 64 * 2);
    assert_eq!(people(&mut app), [thief, Model::Bandit]);
    assert!(all_there(&mut app));
}

/// The force would say who is honest if each kind of officer had their own.
#[test]
fn the_same_kind_of_officer_wears_the_uniform_of_any_force() {
    let mut app = game(&[Officer::Honest; 5]);
    let world = app.world_mut();
    let mut models = world.query::<(Entity, &Model)>();
    let mut children = world.query::<&Children>();
    let mut paints = world.query::<&MeshMaterial3d<StandardMaterial>>();
    let children = children.query(world);
    let coats: std::collections::HashSet<_> = models
        .iter(world)
        .filter(|(_, model)| matches!(model, Model::Officer(_)))
        .flat_map(|(model, _)| children.iter_descendants(model).collect::<Vec<_>>())
        .filter_map(|part| paints.get(world, part).ok().map(|paint| paint.0.id()))
        .collect();
    assert_eq!(coats.len(), 4);
}
