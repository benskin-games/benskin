use std::path::{Path, PathBuf};

use bevy::{camera::CameraProjection, ecs::system::RunSystemOnce, light::cascade::Cascade};

use super::*;

fn camera() -> Transform {
    Transform::from_xyz(2.0, 4.0, 8.0).looking_at(Vec3::new(1.0, 1.0, 0.0), Vec3::Y)
}

#[test]
fn a_point_on_the_water_is_at_the_same_place_in_both_pictures() {
    let lens = PerspectiveProjection::default();
    let (under, _) = mirrored(&camera(), &lens, 0.5);
    let on_screen = |camera: &Transform, point: Vec3| {
        let view = camera.to_matrix().inverse();
        lens.get_clip_from_view().project_point3(view.transform_point3(point)).xy()
    };
    for point in [Vec3::new(0.0, 0.5, 0.0), Vec3::new(3.0, 0.5, -4.0)] {
        let (seen, mirrored) = (on_screen(&camera(), point), on_screen(&under, point));
        assert!(seen.distance(mirrored) < 1e-3, "{seen} is not {mirrored}");
    }
}

#[test]
fn what_stands_above_the_water_is_in_front_of_the_near_plane_and_the_rest_is_not() {
    let (under, lens) = mirrored(&camera(), &PerspectiveProjection::default(), 0.5);
    let view = under.to_matrix().inverse();
    let is_drawn = |height: f32| {
        let point = view.transform_point3(Vec3::new(1.0, height, 0.0));
        lens.near_clip_plane.dot(point.extend(1.0)) > 0.0
    };
    assert!(is_drawn(0.6) && is_drawn(3.0));
    assert!(!is_drawn(0.4) && !is_drawn(-2.0));
}

#[test]
fn the_water_mirrors_people_close_by_and_houses_far_away() {
    let (person, house) = (1.0, 5.5);
    assert!(is_worth_it(person, 12.0) && !is_worth_it(person, 30.0));
    assert!(is_worth_it(house, 90.0) && !is_worth_it(house, 200.0));
}

#[test]
fn the_water_shows_a_house_or_its_copy_and_no_small_hen() {
    let mut world = World::new();
    let sized = |size: f32| {
        let bounds = Aabb::from_min_max(Vec3::splat(-size), Vec3::splat(size));
        (GlobalTransform::from_xyz(0.0, 0.0, -30.0), bounds)
    };
    let copy = world.spawn((sized(4.0), WaterCopy)).id();
    let house = world.spawn((sized(4.0), Mirrored(Some(copy)))).id();
    let hen = world.spawn((sized(0.2), Mirrored(None))).id();
    for (shows_copies, shown) in [(true, copy), (false, house)] {
        world.insert_resource(Mirror { shows_copies, ..default() });
        let mut seen = VisibleEntities::default();
        seen.get_mut(TypeId::of::<Mesh3d>()).extend([copy, house, hen]);
        let camera = world.spawn((GlobalTransform::IDENTITY, seen, UnderWater)).id();
        world.run_system_once(save_triangles).unwrap();
        let seen = world.get::<VisibleEntities>(camera).unwrap();
        assert_eq!(seen.get(TypeId::of::<Mesh3d>()), [shown]);
    }
}

#[test]
fn a_single_tree_is_no_green_stain_in_the_water_of_the_level_with_copies() {
    for (shows_copies, looks_back, is_shown) in
        [(true, false, false), (true, true, true), (false, false, true)]
    {
        let mut world = World::new();
        world.insert_resource(Mirror { shows_copies, ..default() });
        let bounds = Aabb::from_min_max(Vec3::splat(-4.0), Vec3::splat(4.0));
        let leaves = MeshMaterial3d::<Leafy>(Handle::default());
        let tree = world.spawn((GlobalTransform::from_xyz(0.0, 0.0, -15.0), bounds, leaves)).id();
        let mut seen = VisibleEntities::default();
        seen.get_mut(TypeId::of::<Mesh3d>()).push(tree);
        let mut camera = world.spawn((GlobalTransform::IDENTITY, seen));
        if looks_back {
            camera.insert(LooksBack);
        } else {
            camera.insert(UnderWater);
        }
        let camera = camera.id();
        world.run_system_once(save_triangles).unwrap();
        let seen = world.get::<VisibleEntities>(camera).unwrap();
        assert_eq!(seen.get(TypeId::of::<Mesh3d>()).len(), usize::from(is_shown));
    }
}

#[test]
fn the_water_shows_a_part_of_the_town_only_when_it_is_near_or_has_a_tower() {
    let mut world = World::new();
    world.init_resource::<Mirror>();
    let mut part = |height: f32, away: f32| {
        let half = Vec3::new(65.0, height / 2.0, 65.0);
        let place = GlobalTransform::from_xyz(0.0, 0.0, -away);
        world.spawn((FarTown(None), Aabb::from_min_max(-half, half), place)).id()
    };
    let (near, far, tower) = (part(6.0, 150.0), part(6.0, 400.0), part(58.0, 400.0));
    let mut seen = VisibleEntities::default();
    seen.get_mut(TypeId::of::<Mesh3d>()).extend([near, far, tower]);
    let camera = world.spawn((GlobalTransform::IDENTITY, seen, UnderWater)).id();
    world.run_system_once(save_triangles).unwrap();
    let seen = world.get::<VisibleEntities>(camera).unwrap();
    assert_eq!(seen.get(TypeId::of::<Mesh3d>()), [near, tower]);
}

#[test]
fn a_lake_shows_the_houses_on_its_far_side_only_on_the_level_that_pays_for_them() {
    for (is_open, shows_copies, is_shown) in
        [(true, false, true), (true, true, false), (false, false, false)]
    {
        let mut world = World::new();
        world.insert_resource(Mirror { is_open, shows_copies, ..default() });
        let half = Vec3::new(65.0, 3.0, 65.0);
        let place = GlobalTransform::from_xyz(0.0, 0.0, -300.0);
        let part = world.spawn((FarTown(None), Aabb::from_min_max(-half, half), place)).id();
        let mut seen = VisibleEntities::default();
        seen.get_mut(TypeId::of::<Mesh3d>()).push(part);
        let camera = world.spawn((GlobalTransform::IDENTITY, seen, UnderWater)).id();
        world.run_system_once(save_triangles).unwrap();
        let seen = world.get::<VisibleEntities>(camera).unwrap();
        assert_eq!(seen.get(TypeId::of::<Mesh3d>()).len(), usize::from(is_shown));
    }
}

#[test]
fn a_far_part_of_a_town_on_a_slope_is_as_high_as_its_houses() {
    let mut world = World::new();
    world.init_resource::<Mirror>();
    let mut part = |tallest: f32| {
        let bounds = Aabb::from_min_max(Vec3::new(-65.0, 0.0, -65.0), Vec3::new(65.0, 40.0, 65.0));
        let place = GlobalTransform::from_xyz(0.0, 0.0, -400.0);
        world.spawn((FarTown(None), Tallest(tallest), bounds, place)).id()
    };
    let (houses, tower) = (part(6.0), part(58.0));
    let mut seen = VisibleEntities::default();
    seen.get_mut(TypeId::of::<Mesh3d>()).extend([houses, tower]);
    let camera = world.spawn((GlobalTransform::IDENTITY, seen, UnderWater)).id();
    world.run_system_once(save_triangles).unwrap();
    let seen = world.get::<VisibleEntities>(camera).unwrap();
    assert_eq!(seen.get(TypeId::of::<Mesh3d>()), [tower]);
}

#[test]
fn the_camera_that_looks_around_sees_a_house_but_neither_the_player_nor_a_small_thing() {
    let mut world = World::new();
    world.init_resource::<Mirror>();
    let mut thing = |size: f32, away: f32| {
        let bounds = Aabb::from_min_max(Vec3::splat(-size), Vec3::splat(size));
        world.spawn((GlobalTransform::from_xyz(0.0, 0.0, -away), bounds)).id()
    };
    let (bike, house, person) = (thing(0.6, 0.5), thing(4.0, 30.0), thing(0.5, 15.0));
    let mut seen = VisibleEntities::default();
    seen.get_mut(TypeId::of::<Mesh3d>()).extend([bike, house, person]);
    let camera = world.spawn((GlobalTransform::IDENTITY, seen, LooksAround)).id();
    world.run_system_once(save_triangles).unwrap();
    let seen = world.get::<VisibleEntities>(camera).unwrap();
    assert_eq!(seen.get(TypeId::of::<Mesh3d>()), [house]);
}

#[test]
fn the_mirrors_of_the_bike_show_a_rider_but_neither_the_driver_nor_his_joined_bike() {
    let mut world = World::new();
    world.init_resource::<Mirror>();
    let mut thing = |size: f32, away: f32| {
        let bounds = Aabb::from_min_max(Vec3::splat(-size), Vec3::splat(size));
        world.spawn((GlobalTransform::from_xyz(0.0, 0.0, -away), bounds)).id()
    };
    let (driver, rider, hen) = (thing(0.6, 0.4), thing(0.6, 30.0), thing(0.1, 30.0));
    let bike = world.spawn(Joined).id();
    let mut seen = VisibleEntities::default();
    seen.get_mut(TypeId::of::<Mesh3d>()).extend([driver, rider, hen, bike]);
    let camera = world.spawn((GlobalTransform::IDENTITY, seen, LooksBack)).id();
    world.run_system_once(save_triangles).unwrap();
    let seen = world.get::<VisibleEntities>(camera).unwrap();
    assert_eq!(seen.get(TypeId::of::<Mesh3d>()), [rider]);
}

#[test]
fn the_water_shows_the_light_copy_of_the_joined_bike_once_there_is_one() {
    for (shows_copies, has_a_copy) in [(true, true), (true, false), (false, false)] {
        let mut world = World::new();
        world.insert_resource(Mirror { shows_copies, ..default() });
        let bike = world.spawn(Joined).id();
        let mut shown = vec![bike];
        if has_a_copy {
            let copy = world.spawn((Joined, WaterCopy)).id();
            world.entity_mut(bike).insert(Mirrored(Some(copy)));
            shown.push(copy);
        }
        let mut seen = VisibleEntities::default();
        seen.get_mut(TypeId::of::<Mesh3d>()).extend(shown.iter().copied());
        let camera = world.spawn((GlobalTransform::IDENTITY, seen, UnderWater)).id();
        world.run_system_once(save_triangles).unwrap();
        let seen = world.get::<VisibleEntities>(camera).unwrap();
        assert_eq!(seen.get(TypeId::of::<Mesh3d>()), [*shown.last().unwrap()]);
    }
}

#[test]
fn only_the_level_with_copies_leaves_the_water_out_while_the_mirrors_of_the_bike_show() {
    let draws_the_water = |shows_copies: bool, looks_back: bool| {
        let mut world = World::new();
        let picture = Some(Handle::default());
        world.insert_resource(Mirror { is_on: true, shows_copies, picture, ..default() });
        world.spawn((Camera3d::default(), camera()));
        world.spawn((Puddle, Transform::from_xyz(0.0, 0.2, -10.0), Visibility::default()));
        world.spawn((LooksBack, Camera { is_active: looks_back, ..default() }));
        world.spawn((UnderWater, Camera3d::default(), Camera::default(), Transform::default()));
        world.run_system_once(look_up).unwrap();
        world.resource::<Mirror>().level.is_some()
    };
    assert!(draws_the_water(true, false) && draws_the_water(false, true));
    assert!(!draws_the_water(true, true));
}

#[test]
fn only_the_camera_of_the_player_asks_for_shadows() {
    let mut world = World::new();
    let player = world.spawn(Camera3d::default()).id();
    let small = [
        world.spawn((Camera3d::default(), UnderWater)).id(),
        world.spawn((Camera3d::default(), LooksAround)).id(),
        world.spawn((Camera3d::default(), LooksBack)).id(),
    ];
    let step = || vec![Cascade::default(); 3];
    let mut steps = Cascades::default();
    steps.cascades.extend(small.into_iter().chain([player]).map(|camera| (camera, step())));
    let sun = world.spawn(steps).id();
    world.run_system_once(leave_out_shadows).unwrap();
    let steps = &world.get::<Cascades>(sun).unwrap().cascades;
    assert_eq!(steps[&player].len(), 3);
    // The engine stops when a camera has no list at all.
    assert!(small.iter().all(|camera| steps[camera].is_empty()));
}

#[test]
fn the_nearest_water_ahead_decides_the_height() {
    let puddles = [
        Transform::from_xyz(0.0, 0.2, -10.0),
        Transform::from_xyz(0.0, 0.1, 0.0),
        // Behind the camera, and too far away.
        Transform::from_xyz(2.0, 0.3, 14.0),
        Transform::from_xyz(0.0, 0.4, -90.0),
    ];
    assert_eq!(level_ahead(&camera(), puddles.iter()), Some(0.1));
    assert_eq!(level_ahead(&camera(), puddles[2..].iter()), None);
}

/// Every file of code in `folder` and the folders in it, but no file of tests. The programs of
/// `bin` are left out: the showroom has no water, and its camera is its own.
fn sources(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path());
    let ours = entries
        .filter(|path| path.file_stem().is_some_and(|name| name != "tests" && name != "bin"));
    ours.flat_map(|path| if path.is_dir() { sources(&path) } else { vec![path] }).collect()
}

#[test]
fn no_other_file_forgets_the_camera_under_the_water() {
    let files = sources(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")));
    assert!(files.iter().any(|path| path.ends_with("play/bike.rs")), "it reads the folders too");
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let code = text.split("mod tests {").next().unwrap_or_default();
        let is_ours = path.ends_with("mirror.rs");
        assert!(is_ours || !code.contains("With<Camera3d>"), "use `mirror::Eye` in {path:?}");
    }
}

#[test]
fn the_picture_is_never_larger_than_it_may_be() {
    assert_eq!(picture_size(Vec2::new(1000.0, 500.0)), UVec2::new(600, 300));
    assert_eq!(picture_size(Vec2::new(3840.0, 2160.0)), UVec2::new(1280, 720));
    assert_eq!(picture_size(Vec2::ZERO), UVec2::ONE);
}
