//! What a puddle mirrors: a second camera, upside down under the water, draws the street and its
//! riders into a picture that `water.wesl` lays on the water.

use std::any::TypeId;

use bevy::{
    camera::{
        RenderTarget,
        primitives::Aabb,
        visibility::{RenderLayers, VisibilitySystems, VisibleEntities},
    },
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::{Cascades, SimulationLightSystems},
    math::Vec3A,
    prelude::*,
    render::{render_resource::TextureFormat, renderer::RenderDevice},
};

use crate::{
    bike_joined::Joined,
    bike_mirrors::{self, LooksBack},
    bounce::{LooksAround, is_the_player},
    flora::Leafy,
    ground::Shape,
    hazard::Puddle,
    in_view::InView,
    mirror_copies::{self, Mirrored, WaterCopy},
    river_level::RiverLevel,
    smaller_picture::OverTheScreen,
    stir::FLOODED_FROM,
    town_view::{FarTown, Tallest},
    travel::Stays,
    view,
    weather::Wetness,
};

mod open;

use open::open_water;

/// The layers that the player sees. The water mirrors only the first.
const SEEN: [usize; 2] = [0, 1];
/// The layer that only the water shows.
const MIRRORED: usize = 2;
/// The layer that only the mirrors of the bike show.
const BEHIND: usize = 3;
/// Beyond this distance, the water mirrors only the sky, in metres. `street_water.wesl` has it too.
const MIRRORS_UNTIL: f32 = 32.0;
/// The picture has this share of the pixels of the window along each side, and no more than this
/// along the wider one.
const SHARE: f32 = 0.6;
const WIDEST: f32 = 1280.0;
/// The water moves, so nobody sees a small or distant thing in it. This is the smallest size that
/// counts, as a share of the distance: a person shows up to 20 m away, and a house up to 100 m.
const SMALLEST: f32 = 0.05;
/// Open water is level and wide, so it shows a row of houses far away: the smallest size that counts for a
/// part of the town, where the level pays for it.
const SMALLEST_OVER_WATER: f32 = 0.018;
/// The picture around the player is this much coarser, so things must be this much larger in it.
const COARSER: f32 = 2.0;
/// The driver looks into the mirrors of the bike for whoever follows, so smaller things count there: a
/// rider shows up to 45 m away, or 30 m on the level with simple copies.
const FINER: f32 = 0.5;
const FINER_AMONG_COPIES: f32 = 0.7;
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

/// What only the mirrors of the bike show.
pub(crate) fn only_behind() -> RenderLayers {
    RenderLayers::layer(BEHIND)
}

/// What the mirrors of the bike show. They need the simple copies of the water, which take the place of
/// large things on some levels.
pub(crate) fn behind_the_bike() -> RenderLayers {
    RenderLayers::from_layers(&[SEEN[0], SEEN[1], MIRRORED, BEHIND])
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
pub(crate) type Eye =
    (With<Camera3d>, Without<UnderWater>, Without<LooksAround>, Without<LooksBack>);

/// The cameras that draw what water, smooth things and the mirrors of the bike show.
pub(crate) type Small = Or<(With<UnderWater>, With<LooksAround>, With<LooksBack>)>;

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
    /// Whether the picture is for a river, a lake or the sea.
    pub(crate) is_open: bool,
    /// Whether simple copies take the place of large things, to save triangles.
    pub(crate) shows_copies: bool,
}

/// Draws the picture in the water.
pub(crate) struct MirrorPlugin;

impl Plugin for MirrorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Mirror>()
            .init_resource::<InView>()
            .add_systems(PostUpdate, tell_what_is_seen.after(TransformSystems::Propagate))
            .add_systems(
                Update,
                (fit_the_picture, look_up)
                    .chain()
                    .after(view::follow)
                    .after(bike_mirrors::look_back),
            )
            .add_systems(Update, (mirror_copies::make, mirror_copies::follow).chain())
            .add_systems(
                PostUpdate,
                (
                    save_triangles
                        .after(VisibilitySystems::CheckVisibility)
                        .before(VisibilitySystems::MarkNewlyHiddenEntitiesInvisible),
                    leave_out_shadows
                        .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                        .before(SimulationLightSystems::UpdateLightFrusta),
                ),
            );
    }
}

/// The rules ask what the player sees before they take someone away.
fn tell_what_is_seen(eye: Query<&GlobalTransform, Eye>, mut seen: ResMut<InView>) {
    let eye = eye.iter().next();
    let now = eye.map(|eye| InView::from(eye.translation(), eye.forward().into()));
    seen.set_if_neq(now.unwrap_or_default());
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

/// How wet the ground is, its shape and the rivers. A test may have none of them.
type Ground<'w> = (Option<Res<'w, Wetness>>, Option<Res<'w, Shape>>, RiverLevel<'w>);

type PuddleOnly = (With<Puddle>, Without<UnderWater>);

fn look_up(
    mut mirror: ResMut<Mirror>,
    (wetness, shape, rivers): Ground,
    eye: Query<(&Transform, &Projection), Eye>,
    puddles: Query<(&Transform, &Visibility), PuddleOnly>,
    behind: Query<&Camera, (With<LooksBack>, Without<UnderWater>)>,
    under: Single<(&mut Transform, &mut Projection, &mut Camera), With<UnderWater>>,
) {
    let (mut place, mut projection, mut camera) = under.into_inner();
    let water = puddles.iter().filter(|(_, shown)| **shown != Visibility::Hidden).map(|(at, _)| at);
    // The level with simple copies draws the street twice at most: the mirrors of the bike come first.
    let has_turn = !mirror.shows_copies || behind.iter().all(|camera| !camera.is_active);
    let draws = mirror.is_on && mirror.picture.is_some() && has_turn;
    let seen = match eye.single() {
        Ok((eye, Projection::Perspective(lens))) if draws => {
            let street = || flooded(eye, wetness.as_deref(), shape.as_deref());
            let open = open_water(eye, &rivers, !mirror.shows_copies);
            // A puddle on the shore must not take the houses out of a whole lake.
            let puddle = || level_ahead(eye, water).map(|level| (level, false));
            open.filter(|open| open.is_lake)
                .map(|lake| (lake.level, true))
                .or_else(puddle)
                .or_else(|| open.map(|river| (river.level, true)))
                .or_else(|| street().map(|level| (level, false)))
                .map(|(level, is_open)| (level, is_open, mirrored(eye, lens, level)))
        }
        _ => None,
    };
    mirror.level = seen.as_ref().map(|(level, ..)| *level);
    mirror.is_open = seen.as_ref().is_some_and(|(_, is_open, _)| *is_open);
    if camera.is_active != seen.is_some() {
        camera.is_active = seen.is_some();
    }
    if let Some((.., (next, lens))) = seen {
        *place = next;
        *projection = Projection::Perspective(lens);
    }
}

/// Whether something this large, from its middle to a corner, is worth a place in the water.
fn is_worth_it(size: f32, distance: f32) -> bool {
    size > SMALLEST * distance
}

/// Whether the camera looks around, and whether it looks back.
type WhichOne = (Has<LooksAround>, Has<LooksBack>);

/// Whether it is a copy for the water, a part of the town seen from far and its tallest house, and whether
/// it is a plant.
type Kinds = (Has<WaterCopy>, (Has<FarTown>, Option<&'static Tallest>), Has<MeshMaterial3d<Leafy>>);

/// Each thing in a mirror costs its triangles a second time, so small things stay out of it, and
/// things that have a simple copy too. The cameras that look around and back sit inside the player.
fn save_triangles(
    mut small: Query<(&GlobalTransform, &mut VisibleEntities, WhichOne), Small>,
    things: Query<(&GlobalTransform, &Aabb, Option<&Mirrored>, Kinds)>,
    joined: Query<Option<&Mirrored>, With<Joined>>,
    mirror: Res<Mirror>,
) {
    for (camera, mut seen, (looks_around, looks_back)) in &mut small {
        let is_inside = looks_around || looks_back;
        let coarser = match (looks_around, looks_back) {
            (true, _) => COARSER,
            (_, true) if mirror.shows_copies => FINER_AMONG_COPIES,
            (_, true) => FINER,
            _ => 1.0,
        };
        seen.get_mut(TypeId::of::<Mesh3d>()).retain(|thing| {
            // The bike of the player has no known size while its parts are drawn together.
            if let Ok(mirrored) = joined.get(*thing) {
                return !is_inside && !(mirror.shows_copies && mirrored.is_some());
            }
            // What else has no known size, such as the glow of the lamps, stays.
            things.get(*thing).map_or(true, |(place, bounds, mirrored, kinds)| {
                let (is_copy, (is_far, tallest), is_plant) = kinds;
                let has_a_copy = mirrored.is_some_and(|mirrored| mirrored.0.is_some());
                let middle = place.transform_point(bounds.center.into());
                let size = place.radius_vec3a(bounds.half_extents);
                let distance = middle.distance(camera.translation());
                // A part of the town is wide and, on a slope, much higher than its houses. The height
                // of the houses counts, from the nearest one.
                let is_part = is_far || tallest.is_some();
                let (size, distance) = if is_part {
                    let height = tallest.map_or(2.0 * bounds.half_extents.y, |it| it.0);
                    (height, to_the_box(place, bounds, camera.translation()))
                } else {
                    (size, distance)
                };
                let is_over_water = is_part && !is_inside && mirror.is_open && !mirror.shows_copies;
                let finer = if is_over_water { SMALLEST / SMALLEST_OVER_WATER } else { 1.0 };
                let has_another = if mirror.shows_copies { has_a_copy } else { is_copy };
                let is_in_the_way = is_inside && is_the_player(size, distance);
                // The water never shows the forest. A single tree without it, as simple as a copy
                // is, looks like a green stain on the road.
                let is_a_stain = is_plant && mirror.shows_copies && !is_inside;
                !has_another
                    && !is_in_the_way
                    && !is_a_stain
                    && is_worth_it(size * finer / coarser, distance)
            })
        });
    }
}

/// How far a place is from the nearest side of the box around something. Inside, it is 0.
fn to_the_box(place: &GlobalTransform, bounds: &Aabb, from: Vec3) -> f32 {
    let inside = Vec3A::from(place.affine().inverse().transform_point3(from));
    let nearest = inside.clamp(bounds.min(), bounds.max());
    place.transform_point(nearest.into()).distance(from)
}

/// The engine draws the shadows again for each camera, and looks through the whole town for them. The
/// water moves too much to show them, the picture around is too small, and the camera of the screen
/// sees no street, so all of them do without. The empty list stays, because the engine asks for one of each camera.
fn leave_out_shadows(
    small: Query<Entity, Or<(Small, With<OverTheScreen>)>>,
    mut lights: Query<&mut Cascades>,
) {
    for camera in &small {
        for mut light in &mut lights {
            if let Some(steps) = light.cascades.get_mut(&camera) {
                steps.clear();
            }
        }
    }
}

#[cfg(test)]
mod tests;
