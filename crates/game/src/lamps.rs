//! The lamps of the night: the headlamp of the bike and the lamps of the street.
//!
//! None of them casts a shadow, although the browser draws with WebGPU: each shadow draws the
//! street again, which nobody has measured on a phone yet, and so every platform, OpenGL phones
//! included, shows the same. The sun or moon alone casts one.
//!
//! A lamp without light is hidden, not only at strength 0: Bevy 0.20.1 clusters every light that
//! the camera sees, whatever its strength, and each one costs time on the graphics chip.

use bevy::{camera::visibility::VisibilitySystems, light::NotShadowCaster, prelude::*};

use crate::{
    bike::{self, Bike},
    light::{self, LightSettings, TimeOfDay},
    props::{LampPost, POST_SIZE},
};

/// A warm white.
const HEADLAMP_COLOR: Color = Color::srgb_u8(0xff, 0xf0, 0xd8);
/// `street_lamp` of the approved palette.
pub(crate) const LAMP_COLOR: Color = Color::srgb_u8(0xff, 0xc8, 0x70);
const POST_COLOR: Color = Color::srgb(0.5, 0.5, 0.5);

// The headlamp: from the middle of the bike, how far ahead and up it is, in metres. This is just
// ahead of the glass of the headlamp of the model, so that the beam starts there.
const HEADLAMP_AHEAD: f32 = 0.6;
const HEADLAMP_UP: f32 = 0.4;
/// How far below level it looks, in radians.
const HEADLAMP_DOWN: f32 = 0.04;
// Wide enough to show on both sides of the driver, who hides the middle of it. Full only near its
// axis, or the road just ahead would burn out long before the road further on shows.
//
// It is weak on purpose. Riding back, towards the moon, the headlamp lights the walls of a pothole
// that the moon leaves dark, and a stronger one evens out the two sides from 9 to 15 m ahead.
const HEADLAMP_INNER: f32 = 0.05;
const HEADLAMP_OUTER: f32 = 0.45;
const HEADLAMP_RANGE: f32 = 40.0;
/// In lumens. Bevy turns it into this divided by 4 pi candela.
const HEADLAMP_LUMENS: f32 = 590_000.0;

// A street lamp: an arm holds its head over the edge of the road, or it would light the roadside.
const HEAD_SIZE: Vec3 = Vec3::new(0.6, 0.2, 0.3);
/// How far the head is from the post, towards the road, in metres.
const HEAD_REACH: f32 = 1.5;
/// How thick the arm is, in metres.
const ARM_THICKNESS: f32 = 0.08;
/// How far beyond the middle of the street a lamp looks, in metres.
const LAMP_AIM: f32 = 1.0;
const LAMP_INNER: f32 = 0.2;
const LAMP_OUTER: f32 = 1.2;
const LAMP_RANGE: f32 = 30.0;
const LAMP_LUMENS: f32 = 1_050_000.0;
// A lamp fades out between these distances from the camera, in metres.
const LAMP_FADE_FROM: f32 = 45.0;
const LAMP_FADE_TO: f32 = 65.0;
/// A lamp that lights is fully lit when it is this much nearer than the nearest one that does not,
/// in metres. At the same distance it is out, so no lamp pops when two swap.
const LAMP_SWAP: f32 = 18.0;

/// The headlamp of the bike. A broken one (#69) is to be dimmed where `follow_bike` sets its
/// strength.
#[derive(Component)]
pub struct Headlamp;

/// The light of a lamp post, which stands at this place.
#[derive(Component)]
pub struct StreetLamp(Vec3);

/// How much of its light the headlamp gives at `time`: none by day, all of it from 18:00 to 06:00.
#[must_use]
pub fn headlamp_share(time: TimeOfDay) -> f32 {
    light::smooth(0.5, 1.0, light::hours_into_the_dark(time))
}

/// How much of their light the street lamps give at `time`: none before 18:15, all of it from
/// 19:00 to 05:00. They wait for the sun to fade, or a lamp and the sun together burn the dust out.
#[must_use]
pub fn street_lamp_share(time: TimeOfDay) -> f32 {
    light::smooth(1.25, 2.0, light::hours_into_the_dark(time))
}

/// The shapes and materials that all lamp posts share.
#[derive(Resource)]
struct PostLooks {
    post: Handle<Mesh>,
    post_material: Handle<StandardMaterial>,
    head: Handle<Mesh>,
    arm: Handle<Mesh>,
    glow: Handle<StandardMaterial>,
}

/// A post without its shape yet.
type BarePost = (With<LampPost>, Without<Mesh3d>);

/// The lamps. Without meshes and materials, a post has no shape; without a camera, no street lamp
/// lights.
pub(crate) struct LampsPlugin;

impl Plugin for LampsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, spawn_headlamp)
            .add_systems(Update, (light_posts, dress_posts, glow))
            // After the bike and the camera have moved, or the lamps would lag one frame behind.
            .add_systems(
                PostUpdate,
                (follow_bike, light_the_nearest)
                    .before(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate),
            );
    }
}

fn spawn_headlamp(mut commands: Commands) {
    commands.spawn((
        Name::new("Headlamp"),
        Headlamp,
        SpotLight {
            color: HEADLAMP_COLOR,
            intensity: 0.0,
            range: HEADLAMP_RANGE,
            inner_angle: HEADLAMP_INNER,
            outer_angle: HEADLAMP_OUTER,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::default(),
        Visibility::Hidden,
    ));
}

/// Gives a lamp its strength, and hides it without one. It writes only on a change.
fn shine(mut lamp: Mut<SpotLight>, mut visibility: Mut<Visibility>, lumens: f32) {
    if lamp.intensity != lumens {
        lamp.intensity = lumens;
    }
    visibility.set_if_neq(if lumens > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
}

/// It is not a child of the bike: the bike pitches on each bump, and the beam would leave the road.
fn follow_bike(
    now: Res<TimeOfDay>,
    bike: Query<&Transform, (With<Bike>, Without<Headlamp>)>,
    mut lamps: Query<(&mut Transform, &mut SpotLight, &mut Visibility), With<Headlamp>>,
) {
    let share = headlamp_share(*now);
    // By day it only has to go out.
    if share == 0.0 {
        for (_, lamp, visibility) in &mut lamps {
            shine(lamp, visibility, 0.0);
        }
        return;
    }
    let Ok(bike) = bike.single() else { return };
    let ahead = bike::heading(bike);
    for (mut place, lamp, visibility) in &mut lamps {
        let at = bike.translation + ahead * HEADLAMP_AHEAD + Vec3::Y * HEADLAMP_UP;
        let (sine, cosine) = HEADLAMP_DOWN.sin_cos();
        *place =
            Transform::from_translation(at).looking_to(ahead * cosine - Vec3::Y * sine, Vec3::Y);
        shine(lamp, visibility, HEADLAMP_LUMENS * share);
    }
}

/// Gives each new post its light, on the side of the road.
fn light_posts(mut commands: Commands, posts: Query<(Entity, &Transform), Added<LampPost>>) {
    for (post, transform) in &posts {
        let towards_road = -transform.translation.x.signum();
        let head = Vec3::new(towards_road * HEAD_REACH, POST_SIZE.y - HEAD_SIZE.y, 0.0);
        let across = transform.translation.x.abs() - HEAD_REACH + LAMP_AIM;
        let aim = head + Vec3::new(towards_road * across, -head.y, 0.0);
        commands.entity(post).with_child((
            Name::new("Street lamp"),
            StreetLamp(transform.translation),
            SpotLight {
                color: LAMP_COLOR,
                intensity: 0.0,
                range: LAMP_RANGE,
                inner_angle: LAMP_INNER,
                outer_angle: LAMP_OUTER,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(head).looking_at(aim, Vec3::Z),
            Visibility::Hidden,
        ));
    }
}

/// A grey-box post with its head.
fn dress_posts(
    mut commands: Commands,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    looks: Option<Res<PostLooks>>,
    posts: Query<(Entity, &Transform), BarePost>,
) {
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else { return };
    let Some(looks) = looks else {
        let post = Cuboid::from_size(POST_SIZE).mesh().build();
        commands.insert_resource(PostLooks {
            post: meshes.add(post.translated_by(Vec3::Y * POST_SIZE.y / 2.0)),
            post_material: materials.add(light::matte(POST_COLOR)),
            head: meshes.add(Cuboid::from_size(HEAD_SIZE)),
            arm: meshes.add(Cuboid::new(HEAD_REACH, ARM_THICKNESS, ARM_THICKNESS)),
            glow: materials.add(light::matte(POST_COLOR)),
        });
        return;
    };
    for (post, transform) in &posts {
        let towards_road = -transform.translation.x.signum();
        let head = Vec3::new(towards_road * HEAD_REACH, POST_SIZE.y - HEAD_SIZE.y / 2.0, 0.0);
        let arm = Vec3::new(head.x / 2.0, POST_SIZE.y - ARM_THICKNESS / 2.0, 0.0);
        // None of these casts a shadow: the thin black line of a post across the road looks like a
        // crack in it.
        commands
            .entity(post)
            .insert((
                Mesh3d(looks.post.clone()),
                MeshMaterial3d(looks.post_material.clone()),
                NotShadowCaster,
            ))
            .with_children(|post| {
                post.spawn((
                    Mesh3d(looks.arm.clone()),
                    MeshMaterial3d(looks.post_material.clone()),
                    Transform::from_translation(arm),
                    NotShadowCaster,
                ));
                post.spawn((
                    Mesh3d(looks.head.clone()),
                    MeshMaterial3d(looks.glow.clone()),
                    Transform::from_translation(head),
                    NotShadowCaster,
                ));
            });
    }
}

/// The heads glow, whether or not their lamps light the road.
fn glow(
    now: Res<TimeOfDay>,
    looks: Option<Res<PostLooks>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let (Some(looks), Some(mut materials)) = (looks, materials) else { return };
    let wanted = LAMP_COLOR.to_linear() * street_lamp_share(*now);
    let wanted = LinearRgba { alpha: 1.0, ..wanted };
    // Asking to write marks the material as changed, even when nothing changes.
    if materials.get(&looks.glow).is_some_and(|it| it.emissive != wanted)
        && let Some(mut material) = materials.get_mut(&looks.glow)
    {
        material.emissive = wanted;
    }
}

fn light_the_nearest(
    now: Res<TimeOfDay>,
    settings: Res<LightSettings>,
    cameras: Query<(&Transform, &Camera), With<Camera3d>>,
    mut lamps: Query<(&StreetLamp, &mut SpotLight, &mut Visibility)>,
) {
    let share = street_lamp_share(*now);
    // By day they only have to go out: nothing is chosen.
    if share == 0.0 {
        for (_, light, visibility) in &mut lamps {
            shine(light, visibility, 0.0);
        }
        return;
    }
    // From the nearest camera that draws, so that a second one does not leave the street dark.
    let eyes: Vec<Vec2> = cameras
        .iter()
        .filter(|(_, camera)| camera.is_active)
        .map(|(place, _)| place.translation.xz())
        .collect();
    if eyes.is_empty() {
        return;
    }
    let distance =
        |at: Vec3| eyes.iter().map(|eye| at.xz().distance(*eye)).fold(f32::INFINITY, f32::min);
    let mut distances: Vec<f32> = lamps.iter().map(|(lamp, ..)| distance(lamp.0)).collect();
    distances.sort_by(f32::total_cmp);
    // Where the nearest lamp that stays dark is.
    let first_dark = distances.get(settings.street_lamps).copied().unwrap_or(f32::INFINITY);
    for (lamp, light, visibility) in &mut lamps {
        let away = distance(lamp.0);
        let near = 1.0 - light::smooth(LAMP_FADE_FROM, LAMP_FADE_TO, away);
        let chosen = light::smooth(0.0, LAMP_SWAP, first_dark - away);
        shine(light, visibility, LAMP_LUMENS * share * near * chosen);
    }
}
