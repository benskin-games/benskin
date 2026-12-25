//! Looks at what each level of quality draws of those who cross.

use super::*;

/// Lets a new choice of quality reach every model.
fn settle(app: &mut App) {
    (0..4).for_each(|_| app.update());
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

/// The triangles of the models of each body of this kind.
pub fn triangles(app: &mut App, who: Who) -> Vec<usize> {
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
    // The level in the middle draws light copies far away.
    app.insert_resource(on_a_phone(Quality::High));
    settle(&mut app);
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

    // The best tier brings the full models back.
    app.insert_resource(on_a_phone(Quality::High));
    let start = Instant::now();
    while [Who::Zebu, Who::Handcart].map(|who| triangles(&mut app, who)) != full {
        assert!(start.elapsed() < LONGEST_LOAD, "a full model never came back");
        app.update();
    }
    (0..4).for_each(|_| app.update());
    assert!(moves(&mut app, Who::Handcart, "mixamorig:LeftUpLeg"));
}

/// The handcart stands 45 m away.
#[test]
fn the_middle_tier_draws_whoever_is_far_away_with_fewer_triangles() {
    let mut app = loaded();
    app.insert_resource(on_a_phone(Quality::High));
    settle(&mut app);
    let full = triangles(&mut app, Who::Handcart)[0];
    app.insert_resource(on_a_phone(Quality::Medium));
    let start = Instant::now();
    while triangles(&mut app, Who::Handcart)[0] >= full {
        assert!(start.elapsed() < LONGEST_LOAD, "the light copy never came");
        app.update();
    }
    assert_eq!(plain_shapes(&mut app), 0);
}
