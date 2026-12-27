use benskin_sim::{
    parts::Broken,
    quality::{Platform, Quality},
};
use bevy::{camera::CameraProjection, ecs::system::RunSystemOnce, mesh::VertexAttributeValues};

use super::*;

/// Where this point shows in the picture of a bike that stands at the origin and heads to `-z`.
fn in_the_picture(point: Vec3) -> Vec2 {
    let lens = PerspectiveProjection { fov: FIELD, aspect_ratio: WIDTH_TO_HEIGHT, ..default() };
    let view = over(&Transform::IDENTITY, BikeKind::Taxi).to_matrix().inverse();
    let at = lens.get_clip_from_view().project_point3(view.transform_point3(point));
    Vec2::new((at.x + 1.0) / 2.0, (1.0 - at.y) / 2.0)
}

#[test]
fn whoever_follows_shows_in_both_mirrors_and_whoever_overtakes_in_the_mirror_of_that_side() {
    let shows = |side: Side, point: Vec3| {
        let at = in_the_picture(point);
        let [left, right] = [-1.0, 1.0].map(|across| side.in_the_picture(across, 0.0).x);
        assert!(left > right, "what is on the left shows on the left");
        (right..=left).contains(&at.x) && (0.0..=1.0).contains(&at.y)
    };
    let follows = Vec3::new(0.0, 0.5, 12.0);
    assert!(shows(Side::Left, follows) && shows(Side::Right, follows));
    let overtakes_on_the_left = Vec3::new(-4.0, 0.5, 10.0);
    assert!(shows(Side::Left, overtakes_on_the_left));
    assert!(!shows(Side::Right, overtakes_on_the_left));
    assert!(!shows(Side::Left, Vec3::new(4.0, 0.5, 10.0)));
}

#[test]
fn a_glass_looks_at_the_driver() {
    for side in [Side::Left, Side::Right] {
        let mesh = side.mesh(BikeKind::Taxi);
        let Some(VertexAttributeValues::Float32x3(places)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            unreachable!("the glass has places")
        };
        let corner = |number: usize| Vec3::from(places[number]);
        for triangle in mesh.indices().unwrap().iter().collect::<Vec<_>>().chunks(3) {
            let [a, b, c] = [corner(triangle[0]), corner(triangle[1]), corner(triangle[2])];
            // The model looks towards `-x`, so the driver is on the side of `+x`.
            assert!((b - a).cross(c - a).x > 0.0, "{side:?}");
        }
    }
}

/// Which glasses show, and whether the first has the picture, with the eye this far away.
fn shown(tier: Quality, away: f32, broken: Broken) -> ([bool; 2], bool) {
    let mut world = World::new();
    world.insert_resource(QualityChoice { tier, platform: Platform::Phone });
    let mut materials = Assets::<StandardMaterial>::default();
    let [chrome, street] = [0; 2].map(|_| materials.add(StandardMaterial::default()));
    world.insert_resource(Looks { chrome: chrome.clone(), street: street.clone() });
    world.spawn((Bike, Damage(broken)));
    world.spawn((Camera3d::default(), Transform::from_xyz(0.0, 0.0, away)));
    let glasses = [Side::Left, Side::Right].map(|side| {
        let look = (Visibility::default(), MeshMaterial3d(chrome.clone()));
        world.spawn((Glass(side), look, GlobalTransform::IDENTITY)).id()
    });
    world.run_system_once(show_the_street).unwrap();
    let is_shown = |glass| world.get::<Visibility>(glass) != Some(&Visibility::Hidden);
    let look = &world.get::<MeshMaterial3d<StandardMaterial>>(glasses[0]).unwrap().0;
    (glasses.map(is_shown), *look == street)
}

#[test]
fn only_a_glass_close_to_the_eye_shows_the_real_street() {
    let whole = Broken::default();
    assert_eq!(shown(Quality::Medium, 0.5, whole), ([true; 2], true));
    assert_eq!(shown(Quality::Medium, 8.0, whole), ([true; 2], false));
}

#[test]
fn a_weak_phone_never_draws_the_street_twice_and_saves_a_glass_far_away() {
    let whole = Broken::default();
    assert_eq!(shown(Quality::Low, 0.5, whole), ([true; 2], false));
    assert_eq!(shown(Quality::Low, 8.0, whole), ([false; 2], false));
}

#[test]
fn a_smashed_mirror_has_no_glass() {
    let smashed = Broken::default().with(Part::Mirror);
    assert_eq!(shown(Quality::Medium, 0.5, smashed).0, [false, true]);
}

#[test]
fn the_mirrors_still_show_the_street_on_the_next_map() {
    // Nobody makes the camera again while its picture is there.
    let mut world = World::new();
    let camera = world.spawn(LooksBack).id();
    assert!(world.entity(camera).contains::<Stays>());
}
