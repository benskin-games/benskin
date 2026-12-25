//! What a puddle mirrors: a second camera, upside down under the water, draws the street and its
//! riders into a picture that `water.wesl` lays on the water.

use std::any::TypeId;

use bevy::{
    camera::{
        RenderTarget,
        primitives::Aabb,
        visibility::{CascadesVisibleEntities, RenderLayers, VisibilitySystems, VisibleEntities},
    },
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::SimulationLightSystems,
    prelude::*,
    render::{render_resource::TextureFormat, renderer::RenderDevice},
};

use crate::{
    bounce::{LooksAround, is_the_player},
    ground::Shape,
    hazard::Puddle,
    mirror_copies::{self, Mirrored, WaterCopy},
    stir::FLOODED_FROM,
    town_view::FarTown,
    travel::Stays,
    view,
    weather::Wetness,
};

/// The layers that the player sees. The water mirrors only the first.
const SEEN: [usize; 2] = [0, 1];
/// The layer that only the water shows.
const MIRRORED: usize = 2;
/// Beyond this distance, the water mirrors only the sky, in metres. `street_water.wesl` has it too.
const MIRRORS_UNTIL: f32 = 32.0;
/// The picture has this share of the pixels of the window along each side, and no more than this
/// along the wider one.
const SHARE: f32 = 0.6;
const WIDEST: f32 = 1280.0;
/// The water moves, so nobody sees a small or distant thing in it. This is the smallest size that
/// counts, as a share of the distance: a person shows up to 20 m away, and a house up to 100 m.
const SMALLEST: f32 = 0.05;
/// The picture around the player is this much coarser, so things must be this much larger in it.
const COARSER: f32 = 2.0;
/// The ground just under the water shows too, so that no gap opens at the shore, in metres.
const BELOW: f32 = 0.03;

/// What the water never mirrors: the water itself, the ground and its bumps, the grass, the rain, and marks for
/// the player. The ground is flat and the grass is low, so they would only cost triangles.
pub(crate) fn not_mirrored() -> RenderLayers {
    RenderLayers::layer(SEEN[1])
}

/// What only the water shows.
pub(crate) fn only_mirrored() -> RenderLayers {
    RenderLayers::layer(MIRRORED)
}

/// What the camera of the player shows.
pub(crate) fn seen_by_the_player() -> RenderLayers {
    RenderLayers::from_layers(&SEEN)
}

/// The camera under the water.
#[derive(Component)]
#[require(Stays)]
pub(crate) struct UnderWater;

/// The camera of the player. A query for `Camera3d` alone finds the small ones too.
pub(crate) type Eye = (With<Camera3d>, Without<UnderWater>, Without<LooksAround>);

/// The cameras that draw what water and smooth things mirror.
type Small = Or<(With<UnderWater>, With<LooksAround>)>;

/// The camera of the player and the small ones.
pub(crate) type AllCameras = With<Camera3d>;

/// The picture in the water, and the height of the water that it is right for.
#[derive(Resource, Default)]
pub(crate) struct Mirror {
    pub(crate) picture: Option<Handle<Image>>,
    /// None while no puddle is close.
    pub(crate) level: Option<f32>,
    /// Whether the level pays for it.
    pub(crate) is_on: bool,
    /// Whether simple copies take the place of large things, to save triangles.
    pub(crate) shows_copies: bool,
}

/// Draws the picture in the water.
pub(crate) struct MirrorPlugin;

impl Plugin for MirrorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Mirror>()
            .add_systems(Update, (fit_the_picture, look_up).chain().after(view::follow))
            .add_systems(Update, (mirror_copies::make, mirror_copies::follow).chain())
            .add_systems(
                PostUpdate,
                (
                    save_triangles
                        .after(VisibilitySystems::CheckVisibility)
                        .before(VisibilitySystems::MarkNewlyHiddenEntitiesInvisible),
                    leave_out_shadows.after(SimulationLightSystems::CheckLightVisibility),
                ),
            );
    }
}

fn spawn(commands: &mut Commands, picture: Handle<Image>) {
    commands.spawn((
        Name::new("Camera under the water"),
        UnderWater,
        Camera3d::default(),
        // The picture must be there before the camera of the player looks at the water.
        Camera { order: -1, is_active: false, invert_culling: true, ..default() },
        RenderTarget::Image(picture.into()),
        RenderLayers::from_layers(&[SEEN[0], MIRRORED]),
        Tonemapping::None,
        DebandDither::Disabled,
        Msaa::Off,
    ));
}

/// The size of the picture for a window of this size, in pixels.
fn picture_size(window: Vec2) -> UVec2 {
    let share = SHARE.min(WIDEST / window.max_element().max(1.0));
    (window * share).round().as_uvec2().max(UVec2::ONE)
}

/// Gives the picture the size of the window, and the first time also its camera. Without a graphics
/// chip, as in the tests, there is none.
fn fit_the_picture(
    mut commands: Commands,
    chip: Option<Res<RenderDevice>>,
    window: Query<&Window>,
    images: Option<ResMut<Assets<Image>>>,
    mut mirror: ResMut<Mirror>,
    mut target: Query<&mut RenderTarget, With<UnderWater>>,
) {
    let (Ok(window), Some(mut images)) = (window.single(), images) else { return };
    if !mirror.is_on || chip.is_none() {
        return;
    }
    let size = picture_size(window.physical_size().as_vec2());
    let now = mirror.picture.as_ref().and_then(|picture| images.get(picture)).map(Image::size);
    if now == Some(size) {
        return;
    }
    let format = TextureFormat::Rgba8UnormSrgb;
    let picture = images.add(Image::new_target_texture(size.x, size.y, format, None));
    match target.single_mut() {
        Ok(mut target) => *target = RenderTarget::Image(picture.clone().into()),
        Err(_) => spawn(&mut commands, picture.clone()),
    }
    mirror.picture = Some(picture);
}

/// The height of the nearest water that the camera looks at.
fn level_ahead<'a>(
    camera: &Transform,
    puddles: impl Iterator<Item = &'a Transform>,
) -> Option<f32> {
    puddles
        .map(|puddle| (puddle.translation - camera.translation, puddle.translation.y))
        .filter(|(away, _)| away.y < 0.0 && away.length() < MIRRORS_UNTIL)
        // A puddle is up to 5 m long, so its middle may be behind the camera.
        .filter(|(away, _)| away.dot(*camera.forward()) > -3.0)
        .min_by(|(a, _), (b, _)| a.length().total_cmp(&b.length()))
        .map(|(_, level)| level)
}

/// The height of the street ahead of the camera while water stands in its ruts. It changes in small
/// steps, because each new height costs an upload.
fn flooded(camera: &Transform, wetness: Option<&Wetness>, shape: Option<&Shape>) -> Option<f32> {
    let (wetness, shape) = (wetness?, shape?);
    let ahead = camera.translation.xz() + camera.forward().xz().normalize_or_zero() * 10.0;
    let height = (shape.0.height(ahead.x, ahead.y) / 0.04).round() * 0.04;
    (wetness.0 > FLOODED_FROM).then_some(height)
}

/// The camera that sees in the water at this height what the camera of the player would.
fn mirrored(
    camera: &Transform,
    projection: &PerspectiveProjection,
    level: f32,
) -> (Transform, PerspectiveProjection) {
    let flip =
        Mat4::from_translation(Vec3::Y * 2.0 * level) * Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0));
    let place = Transform::from_matrix(flip * camera.to_matrix());
    // Nothing under the water may cover what is above it.
    let water = camera.rotation.inverse() * Vec3::NEG_Y;
    let near_clip_plane = water.extend(level + BELOW - camera.translation.y);
    (place, PerspectiveProjection { near_clip_plane, ..projection.clone() })
}

type PuddleOnly = (With<Puddle>, Without<UnderWater>);

fn look_up(
    mut mirror: ResMut<Mirror>,
    (wetness, shape): (Option<Res<Wetness>>, Option<Res<Shape>>),
    eye: Query<(&Transform, &Projection), Eye>,
    puddles: Query<(&Transform, &Visibility), PuddleOnly>,
    under: Single<(&mut Transform, &mut Projection, &mut Camera), With<UnderWater>>,
) {
    let (mut place, mut projection, mut camera) = under.into_inner();
    let water = puddles.iter().filter(|(_, shown)| **shown != Visibility::Hidden).map(|(at, _)| at);
    let seen = match eye.single() {
        Ok((eye, Projection::Perspective(lens))) if mirror.is_on && mirror.picture.is_some() => {
            let street = || flooded(eye, wetness.as_deref(), shape.as_deref());
            level_ahead(eye, water).or_else(street).map(|level| (level, mirrored(eye, lens, level)))
        }
        _ => None,
    };
    mirror.level = seen.as_ref().map(|(level, _)| *level);
    if camera.is_active != seen.is_some() {
        camera.is_active = seen.is_some();
    }
    if let Some((_, (next, lens))) = seen {
        *place = next;
        *projection = Projection::Perspective(lens);
    }
}

/// Whether something this large, from its middle to a corner, is worth a place in the water.
fn is_worth_it(size: f32, distance: f32) -> bool {
    size > SMALLEST * distance
}

/// Whether it is a copy for the water, and whether it is a part of the town seen from far.
type Kinds = (Has<WaterCopy>, Has<FarTown>);

/// Each thing in a mirror costs its triangles a second time, so small things stay out of it, and
/// things that have a simple copy too. The camera that looks around sits inside the player.
fn save_triangles(
    mut small: Query<(&GlobalTransform, &mut VisibleEntities, Has<LooksAround>), Small>,
    things: Query<(&GlobalTransform, &Aabb, Option<&Mirrored>, Kinds)>,
    mirror: Res<Mirror>,
) {
    for (camera, mut seen, looks_around) in &mut small {
        let coarser = if looks_around { COARSER } else { 1.0 };
        seen.get_mut(TypeId::of::<Mesh3d>()).retain(|thing| {
            // What has no known size, such as the glow of the lamps, stays.
            things.get(*thing).map_or(true, |(place, bounds, mirrored, (is_copy, is_far))| {
                let has_a_copy = mirrored.is_some_and(|mirrored| mirrored.0.is_some());
                let middle = place.transform_point(bounds.center.into());
                let size = place.radius_vec3a(bounds.half_extents);
                let distance = middle.distance(camera.translation());
                // A part of the town is wide, but its houses are not: their height counts, from
                // the nearest one.
                let (size, distance) = if is_far {
                    (2.0 * bounds.half_extents.y, distance - size)
                } else {
                    (size, distance)
                };
                let has_another = if mirror.shows_copies { has_a_copy } else { is_copy };
                let is_in_the_way = looks_around && is_the_player(size, distance);
                !has_another && !is_in_the_way && is_worth_it(size / coarser, distance)
            })
        });
    }
}

/// The engine draws the shadows again for each camera. The water moves too much to show them, and the
/// picture around is too small, so both do without.
fn leave_out_shadows(small: Query<Entity, Small>, mut lights: Query<&mut CascadesVisibleEntities>) {
    for camera in &small {
        for mut casters in &mut lights {
            if let Some(cascades) = casters.entities.get_mut(&camera) {
                cascades.iter_mut().for_each(|cascade| cascade.entities.clear());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use bevy::{camera::CameraProjection, ecs::system::RunSystemOnce};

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
        assert!(
            files.iter().any(|path| path.ends_with("play/bike.rs")),
            "it reads the folders too"
        );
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
}
