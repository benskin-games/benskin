//! What the two mirrors of the player's bike show.
//!
//! From the eyes of the driver, a small camera looks back over the bike, and its picture lies on both
//! glasses: whoever rides, runs or drives behind shows there. From any other camera, a glass is only a
//! few pixels wide, so it is a smooth thing that mirrors like chrome and costs no second picture.
//!
//! Each mirror shows its own side of the picture, as if the driver had set it well.

use benskin_sim::{bike_kind::BikeKind, parts::Part, quality::Level};
use bevy::{
    camera::RenderTarget,
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    prelude::*,
    render::{render_resource::TextureFormat, renderer::RenderDevice},
};

use crate::{
    bike::{Bike, Fitted},
    bike_view::{BikeFile, BikeModel, HasParts},
    mirror::{Eye, behind_the_bike},
    parts::Damage,
    quality::{self, QualityChoice},
    travel::Stays,
};

mod glass;

use glass::{Side, WIDTH_TO_HEIGHT};

/// Closer than this to the eye, a glass is large enough to show the real street, in metres.
const NEAR: f32 = 1.5;
/// The picture shows this much from top to bottom, in radians.
const FIELD: f32 = 0.7;
/// Where the camera is: above the middle of the bike, in metres.
const HIGH: f32 = 0.75;
/// How far behind the middle of a tricycle it is, in metres.
const BEHIND_A_CABIN: f32 = 1.8;
const BEHIND_A_BOX: f32 = 2.4;
/// It looks this much down, in radians, so that the road takes more than half of the picture.
const DOWN: f32 = 0.06;
/// How rough the glass is while it mirrors like chrome.
const SMOOTH: f32 = 0.08;

/// The camera that looks back over the bike.
#[derive(Component)]
#[require(Stays)]
pub(crate) struct LooksBack;

/// The glass of a mirror.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Glass(Side);

/// What the glasses are made of: like chrome, or with the picture of the camera.
#[derive(Resource)]
struct Looks {
    chrome: Handle<StandardMaterial>,
    street: Handle<StandardMaterial>,
}

/// Lets the mirrors of the bike show what is behind.
pub struct BikeMirrorsPlugin;

impl Plugin for BikeMirrorsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare).add_systems(
            Update,
            (put_glass, fit_the_picture, show_the_street, look_back)
                .chain()
                .after(crate::view::follow),
        );
    }
}

fn prepare(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    let chrome = StandardMaterial { perceptual_roughness: SMOOTH, metallic: 1.0, ..default() };
    // The picture already has the light of the street and the haze in it.
    let street = StandardMaterial { unlit: true, fog_enabled: false, ..default() };
    let (chrome, street) = (materials.add(chrome), materials.add(street));
    commands.insert_resource(Looks { chrome, street });
}

type NewModel = (With<BikeModel>, Added<HasParts>);

/// Gives each mirror of a new model its glass. The model has only a painted one.
fn put_glass(
    mut commands: Commands,
    looks: Res<Looks>,
    mut meshes: ResMut<Assets<Mesh>>,
    models: Query<(Entity, &BikeFile), NewModel>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    let parts = models.iter().flat_map(|(model, file)| {
        children.iter_descendants(model).map(move |part| (part, file.kind))
    });
    for (part, kind) in parts {
        let Some(side) = names.get(part).ok().and_then(|name| Side::of_part(name)) else {
            continue;
        };
        commands.spawn((
            Name::new("Mirror glass"),
            Glass(side),
            ChildOf(part),
            Mesh3d(meshes.add(side.mesh(kind))),
            MeshMaterial3d(looks.chrome.clone()),
            Transform::default(),
        ));
    }
}

/// Height of the picture, in pixels. A light level has none.
fn height_on(level: Level) -> Option<u32> {
    match level {
        Level::Least | Level::Light => None,
        Level::Medium => Some(256),
        Level::Strong | Level::Full => Some(400),
    }
}

fn size_on(level: Level) -> Option<UVec2> {
    height_on(level).map(|high| UVec2::new((high as f32 * WIDTH_TO_HEIGHT).round() as u32, high))
}

fn spawn(commands: &mut Commands, picture: Handle<Image>) {
    commands.spawn((
        Name::new("Camera that looks back"),
        LooksBack,
        Camera3d::default(),
        // The picture must be there before the camera of the player looks at the glass.
        Camera { order: -3, is_active: false, ..default() },
        Projection::from(PerspectiveProjection {
            fov: FIELD,
            aspect_ratio: WIDTH_TO_HEIGHT,
            ..default()
        }),
        RenderTarget::Image(picture.into()),
        behind_the_bike(),
        Tonemapping::None,
        DebandDither::Disabled,
        Msaa::Off,
    ));
}

type Glasses<'w, 's, Data> = Query<'w, 's, Data, (With<Glass>, Without<LooksBack>)>;

/// How far the nearest glass is from the eye, and whether the eye looks towards one of them.
fn from_the_eye<'a>(
    eye: &Transform,
    glasses: impl Iterator<Item = &'a GlobalTransform>,
) -> (f32, bool) {
    glasses.map(|glass| glass.translation() - eye.translation).fold(
        (f32::INFINITY, false),
        |(nearest, is_ahead), way| {
            (nearest.min(way.length()), is_ahead || way.dot(*eye.forward()) > 0.0)
        },
    )
}

/// Makes the picture the first time that a glass is close, and again when the level changes its size.
/// Without a graphics chip, as in the tests, there is none.
fn fit_the_picture(
    mut commands: Commands,
    (chip, tier): (Option<Res<RenderDevice>>, Option<Res<QualityChoice>>),
    (looks, images): (Res<Looks>, Option<ResMut<Assets<Image>>>),
    mut materials: ResMut<Assets<StandardMaterial>>,
    eye: Query<&Transform, Eye>,
    glasses: Glasses<&GlobalTransform>,
    mut target: Query<&mut RenderTarget, With<LooksBack>>,
) {
    let (Some(_), Some(mut images), Ok(eye)) = (chip, images, eye.single()) else { return };
    let Some(size) = size_on(quality::now(tier)) else { return };
    let picture = materials.get(&looks.street).and_then(|look| look.base_color_texture.as_ref());
    let now = picture.and_then(|picture| images.get(picture)).map(Image::size);
    if now == Some(size) || from_the_eye(eye, glasses.iter()).0 > NEAR {
        return;
    }
    let format = TextureFormat::Rgba8UnormSrgb;
    let picture = images.add(Image::new_target_texture(size.x, size.y, format, None));
    match target.single_mut() {
        Ok(mut target) => *target = RenderTarget::Image(picture.clone().into()),
        Err(_) => spawn(&mut commands, picture.clone()),
    }
    if let Some(mut look) = materials.get_mut(&looks.street) {
        look.base_color_texture = Some(picture);
    }
}

type Shown =
    (&'static Glass, &'static mut MeshMaterial3d<StandardMaterial>, &'static mut Visibility);

/// Puts the picture on a glass that is close, and hides the glass of a broken mirror. On a light
/// level, only a glass that is close is worth its draw call.
fn show_the_street(
    tier: Option<Res<QualityChoice>>,
    looks: Res<Looks>,
    eye: Query<&Transform, Eye>,
    bike: Query<&Damage, With<Bike>>,
    places: Glasses<&GlobalTransform>,
    mut glasses: Query<Shown>,
) {
    let level = quality::now(tier);
    let is_near = eye.single().is_ok_and(|eye| from_the_eye(eye, places.iter()).0 <= NEAR);
    let look = if is_near && size_on(level).is_some() { &looks.street } else { &looks.chrome };
    let is_smashed = bike.single().is_ok_and(|damage| damage.0.has(Part::Mirror));
    for (Glass(side), mut material, mut visibility) in &mut glasses {
        if material.0 != *look {
            material.0 = look.clone();
        }
        // `parts_view` puts the smashed shape there.
        let is_gone = is_smashed && *side == Side::Left;
        let is_shown = !is_gone && (is_near || !level.is_light());
        visibility.set_if_neq(if is_shown { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The place of the camera on a bike that is here.
fn over(bike: &Transform, kind: BikeKind) -> Transform {
    let back = Quat::from_rotation_y(std::f32::consts::PI) * Quat::from_rotation_x(-DOWN);
    // The mirrors of a tricycle look past its cabin or its load, so the camera is behind that.
    let behind = match kind {
        BikeKind::Keke => BEHIND_A_CABIN,
        BikeKind::Cargo => BEHIND_A_BOX,
        BikeKind::Taxi | BikeKind::Trail | BikeKind::Scooter | BikeKind::Giant => 0.0,
    };
    Transform::from_translation(bike.transform_point(Vec3::new(0.0, HIGH, behind)))
        .with_rotation(bike.rotation * back)
}

/// The camera that looks back, and nothing else.
type Back = (With<LooksBack>, Without<Glass>);
type OnlyTheBike = (With<Bike>, Without<LooksBack>);

/// Moves the camera with the bike. It draws only while the player sees a glass from close.
pub(crate) fn look_back(
    tier: Option<Res<QualityChoice>>,
    eye: Query<&Transform, Eye>,
    bike: Query<(&Transform, &Fitted), OnlyTheBike>,
    glasses: Glasses<&GlobalTransform>,
    camera: Single<(&mut Transform, &mut Camera), Back>,
) {
    let (mut place, mut camera) = camera.into_inner();
    let (Ok(eye), Ok((bike, fitted))) = (eye.single(), bike.single()) else { return };
    let (away, is_ahead) = from_the_eye(eye, glasses.iter());
    let is_on = away <= NEAR && is_ahead && size_on(quality::now(tier)).is_some();
    if camera.is_active != is_on {
        camera.is_active = is_on;
    }
    if is_on {
        *place = over(bike, fitted.0.rides());
    }
}

#[cfg(test)]
mod tests;
