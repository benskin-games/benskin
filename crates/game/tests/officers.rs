//! Looks at the officers of a police check and at the thief's accomplice, without a window.

use std::time::{Duration, Instant};

use avian3d::prelude::LinearVelocity;
use benskin::{
    SimulationPlugin,
    bike::Bike,
    ground::Shape,
    police::{Check, PolicePlugin},
    police_view::PoliceViewPlugin,
    rider_models::RiderModelsPlugin,
    view::ViewPlugin,
    walking::{Model, Shown, StandIn, WalkingPlugin},
};
use benskin_sim::{
    checkpoint::Officer,
    spots::{LENGTH, ROOM},
};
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
        RiderModelsPlugin,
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

/// How high the highest hand of the officer is, above their head. A colleague on a bike is there too.
fn hand_above_head(app: &mut App) -> f32 {
    let world = app.world_mut();
    let mut bones = world.query::<(Entity, &Name, &GlobalTransform)>();
    let mut models = world.query::<&Model>();
    let mut parents = world.query::<&ChildOf>();
    let (models, parents) = (models.query(world), parents.query(world));
    let highest = |part: &str| {
        let bones = bones.iter(world).filter(|(bone, name, _)| {
            let mut above = parents.iter_ancestors(*bone);
            name.ends_with(part) && above.any(|it| matches!(models.get(it), Ok(Model::Officer(_))))
        });
        bones.map(|(.., place)| place.translation().y).fold(f32::MIN, f32::max)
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

/// The mesh of what lies and stands around the line of the only check.
fn scene(app: &mut App) -> Mesh {
    let world = app.world_mut();
    let mut checks = world.query_filtered::<&Mesh3d, With<Check>>();
    let mesh = checks.single(world).map(|it| it.0.clone());
    let meshes = world.resource::<Assets<Mesh>>();
    mesh.ok().and_then(|it| meshes.get(&it)).cloned().unwrap_or_else(|| Cuboid::default().into())
}

/// Beside a small street, the houses start where this room ends. The budget is 90,000 triangles for the
/// whole street.
#[test]
fn what_is_around_a_check_fits_in_its_room_and_tells_who_it_is() {
    let counts = [Officer::Honest, Officer::Corrupt, Officer::Impostor].map(|who| {
        let mesh = scene(&mut game(&[who]));
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        for [x, _, z] in places {
            let fits = *x <= ROOM && (-LENGTH.1..=LENGTH.0).contains(z);
            assert!(fits, "{who:?} at {x}, {z}");
        }
        mesh.triangles().unwrap().count()
    });
    assert!(counts.iter().all(|count| (200..2_000).contains(count)), "{counts:?}");
    assert!(counts[0] != counts[1] && counts[1] != counts[2] && counts[0] != counts[2]);
}

/// The names of whatever hangs on the check, with how many bikes and riders are below each.
fn below(app: &mut App, name: &str) -> (usize, usize) {
    let world = app.world_mut();
    let mut names = world.query::<(Entity, &Name)>();
    let found: Vec<_> =
        names.iter(world).filter(|it| it.1.as_str() == name).map(|it| it.0).collect();
    let mut all = world.query::<(Entity, Option<&Model>, Has<Mesh3d>, Has<StandIn>)>();
    let mut parents = world.query::<&ChildOf>();
    let mut counts = (0, 0);
    for (entity, model, is_seen, stands_in) in all.iter(world) {
        if parents.query(world).iter_ancestors(entity).any(|it| found.contains(&it)) {
            counts.0 += usize::from(matches!(model, Some(Model::Rider(_))));
            counts.1 += usize::from(is_seen && !stands_in);
        }
    }
    counts
}

#[test]
fn a_colleague_on_a_real_bike_warns_the_player() {
    let mut app = game(&[Officer::Honest]);
    let (riders, meshes) = below(&mut app, "Colleague");
    assert_eq!(riders, 1);
    // The rider, the bike, its wheels and the lamp.
    assert!(meshes >= 5, "{meshes} meshes");
    let world = app.world_mut();
    let mut shapes = world.query_filtered::<(&ChildOf, &Visibility), With<StandIn>>();
    let mut names = world.query::<&Name>();
    let names = names.query(world);
    let mut mine = shapes
        .iter(world)
        .filter(|(body, _)| names.get(body.parent()).is_ok_and(|it| it.as_str() == "Colleague"));
    assert!(mine.next().is_some_and(|(_, look)| *look == Visibility::Hidden));
}

#[test]
fn only_a_thief_in_uniform_has_a_bike_ready() {
    for (who, has_one) in
        [(Officer::Honest, false), (Officer::Corrupt, false), (Officer::Impostor, true)]
    {
        let (_, meshes) = below(&mut game(&[who]), "Getaway bike");
        assert_eq!(meshes > 0, has_one, "{who:?}");
    }
}
