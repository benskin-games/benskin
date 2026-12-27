//! Looks at what each level of quality draws of those who cross.

use bevy::camera::visibility::RenderLayers;

use super::*;

/// Lets a new choice of quality reach every model.
fn settle(app: &mut App) {
    (0..4).for_each(|_| app.update());
}

/// The game that has this quality from its start, so no model waits for the file of another level.
fn loaded_from_the_start(level: QualityChoice) -> App {
    let mut app = game("assets");
    app.insert_resource(level);
    with_models(app)
}

/// The herd is near the player, and everyone else is not.
#[test]
fn only_the_lowest_tier_draws_plain_shapes_far_away() {
    let mut app = loaded();
    app.insert_resource(on_a_phone(Quality::Low));
    // Light copies may be loaded already, so models change first.
    settle(&mut app);
    // A hen with three chicks, the cart, and three goats.
    assert_eq!(plain_shapes(&mut app), 8);
    app.insert_resource(on_a_phone(Quality::Medium));
    settle(&mut app);
    assert_eq!(plain_shapes(&mut app), 0);
}

/// The triangles of the models of each body of this kind that the camera of the player shows. The water
/// has copies of its own, on another layer.
pub fn triangles(app: &mut App, who: Who) -> Vec<usize> {
    let world = app.world_mut();
    let mut bodies = world.query::<(Entity, &Crosser)>();
    let mut children = world.query::<&Children>();
    let mut meshes = world.query_filtered::<(&Mesh3d, Option<&RenderLayers>), Without<StandIn>>();
    let children = children.query(world);
    let shapes = world.resource::<Assets<Mesh>>();
    bodies
        .iter(world)
        .filter(|(_, crosser)| crosser.who == who)
        .map(|(body, _)| {
            children
                .iter_descendants(body)
                .filter_map(|part| meshes.get(world, part).ok())
                .filter(|(_, layers)| {
                    layers.is_none_or(|it| it.intersects(&RenderLayers::layer(0)))
                })
                .filter_map(|(mesh, _)| shapes.get(&mesh.0)?.indices())
                .map(|corners| corners.len() / 3)
                .sum()
        })
        .collect()
}

#[test]
fn the_lowest_tier_draws_lighter_zebus_and_a_lighter_pusher() {
    // The levels in the middle draw light copies far away.
    let mut app = loaded_from_the_start(at_the_best());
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
    // Only the plain file of the handcart holds its picture.
    assert!(is_painted(&mut app, Model::Handcart));

    // The best tier brings the full models back. A zebu that has come nearer since wears its fine copy,
    // with even more triangles.
    app.insert_resource(at_the_best());
    let start = Instant::now();
    let is_full = |app: &mut App| {
        triangles(app, Who::Zebu).iter().all(|&it| it >= 4_500)
            && triangles(app, Who::Handcart) == full[1]
    };
    while !is_full(&mut app) {
        assert!(start.elapsed() < LONGEST_LOAD, "a full model never came back");
        app.update();
    }
    (0..4).for_each(|_| app.update());
    assert!(moves(&mut app, Who::Handcart, "mixamorig:LeftUpLeg"));
}

/// The handcart stands 45 m away.
#[test]
fn the_middle_tier_draws_whoever_is_far_away_with_fewer_triangles() {
    let mut app = loaded_from_the_start(at_the_best());
    app.insert_resource(on_a_phone(Quality::Medium));
    let start = Instant::now();
    // The light copies of the cart and of the man who pushes it.
    while triangles(&mut app, Who::Handcart)[0] > 1_600 + 2_800 {
        assert!(start.elapsed() < LONGEST_LOAD, "the light copy never came");
        app.update();
    }
    assert_eq!(plain_shapes(&mut app), 0);
}

/// Whoever comes into view must not show all their triangles in the first frame.
#[test]
fn whoever_is_hidden_and_far_away_wears_fewer_triangles_already() {
    let mut app = loaded_from_the_start(at_the_best());
    let world = app.world_mut();
    let mut bodies = world.query_filtered::<(&Crosser, &mut Visibility), With<Crosser>>();
    for (crosser, mut visibility) in bodies.iter_mut(world) {
        if crosser.who == Who::Handcart {
            *visibility = Visibility::Hidden;
        }
    }
    app.insert_resource(on_a_phone(Quality::Medium));
    let start = Instant::now();
    while triangles(&mut app, Who::Handcart)[0] > 1_600 + 2_800 {
        assert!(start.elapsed() < LONGEST_LOAD, "they keep all their triangles while hidden");
        app.update();
    }
}

/// Whether each part of this model wears a picture, and one that says how it shines.
fn is_painted(app: &mut App, model: Model) -> bool {
    let world = app.world_mut();
    let mut models = world.query::<(Entity, &Model)>();
    let mut children = world.query::<&Children>();
    let mut paints = world.query::<&MeshMaterial3d<StandardMaterial>>();
    let children = children.query(world);
    let materials = world.resource::<Assets<StandardMaterial>>();
    let mut parts = models
        .iter(world)
        .filter(|(_, it)| **it == model)
        .flat_map(|(entity, _)| children.iter_descendants(entity))
        .filter_map(|part| materials.get(&paints.get(world, part).ok()?.0))
        .peekable();
    parts.peek().is_some()
        && parts
            .all(|it| it.base_color_texture.is_some() && it.metallic_roughness_texture.is_some())
}

/// The cart comes with the man who pushes it.
#[test]
fn a_strong_computer_shows_people_near_the_camera_with_twice_the_triangles() {
    let mut app = loaded_from_the_start(at_the_best());
    let start = Instant::now();
    while triangles(&mut app, Who::Handcart).iter().any(|&it| it < 24_000) {
        assert!(start.elapsed() < LONGEST_LOAD, "the fine man never came");
        app.update();
    }
    app.insert_resource(on_a_phone(Quality::Low));
    let start = Instant::now();
    // The light copies load from files, so they need more frames on a slow machine.
    while !triangles(&mut app, Who::Handcart).iter().all(|&it| it > 0 && it < 24_000) {
        assert!(start.elapsed() < LONGEST_LOAD, "the fine man never left");
        app.update();
    }
}
