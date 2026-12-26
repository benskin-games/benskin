use benskin_sim::soil::Soil;
use bevy::ecs::system::RunSystemOnce;

use super::*;

/// A driver with a skinned body, and this much mud on his shoes.
fn driver(amount: f32) -> (World, Entity) {
    let mut world = World::new();
    world.init_resource::<Assets<Mesh>>();
    world.init_resource::<Assets<StandardMaterial>>();
    world.init_resource::<Assets<Muddy>>();
    world.insert_resource(DriverShoes(Dirt::of(Soil::RedClay, amount)));
    let mesh = world.resource_mut::<Assets<Mesh>>().add(Cuboid::from_length(1.0));
    let look = world.resource_mut::<Assets<StandardMaterial>>().add(Color::WHITE);
    let skin = SkinnedMesh { inverse_bindposes: Handle::default(), joints: Vec::new() };
    let driver = world.spawn(Driver).id();
    let body = (Mesh3d(mesh), MeshMaterial3d(look), skin, ChildOf(driver));
    let body = world.spawn(body).id();
    (world, body)
}

fn frame(world: &mut World) {
    world.run_system_once(dirty_the_shoes).unwrap();
    world.run_system_once(paint).unwrap();
}

fn twins(world: &mut World) -> Vec<Entity> {
    world.query_filtered::<Entity, With<Muddied>>().iter(world).collect()
}

#[test]
fn clean_shoes_need_no_twin_and_dirty_ones_are_drawn_once() {
    let (mut world, body) = driver(0.0);
    frame(&mut world);
    assert!(twins(&mut world).is_empty() && world.get::<RenderLayers>(body).is_none());

    world.insert_resource(DriverShoes(Dirt::of(Soil::RedClay, 0.5)));
    frame(&mut world);
    frame(&mut world);
    assert_eq!(twins(&mut world).len(), 1);
    assert_eq!(world.get::<RenderLayers>(body), Some(&RenderLayers::none()));

    world.insert_resource(DriverShoes::default());
    frame(&mut world);
    assert!(twins(&mut world).is_empty() && world.get::<RenderLayers>(body).is_none());
}

#[test]
fn the_twin_follows_the_material_of_the_body() {
    let (mut world, body) = driver(0.5);
    frame(&mut world);
    let wet = StandardMaterial { perceptual_roughness: 0.2, ..default() };
    let wet = world.resource_mut::<Assets<StandardMaterial>>().add(wet);
    world.entity_mut(body).insert(MeshMaterial3d(wet));
    frame(&mut world);
    let twin = twins(&mut world)[0];
    let paint = world.get::<MeshMaterial3d<Muddy>>(twin).unwrap();
    let paint = world.resource::<Assets<Muddy>>().get(&paint.0).unwrap();
    assert_eq!(paint.base.perceptual_roughness, 0.2);
    assert_eq!(paint.extension.show.soaked.w, 0.5);
}

#[test]
fn the_shoes_get_the_mud_and_the_face_stays_clean() {
    assert_eq!(on_a_body(Vec3::ZERO), 1.0);
    assert_eq!(on_a_body(Vec3::Y * 1.6), 0.0);
}

#[test]
fn the_wheels_get_most_of_the_mud_and_the_handlebar_none() {
    let wheel = Vec3::new(BETWEEN_THE_AXLES + bike::WHEELBASE / 2.0, AXLE, 0.0);
    let engine = Vec3::new(0.0, 0.4, 0.0);
    let handlebar = Vec3::new(-0.45, 1.1, 0.0);
    assert_eq!((on_the_bike(wheel), on_the_bike(handlebar)), (1.0, 0.0));
    assert!((0.3..1.0).contains(&on_the_bike(engine)), "{}", on_the_bike(engine));
}

#[test]
fn the_mud_of_every_earth_dries_lighter() {
    let light = |color: Vec4| color.truncate().element_sum();
    for soil in Soil::ALL {
        let show = show(&Dirt::of(soil, 0.8), 0.0);
        assert!(light(show.dry) > light(show.soaked), "{soil:?}");
    }
}
