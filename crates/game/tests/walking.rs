//! Looks at the animals and at the handcart that cross the street, without a window.

use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

use benskin::{
    SimulationPlugin,
    bike_view::BikeViewPlugin,
    crossing::{Crosser, CrossingPlugin, Crossings, add_party},
    crossing_view::CrossingViewPlugin,
    ground::Shape,
    hazard::Goat,
    pedestrians::Pedestrian,
    quality::QualityChoice,
    view::ViewPlugin,
    walking::{Model, Shown, StandIn, WalkingPlugin},
};
use benskin_sim::{
    crossing::{Kind, Who},
    quality::{Platform, Quality},
};
use bevy::{
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(60);
/// All are near enough to the start of the player to act.
const HERD: f32 = -20.0;
const CART: f32 = -45.0;
const HENS: f32 = -60.0;

/// The game with a herd, a handcart and hens, but no window and no graphics card.
fn game(asset_folder: &str) -> App {
    game_with(
        asset_folder,
        &[(Kind::Herd, 2, HERD), (Kind::Handcart, 2, CART), (Kind::Hens, 2, HENS)],
    )
}

/// The same with these parties: who, their seed and their place along the street.
fn game_with(asset_folder: &str, parties: &[(Kind, u64, f32)]) -> App {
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
        CrossingPlugin,
        CrossingViewPlugin,
        WalkingPlugin,
    ))
    .insert_resource(Crossings::EMPTY)
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
    app.finish();
    app.cleanup();
    app.update();
    let shape = app.world().resource::<Shape>().clone();
    let mut commands = app.world_mut().commands();
    for &(kind, seed, z) in parties {
        add_party(&mut commands, &shape, kind, seed, z);
    }
    app.world_mut().flush();
    app
}

fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
    app.world_mut().query_filtered::<(), F>().iter(app.world()).count()
}

/// How many plain shapes are drawn.
fn plain_shapes(app: &mut App) -> usize {
    let world = app.world_mut();
    let mut looks = world.query_filtered::<&Visibility, With<StandIn>>();
    looks.iter(world).filter(|look| **look != Visibility::Hidden).count()
}

/// The game once every model is there.
fn loaded() -> App {
    with_models(game("assets"))
}

fn with_models(mut app: App) -> App {
    let start = Instant::now();
    while count::<With<Model>>(&mut app) == 0
        || count::<(With<Model>, Without<Shown>)>(&mut app) > 0
    {
        assert!(start.elapsed() < LONGEST_LOAD, "a model never came");
        app.update();
    }
    // The coats come just after the models.
    (0..4).for_each(|_| app.update());
    app
}

/// The turn of everything below the models of `who` that has a name starting with `part`.
fn turns(app: &mut App, who: Who, part: &str) -> Vec<Quat> {
    let world = app.world_mut();
    let mut bodies = world.query::<(Entity, &Crosser)>();
    let mut children = world.query::<&Children>();
    let mut parts = world.query::<(&Name, &Transform)>();
    let children = children.query(world);
    bodies
        .iter(world)
        .filter(|(_, crosser)| crosser.who == who)
        .flat_map(|(body, _)| children.iter_descendants(body).collect::<Vec<_>>())
        .filter_map(|entity| parts.get(world, entity).ok())
        .filter(|(name, _)| name.starts_with(part))
        .map(|(_, place)| place.rotation)
        .collect()
}

/// Lets the game run until someone of this kind walks, and compares a part before and after.
fn moves(app: &mut App, who: Who, part: &str) -> bool {
    for _ in 0..64 * 30 {
        app.update();
        let world = app.world_mut();
        if world.query::<&Crosser>().iter(world).any(|it| it.who == who && it.moves) {
            break;
        }
    }
    let before = turns(app, who, part);
    (0..16).for_each(|_| app.update());
    let after = turns(app, who, part);
    assert!(!before.is_empty(), "{who:?} has no part {part}");
    before.iter().zip(&after).any(|(before, after)| before.angle_between(*after) > 0.05)
}

fn on_a_phone(tier: Quality) -> QualityChoice {
    QualityChoice { tier, platform: Platform::Phone }
}

#[test]
fn every_animal_and_the_handcart_show_their_model_and_no_box() {
    let mut app = loaded();
    // Four zebus and their herder, a hen with three chicks, a cart, the man who pushes it, and three goats.
    assert_eq!(count::<With<Shown>>(&mut app), 14);
    assert_eq!(plain_shapes(&mut app), 0);
}

/// The herd is near the player, and everyone else is not.
#[test]
fn only_the_lowest_tier_draws_plain_shapes_far_away() {
    let mut app = loaded();
    app.insert_resource(on_a_phone(Quality::Low));
    app.update();
    // A hen with three chicks, the cart, and three goats.
    assert_eq!(plain_shapes(&mut app), 8);
    app.insert_resource(on_a_phone(Quality::Medium));
    app.update();
    assert_eq!(plain_shapes(&mut app), 0);
}

/// The triangles of the models of each body of this kind.
fn triangles(app: &mut App, who: Who) -> Vec<usize> {
    let world = app.world_mut();
    let mut bodies = world.query::<(Entity, &Crosser)>();
    let mut children = world.query::<&Children>();
    let mut meshes = world.query_filtered::<&Mesh3d, Without<StandIn>>();
    let children = children.query(world);
    let shapes = world.resource::<Assets<Mesh>>();
    bodies
        .iter(world)
        .filter(|(_, crosser)| crosser.who == who)
        .map(|(body, _)| {
            children
                .iter_descendants(body)
                .filter_map(|part| shapes.get(&meshes.get(world, part).ok()?.0)?.indices())
                .map(|corners| corners.len() / 3)
                .sum()
        })
        .collect()
}

#[test]
fn the_lowest_tier_draws_lighter_zebus_and_a_lighter_pusher() {
    let mut app = loaded();
    let full = [Who::Zebu, Who::Handcart].map(|who| triangles(&mut app, who));
    assert_eq!(full[0].len(), 4);
    app.insert_resource(on_a_phone(Quality::Low));
    let start = Instant::now();
    let is_light = |app: &mut App| {
        triangles(app, Who::Zebu).iter().all(|&it| it > 0 && it <= 1_500)
            && triangles(app, Who::Handcart).iter().all(|&it| it > 0 && it + 1_800 < full[1][0])
    };
    while !is_light(&mut app) {
        assert!(start.elapsed() < LONGEST_LOAD, "a light model never came");
        app.update();
    }
    (0..4).for_each(|_| app.update());
    assert_eq!(count::<With<Shown>>(&mut app), 14);
    assert!(moves(&mut app, Who::Zebu, "frontUpr"));

    // A better tier brings the full models back.
    app.insert_resource(on_a_phone(Quality::Medium));
    let start = Instant::now();
    while [Who::Zebu, Who::Handcart].map(|who| triangles(&mut app, who)) != full {
        assert!(start.elapsed() < LONGEST_LOAD, "a full model never came back");
        app.update();
    }
    (0..4).for_each(|_| app.update());
    assert!(moves(&mut app, Who::Handcart, "mixamorig:LeftUpLeg"));
}

/// Asks again for the scene of each thing that hangs on a part of a model, as while its file loads.
fn ask_again_for_what_they_hold(
    parents: Query<&ChildOf>,
    models: Query<(), With<Model>>,
    mut held: Query<(Entity, &mut WorldAssetRoot), Without<Model>>,
) {
    for (thing, mut scene) in &mut held {
        if parents.iter_ancestors(thing).any(|it| models.contains(it)) {
            scene.set_changed();
        }
    }
}

/// The scene of the thing used to spawn on a hand that was gone, which stopped the game.
#[test]
fn a_new_quality_while_the_things_they_hold_still_load_keeps_the_game_running() {
    let mut app = loaded();
    app.add_systems(PreUpdate, ask_again_for_what_they_hold);
    app.insert_resource(QualityChoice(Quality::Low));
    let start = Instant::now();
    while triangles(&mut app, Who::Zebu).iter().any(|&it| it == 0 || it > 1_500) {
        assert!(start.elapsed() < LONGEST_LOAD, "a light model never came");
        app.update();
    }
    (0..60).for_each(|_| app.update());
    assert_eq!(count::<With<Shown>>(&mut app), 14);
}

#[test]
fn the_legs_move_and_the_wheels_turn_when_they_cross() {
    let mut app = loaded();
    assert!(moves(&mut app, Who::Zebu, "frontUpr"));
    assert!(moves(&mut app, Who::Handcart, "mixamorig:LeftUpLeg"));
    assert!(moves(&mut app, Who::Handcart, "wheel_left"));
    assert!(moves(&mut app, Who::Hen, "leg"));
}

#[test]
fn zebus_do_not_all_have_the_same_coat() {
    let mut app = loaded();
    let world = app.world_mut();
    let mut bodies = world.query::<(Entity, &Crosser)>();
    let mut children = world.query::<&Children>();
    let mut paints = world.query_filtered::<&MeshMaterial3d<StandardMaterial>, Without<StandIn>>();
    let children = children.query(world);
    let coats: std::collections::HashSet<_> = bodies
        .iter(world)
        .filter(|(_, crosser)| crosser.who == Who::Zebu)
        .flat_map(|(body, _)| children.iter_descendants(body).collect::<Vec<_>>())
        .filter_map(|part| paints.get(world, part).ok().map(|paint| paint.0.id()))
        .collect();
    assert_eq!(coats.len(), 3);
}

/// A bike that touches the cart, its man or a zebu must touch what the player sees.
#[test]
fn a_model_is_as_long_as_what_a_bike_hits() {
    let mut app = loaded();
    let world = app.world_mut();
    let mut bodies = world.query::<(Entity, &Crosser)>();
    let mut children = world.query::<&Children>();
    let mut meshes = world.query::<&Mesh3d>();
    let mut models = world.query::<(&Model, &Transform)>();
    let mut places = world.query::<&Transform>();
    let mut parents = world.query::<&ChildOf>();
    let (children, parents) = (children.query(world), parents.query(world));
    let shapes = world.resource::<Assets<Mesh>>();
    for who in [Who::Zebu, Who::Handcart] {
        let Some((body, _)) = bodies.iter(world).find(|(_, crosser)| crosser.who == who) else {
            panic!("no {who:?}");
        };
        let (mut front, mut back, mut low) = (f32::MAX, f32::MIN, f32::MAX);
        for &child in children.get(body).into_iter().flatten() {
            let Ok((model, place)) = models.get(world, child) else { continue };
            for part in children.iter_descendants(child) {
                let Ok(mesh) = meshes.get(world, part) else { continue };
                let Some(points) = shapes
                    .get(&mesh.0)
                    .and_then(|mesh| mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3())
                else {
                    continue;
                };
                // The wheels are below a part that is not at the origin of the model. The corners
                // of a skinned mesh do not follow the nodes above them.
                let is_wheel = *model == Model::Handcart;
                let above = parents.iter_ancestors(part).take_while(|&above| above != child);
                let offset: Vec3 = std::iter::once(part)
                    .chain(above)
                    .filter(|_| is_wheel)
                    .filter_map(|it| places.get(world, it).ok())
                    .map(|place| place.translation)
                    .sum();
                for &point in points {
                    let at = place.transform_point(offset + Vec3::from(point));
                    (front, back, low) = (front.min(at.z), back.max(at.z), low.min(at.y));
                }
            }
            assert!(place.translation.y < 0.0, "{model:?}");
        }
        let [length, height, _] = who.size();
        assert!((front + length / 2.0).abs() < 0.3, "{who:?} starts at {front}");
        assert!((back - length / 2.0).abs() < 0.3, "{who:?} ends at {back}");
        assert!((low + height / 2.0).abs() < 0.02, "{who:?} stands at {low}");
    }
}

/// Enough parties to see all ten. The seed of a party chooses who is in it.
fn everyone() -> App {
    let walkers = (0..3).map(|seed| (Kind::Walker, seed, -20.0 - 4.0 * seed as f32));
    let pupils = [(Kind::Pupils, 2, -36.0)];
    let children = [(Kind::ChildrenAtPlay, 1, -44.0), (Kind::ChildrenAtPlay, 2, -50.0)];
    let parties: Vec<_> =
        walkers.chain(pupils).chain(children).chain([(Kind::Herd, 2, -60.0)]).collect();
    with_models(game_with("assets", &parties))
}

#[test]
fn everyone_who_crosses_has_a_model_and_a_pose_to_wait_in() {
    let mut app = everyone();
    let world = app.world_mut();
    let mut models = world.query::<&Model>();
    let there: HashSet<Pedestrian> = models
        .iter(world)
        .filter_map(|model| if let Model::Pedestrian(who) = model { Some(*who) } else { None })
        .collect();
    assert_eq!(there.len(), Pedestrian::ALL.len(), "{there:?}");
    assert_eq!(plain_shapes(&mut app), 0);
    // A clip that is not in the file would leave them in a T-pose.
    for who in [Who::Adult, Who::LeadingPupil, Who::Pupil, Who::Child, Who::Herder] {
        let arms = turns(&mut app, who, "mixamorig:LeftArm");
        assert!(!arms.is_empty(), "{who:?}");
        for arm in arms {
            assert!(arm.angle_between(Quat::IDENTITY) > 0.3, "{who:?} stands in a T-pose");
        }
    }
}

#[test]
fn the_things_they_hold_hang_from_their_hand_and_the_tyre_rolls() {
    let mut app = everyone();
    let world = app.world_mut();
    let mut names = world.query::<(&Name, &ChildOf)>();
    let mut held: Vec<_> = names
        .iter(world)
        .filter(|(name, _)| name.starts_with("models/prop-"))
        .map(|(name, hand)| (name.to_string(), hand.parent()))
        .collect();
    held.sort();
    held.dedup_by(|one, other| one.0 == other.0);
    assert_eq!(held.len(), 5, "{held:?}");
    for (name, hand) in held {
        let hand = names.get(world, hand).map(|it| it.0.to_string()).unwrap_or_default();
        assert!(hand.ends_with("Hand"), "{name} hangs from {hand}");
    }
    let tyre = |app: &mut App| {
        let world = app.world_mut();
        let mut models = world.query::<(&Model, &Transform)>();
        let tyre = models.iter(world).find(|(model, _)| **model == Model::Tyre);
        tyre.map(|(_, place)| place.rotation).unwrap_or_default()
    };
    let before = tyre(&mut app);
    assert!((0..64 * 30).any(|_| {
        app.update();
        tyre(&mut app).angle_between(before) > 1.0
    }));
}

#[test]
fn without_the_files_the_plain_shapes_stay() {
    let mut app = game("no-assets-here");
    for _ in 0..300 {
        app.update();
    }
    assert_eq!(count::<With<Shown>>(&mut app), 0);
    let goats = count::<With<Goat>>(&mut app);
    // Four zebus and their herder, a hen with three chicks, the cart, and the goats.
    assert_eq!(plain_shapes(&mut app), 10 + goats);
}
