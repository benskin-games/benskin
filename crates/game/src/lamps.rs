//! The lamps of the night: the headlamp of the bike and the lamps of the street.
//!
//! None of them casts a shadow: WebGL2 gives the game one shadow layer, and the moon has it.

use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    bike::{self, Bike},
    light::{self, LightSettings, TimeOfDay},
    props::{LampPost, POST_SIZE},
};

/// A warm white.
const HEADLAMP_COLOR: Color = Color::srgb_u8(0xff, 0xf0, 0xd8);
/// `street_lamp` of the approved palette.
const LAMP_COLOR: Color = Color::srgb_u8(0xff, 0xc8, 0x70);
const POST_COLOR: Color = Color::srgb(0.5, 0.5, 0.5);

// The headlamp: from the middle of the bike, how far ahead and up it is, in metres.
const HEADLAMP_AHEAD: f32 = 1.0;
const HEADLAMP_UP: f32 = 0.6;
/// How far below level it looks, in radians.
const HEADLAMP_DOWN: f32 = 0.075;
// Narrow, or the road just ahead would burn out long before the road further on shows.
const HEADLAMP_INNER: f32 = 0.05;
const HEADLAMP_OUTER: f32 = 0.27;
const HEADLAMP_RANGE: f32 = 40.0;
/// In lumens. Bevy turns it into this divided by 4 pi candela.
const HEADLAMP_LUMENS: f32 = 3_600_000.0;

// A street lamp: its head, and where its light is, from the foot of the post towards the road.
const HEAD_SIZE: Vec3 = Vec3::new(0.6, 0.2, 0.3);
const HEAD_REACH: f32 = 0.3;
/// Where on the road a lamp looks, from the middle of the street, in metres.
const LAMP_AIM: f32 = 1.5;
const LAMP_INNER: f32 = 0.45;
const LAMP_OUTER: f32 = 1.1;
const LAMP_RANGE: f32 = 20.0;
const LAMP_LUMENS: f32 = 600_000.0;
// A lamp fades out between these distances from the camera, in metres.
const LAMP_FADE_FROM: f32 = 45.0;
const LAMP_FADE_TO: f32 = 65.0;
/// A lamp that lights is fully lit when it is this much nearer than the nearest one that does not,
/// in metres. At the same distance it is out, so no lamp pops when two swap.
const LAMP_SWAP: f32 = 15.0;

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

/// How much of their light the street lamps give at `time`.
#[must_use]
pub fn street_lamp_share(time: TimeOfDay) -> f32 {
    light::smooth(0.75, 1.25, light::hours_into_the_dark(time))
}

/// The shapes and materials that all lamp posts share.
#[derive(Resource)]
struct PostLooks {
    post: Handle<Mesh>,
    post_material: Handle<StandardMaterial>,
    head: Handle<Mesh>,
    glow: Handle<StandardMaterial>,
}

/// A post without its shape yet.
type BarePost = (With<LampPost>, Without<Mesh3d>);

/// The lamps. Without meshes and materials, a post has no shape; without a camera, no street lamp
/// lights.
pub(crate) struct LampsPlugin;

impl Plugin for LampsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_headlamp)
            .add_systems(Update, (light_posts, dress_posts, glow))
            // After the bike and the camera have moved, or the lamps would lag one frame behind.
            .add_systems(
                PostUpdate,
                (follow_bike, light_the_nearest).before(TransformSystems::Propagate),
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
    ));
}

/// It is not a child of the bike: the bike pitches on each bump, and the beam would leave the road.
fn follow_bike(
    now: Res<TimeOfDay>,
    bike: Query<&Transform, (With<Bike>, Without<Headlamp>)>,
    mut lamps: Query<(&mut Transform, &mut SpotLight), With<Headlamp>>,
) {
    let Ok(bike) = bike.single() else { return };
    let ahead = bike::heading(bike);
    for (mut place, mut lamp) in &mut lamps {
        let at = bike.translation + ahead * HEADLAMP_AHEAD + Vec3::Y * HEADLAMP_UP;
        let (sine, cosine) = HEADLAMP_DOWN.sin_cos();
        *place =
            Transform::from_translation(at).looking_to(ahead * cosine - Vec3::Y * sine, Vec3::Y);
        lamp.intensity = HEADLAMP_LUMENS * headlamp_share(*now);
    }
}

/// Gives each new post its light, on the side of the road.
fn light_posts(mut commands: Commands, posts: Query<(Entity, &Transform), Added<LampPost>>) {
    for (post, transform) in &posts {
        let towards_road = -transform.translation.x.signum();
        let head = Vec3::new(towards_road * HEAD_REACH, POST_SIZE.y - HEAD_SIZE.y, 0.0);
        let across = transform.translation.x.abs() - HEAD_REACH - LAMP_AIM;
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
            glow: materials.add(light::matte(POST_COLOR)),
        });
        return;
    };
    for (post, transform) in &posts {
        let towards_road = -transform.translation.x.signum();
        let head = Vec3::new(towards_road * HEAD_REACH, POST_SIZE.y - HEAD_SIZE.y / 2.0, 0.0);
        commands
            .entity(post)
            .insert((Mesh3d(looks.post.clone()), MeshMaterial3d(looks.post_material.clone())))
            .with_child((
                Mesh3d(looks.head.clone()),
                MeshMaterial3d(looks.glow.clone()),
                Transform::from_translation(head),
                // The light is just under the head.
                NotShadowCaster,
            ));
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
    camera: Query<&Transform, With<Camera3d>>,
    mut lamps: Query<(&StreetLamp, &mut SpotLight)>,
) {
    let Ok(camera) = camera.single() else { return };
    let distance = |at: Vec3| at.xz().distance(camera.translation.xz());
    let mut distances: Vec<f32> = lamps.iter().map(|(lamp, _)| distance(lamp.0)).collect();
    distances.sort_by(f32::total_cmp);
    // Where the nearest lamp that stays dark is.
    let first_dark = distances.get(settings.street_lamps).copied().unwrap_or(f32::INFINITY);
    for (lamp, mut light) in &mut lamps {
        let away = distance(lamp.0);
        let near = 1.0 - light::smooth(LAMP_FADE_FROM, LAMP_FADE_TO, away);
        let chosen = light::smooth(0.0, LAMP_SWAP, first_dark - away);
        light.intensity = LAMP_LUMENS * street_lamp_share(*now) * near * chosen;
    }
}
